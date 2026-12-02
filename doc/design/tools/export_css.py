#!/usr/bin/env python3
"""S387: 選んだスタイルのトークン（tokens.json）から、各アプリの CSS 変数の塊を出す骨組み。標準ライブラリだけ。

使い方（リポジトリの根から）:
  python3 -I doc/design/tools/export_css.py S03 svelte   > /tmp/theme-vars.css   # theme.css の変数の部分
  python3 -I doc/design/tools/export_css.py S03 leptos                           # Leptos・Dioxus の style.css の先頭
  python3 -I doc/design/tools/export_css.py S03 fmt                              # 整形のウェブアプリ 8 実装の <style> の先頭
  python3 -I doc/design/tools/export_css.py S03 vscode                           # VS Code のパネル（--vscode-* を優先し、無ければトークン）
  python3 -I doc/design/tools/export_css.py --test

いまはファイルを書き換えない（標準出力だけ）。貼る場所と手順は doc/design/apply.md。
shortcut: 書体・間隔・角丸は svelte にだけ出す。他のアプリへ広げるのは、採点で案が決まってから
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

TOKENS = {s["id"]: s for s in json.loads((Path(__file__).resolve().parent / "tokens.json").read_text(encoding="utf-8"))["styles"]}

# アプリの変数名 → トークンの名前。None はそのアプリに出さない
MAPS: dict[str, dict[str, str]] = {
    # Svelte は theme.css の名前がトークンと同じ。足した名前（surface など）もそのまま出す
    "svelte": {},
    # Leptos・Dioxus の style.css は 7 つだけ（--panel は面の 2 段目）
    "leptos": {"bg": "bg", "fg": "fg", "muted": "muted", "line": "line", "panel": "surface2", "err": "err", "accent": "accent"},
    # 整形のウェブアプリ（web-actix・axum・loco・rocket、Astro、FastAPI、Phoenix、Wisp）。いまは色の直書きなので、まず変数に置き換える
    "fmt": {"bg": "bg", "fg": "fg", "muted": "muted", "line": "line", "accent": "accent", "accent-fg": "accent-fg", "err": "err", "code-bg": "code-bg"},
}

# VS Code のパネルは利用者の VS Code のテーマに従う。トークンは --vscode-* が無いとき（試験や他のエディタ）の控えだけ
VSCODE = {"gm-bg": ("--vscode-editor-background", "bg"), "gm-fg": ("--vscode-editor-foreground", "fg"),
          "gm-line": ("--vscode-panel-border", "line"), "gm-accent": ("--vscode-focusBorder", "accent"),
          "gm-diagram-bg": ("--vscode-editor-background", "surface"), "gm-diagram-fg": ("--vscode-editor-foreground", "fg")}


def _decl(theme: dict, mapping: dict[str, str]) -> str:
    pairs = mapping.items() if mapping else ((k, k) for k in theme)
    return " ".join(f"--{app}: {theme[tok]};" for app, tok in pairs)


def export(style_id: str, target: str) -> str:
    st = TOKENS[style_id]
    head = f"/* {style_id} {st['name']}（doc/design/tools/tokens.json から export_css.py で出した。手で直さない） */"
    if target == "vscode":
        light = " ".join(f"--{k}: var({v}, {st['light'][t]});" for k, (v, t) in VSCODE.items())
        dark = " ".join(f"--{k}: var({v}, {st['dark'][t]});" for k, (v, t) in VSCODE.items())
        return f"{head}\nbody {{ {light} }}\nbody.vscode-dark, body.vscode-high-contrast {{ {dark} }}\n"
    m = MAPS[target]
    extra = ""
    if target == "svelte":
        extra = (f" --font-ui: {st['font-ui']}; --font-code: {st['font-code']}; --fs: {st['fs']}px;"
                 f" --p: {st['pad']}px; --r: {st['radius']}px; --elev: {st['shadow']};")
    light, dark = _decl(st["light"], m), _decl(st["dark"], m)
    # 3 つの塊（明・OS が暗・手動の暗）は theme.css と Leptos・Dioxus の style.css の今の形と同じ
    return (f"{head}\n:root {{ color-scheme: light; {light}{extra} }}\n"
            f"@media (prefers-color-scheme: dark) {{\n  :root:not([data-theme=\"light\"]) {{ color-scheme: dark; {dark} }}\n}}\n"
            f":root[data-theme=\"dark\"] {{ color-scheme: dark; {dark} }}\n")


def self_test() -> None:
    for t in ("svelte", "leptos", "fmt", "vscode"):
        css = export("S03", t)
        assert css.count("{") == css.count("}"), t
    s = export("S03", "svelte")
    assert "--syn-kw:" in s and "--font-code:" in s and s.count("{ color-scheme: dark;") == 2
    assert "--panel: #f6f8fa;" in export("S03", "leptos")
    assert "var(--vscode-editor-background, #ffffff)" in export("S03", "vscode")
    print("self-test ok")


if __name__ == "__main__":
    if "--test" in sys.argv:
        self_test()
    else:
        print(export(sys.argv[1], sys.argv[2]), end="")
