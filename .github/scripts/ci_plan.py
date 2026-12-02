#!/usr/bin/env python3
"""変更されたファイルから、CI で何を検査するかを決める（ADR-0006）。

  python3 .github/scripts/ci_plan.py --base origin/main --head HEAD     # 手元で計画を見る
  python3 .github/scripts/ci_plan.py --base <sha> --head <sha> --github-output "$GITHUB_OUTPUT"

方針:
  - 変更した crate と、それに依存する crate（逆依存の閉包）だけを fmt 以外で検査する。
    fmt は安いので Rust を触ったら全体にかける。
  - 依存の集合（Cargo.lock / Cargo.toml / deny.toml）を変えていなければ、cargo deny は省く。
    依存は前回の CI で検証済みのため。
  - 次のときは全体を検査する（full）:
      * 依存・ツール・CI の定義を変えた（Cargo.toml / Cargo.lock / mise.toml / mise.lock / deny.toml / .github/ / .cargo/ / .gitattributes）
      * 変更したファイルが LARGE_CHANGE 件を超えた（大規模な変更）
      * コミットメッセージに [full-ci] がある
      * 定期実行（schedule）、手動実行で full を指定、比較元が無い（新しいブランチ・履歴の書き換え）

出力（JSON。--github-output を付けると GitHub Actions の出力にも書く）:
  full, rust, rust_packages（"-p a -p b"）, wasm, wasm_node, ui, deny, python, lang, web, astro, review, ui_exp, desktop, docs, slides, msl, reasons
標準ライブラリだけで動く（Python 3.11 以上、tomllib を使う）。
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tomllib
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LARGE_CHANGE = 40
ZERO_SHA = "0" * 40

# これを変えたら全体を検査する
# .cargo/（wasm32 の rustflags、xtask の alias）と .gitattributes（checkout の改行）も、全ジョブのビルドと試験に効く
FULL_TRIGGERS = ["Cargo.toml", "Cargo.lock", "mise.toml", "mise.lock", "deny.toml", ".github/*", ".cargo/*", ".gitattributes"]
# 依存の集合が変わる（cargo deny が要る）
DEPENDENCY_FILES = ["Cargo.toml", "Cargo.lock", "deny.toml", "src/Rust/mod/*/Cargo.toml"]
# wasm でビルドできることを守る crate（S012 から実行系と wasm の束ねも）
WASM_CRATES = {"globe-mode-core", "globe-mode-ir", "globe-mode-frontend", "globe-mode-graph", "globe-mode-db", "globe-mode-analysis",
               "globe-mode-sim", "globe-mode-exec", "globe-mode-protocol", "globe-mode", "globe-mode-wasm"}
# wasm の束ね。これが影響を受けたら（依存する exec・sim・db・frontend などの変更も含む）、release の wasm を
# ビルドして Node で回す（S012。P3 の「bdf が wasm で動く」）
WASM_NODE_CRATE = "globe-mode-wasm"
# Rust 以外のファイルで、特定の crate のテストが読むもの
EXTRA_INPUTS = {
    "src/Modelica/msl-compare.txt": {"xtask"},
    "src/Modelica/msl-known-unsupported.txt": {"globe-mode-frontend"},
    "src/Modelica/*": {"globe-mode-frontend", "globe-mode-cli", "globe-mode-db", "globe-mode-exec", "globe-mode-wasm", "globe-mode-py"},
}
# S077: C ABI（globe-mode-c）を Zig と Julia から呼ぶ例。mise.toml の c:zig・c:julia は FULL_TRIGGERS で全体になる
LANG_FILES = ["src/Zig/*", "src/Julia/*", "src/Elixir/*", "src/Gleam/*"]
# S215: Rust のウェブアプリ 4 種は別の workspace（ルートの cargo では検査されない）。自分のディレクトリか globe-mode-fmt を変えたとき
WEB_FILES = ["src/Rust/apps/web-*"]
# #77: Astro のウェブアプリ（CLI を子プロセスで呼ぶ）
ASTRO_FILES = ["src/Astro/fmt/*"]
# S389: UI の見た目のレビュー画面（静的サイト。globe CLI は呼ばない）。案の置き場 doc/design/variants も読む
REVIEW_FILES = ["src/Astro/review/*", "doc/design/variants/*"]
# S233: Leptos・Dioxus の試験版 UI も別の workspace。自分のディレクトリか、リンクする facade（globe-mode。依存の変更も含む）を変えたとき
UI_EXP_FILES = ["src/Rust/apps/experimental/*"]
# #95: Desktop のシェル（別の workspace）。UI の呼び出し（tauri-backend.ts）と CSP（index.html）を試験が突き合わせる
DESKTOP_FILES = ["src/Rust/apps/desktop/*", "src/Svelte/src/lib/tauri-backend.ts", "src/Svelte/index.html"]
PYTHON_FILES = ["pyproject.toml", "uv.lock", ".python-version", "src/Python/*"]
# S384: .claude/hooks/（伏せ字のフック）の試験は docs ジョブで回す
DOC_FILES = ["*.md", "doc/*", "log/*", ".claude/skills/*", ".claude/hooks/*", "src/*/README.md"]
SLIDE_FILES = ["doc/sessions/*", "doc/assets/*", ".claude/skills/session-docs/*"]


def match(path: str, patterns: list[str]) -> bool:
    return any(fnmatch(path, p) for p in patterns)


def git(*args: str, cwd: Path = ROOT) -> str:
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True).stdout


def changed_files(base: str, head: str, cwd: Path = ROOT) -> list[str]:
    # -z: 既定の core.quotepath で日本語のパスが "\350..." に引用されるのを避ける。--no-renames: 改名の元のパスも載せる
    out = git("diff", "--name-only", "-z", "--no-renames", f"{base}...{head}", cwd=cwd)
    return [p for p in out.split("\0") if p]


def workspace_crates() -> dict[str, dict]:
    """crate 名 → {dir, deps（workspace 内の依存）}。Cargo.toml を直接読む（cargo が無くても動く）。"""
    crates = {}
    # S035: facade は globe-mode/（ハイフン無し）
    manifests = sorted((ROOT / "src/Rust/mod").glob("globe-mode*/Cargo.toml"))
    manifests += [m for m in [ROOT / "src/Rust/xtask/Cargo.toml"] if m.exists()]
    for manifest in manifests:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        deps = set()
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            deps |= {d for d in data.get(table, {}) if d.startswith("globe-mode") or d == "xtask"}
        crates[data["package"]["name"]] = {"dir": manifest.parent.relative_to(ROOT).as_posix(), "deps": deps}
    return crates


def affected_crates(changed: list[str], crates: dict[str, dict]) -> set[str]:
    """変更が直接触れた crate と、それに依存する crate すべて。"""
    direct = set()
    for path in changed:
        for name, c in crates.items():
            if path.startswith(c["dir"] + "/"):
                direct.add(name)
        # 最初に当たった規則だけを使う（具体的な規則を先に書く）
        for pattern, names in EXTRA_INPUTS.items():
            if fnmatch(path, pattern):
                direct |= names & crates.keys()
                break
    result = set(direct)
    grew = True
    while grew:
        grew = False
        for name, c in crates.items():
            if name not in result and c["deps"] & result:
                result.add(name)
                grew = True
    return result


def plan(changed: list[str] | None, message: str = "", force_full: bool = False, force_reason: str = "") -> dict:
    crates = workspace_crates()
    reasons: list[str] = []
    if force_full:
        reasons.append(force_reason or "full を指定")
    if changed is None:
        if not force_full:
            reasons.append("比較元が無い")
        changed = []
    if "[full-ci]" in message:
        reasons.append("コミットメッセージに [full-ci]")
    triggers = sorted({p for p in changed if match(p, FULL_TRIGGERS)})
    if triggers:
        reasons.append("依存・ツール・CI の定義を変更: " + ", ".join(triggers[:5]))
    if len(changed) > LARGE_CHANGE:
        reasons.append(f"大規模な変更（{len(changed)} ファイル > {LARGE_CHANGE}）")
    full = bool(reasons)

    if full:
        affected = set(crates)
    else:
        affected = affected_crates(changed, crates)

    out = {
        "full": full,
        "rust": bool(affected),
        "rust_packages": " ".join(f"-p {c}" for c in sorted(affected)),
        "wasm": full or bool(affected & WASM_CRATES),
        "wasm_node": full or WASM_NODE_CRATE in affected,
        # S041: ブラウザ UI は src/Svelte を変えたときと、wasm の束ね（とその依存）が影響を受けたとき
        "ui": full or WASM_NODE_CRATE in affected or any(match(p, ["src/Svelte/*"]) for p in changed),
        "deny": full or any(match(p, DEPENDENCY_FILES) for p in changed),
        # S039: Python の wheel は Rust の束ね（globe-mode-py）をビルドするので、その crate が影響を受けたときも回す
        # #77: CLI を子プロセスで呼ぶウェブアプリ（FastAPI・Streamlit・marimo は python、Phoenix・Wisp は lang、Astro は astro）は、
        # CLI（とその依存の fmt など）が影響を受けたときも回す
        "python": full or "globe-mode-py" in affected or "globe-mode-cli" in affected or any(match(p, PYTHON_FILES) for p in changed),
        "lang": full or "globe-mode-c" in affected or "globe-mode-nif" in affected or "globe-mode-cli" in affected or any(match(p, LANG_FILES) for p in changed),
        "astro": full or "globe-mode-cli" in affected or any(match(p, ASTRO_FILES) for p in changed),
        "review": full or any(match(p, REVIEW_FILES) for p in changed),
        "web": full or "globe-mode-fmt" in affected or any(match(p, WEB_FILES) for p in changed),
        "ui_exp": full or "globe-mode" in affected or any(match(p, UI_EXP_FILES) for p in changed),
        "desktop": full or any(match(p, DESKTOP_FILES) for p in changed),
        "docs": full or any(match(p, DOC_FILES) for p in changed),
        "slides": full or any(match(p, SLIDE_FILES) for p in changed),
        # MSL での Rumoca との突き合わせは重い（MSL と Rumoca の CLI の取得、20 本の検査）ので、全体を検査するときだけ
        "msl": full,
        "changed_files": len(changed),
        "reasons": "; ".join(reasons) if reasons else "差分のみ",
    }
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--base", help="比較元のコミット（push の before、PR の base）")
    ap.add_argument("--head", default="HEAD")
    ap.add_argument("--full", action="store_true", help="全体を検査する")
    ap.add_argument("--reason", default="", help="--full の理由（schedule / workflow_dispatch など）")
    ap.add_argument("--github-output", help="GitHub Actions の $GITHUB_OUTPUT のパス")
    args = ap.parse_args(argv)

    changed: list[str] | None = None
    message = ""
    if args.base and args.base != ZERO_SHA:
        try:
            changed = changed_files(args.base, args.head)
            message = git("log", "--format=%B", f"{args.base}..{args.head}")
        except subprocess.CalledProcessError:
            changed = None  # 比較元が履歴に無い（force push など）→ 全体を検査する

    result = plan(changed, message, args.full, args.reason)
    print(json.dumps(result, ensure_ascii=False, indent=2))
    if args.github_output:
        with open(args.github_output, "a", encoding="utf-8") as f:
            for k, v in result.items():
                f.write(f"{k}={str(v).lower() if isinstance(v, bool) else v}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
