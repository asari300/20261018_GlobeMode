#!/usr/bin/env python3
"""公式ロゴ（src/assets/logos/。S398）の検査。ブラウザも wasm も要らない。

  uv run python src/Svelte/tests/test_logos.py

1. README の表の SHA256 が実ファイルと一致する（改変していない）
2. 明・暗の背景（theme.css の --bg）に対して、ロゴの主な色が非テキストの 3:1 以上で見える
3. Astro の画面と Streamlit の画面の写しが、このフォルダの SVG と一致する
"""

import hashlib
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SVELTE = HERE.parent
REPO = SVELTE.parents[1]
LOGOS = SVELTE / "src/assets/logos"
LIGHT_BG, DARK_BG = "#ffffff", "#0d1117"

# ファイル: (明るい背景で出す主な色, 暗い背景で出す主な色)。None はその背景では出さない（Astro は背景ごとに別のファイル）
MAIN = {
    "svelte-logo.svg": ("#ff3e00", "#ff3e00"),
    "webassembly-icon.svg": ("#654ff0", "#654ff0"),
    "streamlit-mark-color.svg": ("#ff4b4b", "#ff4b4b"),
    "astro-logo-on-light.svg": ("#17191e", None),
    "astro-logo-on-dark.svg": (None, "#ffffff"),
}


def lum(hex_):
    c = [int(hex_[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    c = [v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4 for v in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def contrast(a, b):
    hi, lo = sorted((lum(a), lum(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def main():
    theme = (SVELTE / "src/theme.css").read_text()
    assert "--bg: #fff;" in theme and f"--bg: {DARK_BG};" in theme, "theme.css の --bg が変わった。この試験の背景も直す"
    readme = (LOGOS / "README.md").read_text()
    files = sorted(p.name for p in LOGOS.glob("*.svg"))
    assert files == sorted(MAIN), (files, sorted(MAIN))
    for name in files:
        data = (LOGOS / name).read_bytes()
        sha = hashlib.sha256(data).hexdigest()
        assert f"`{name}`" in readme and sha in readme, f"{name}: README の SHA256 と合わない（{sha}）"
        assert len(data) <= 10_000, f"{name}: 10 KB を超える（{len(data)} バイト）。HTML に inline しない"
        text = data.decode().lower()
        for color, bg in zip(MAIN[name], (LIGHT_BG, DARK_BG)):
            if color is None:
                continue
            assert color in text or (color == "#ffffff" and 'fill="white"' in text), f"{name}: {color} がファイルに無い"
            ratio = contrast(color, bg)
            assert ratio >= 3, f"{name}: {color} が {bg} の上で {ratio:.2f}:1（3 未満）"
            print(f"{name}: {color} / {bg} = {ratio:.2f}:1")
    # 写し（改行・字下げ以外は同じ）
    squash = lambda s: re.sub(r">\s+<", "><", s.strip())
    astro = (REPO / "src/Astro/fmt/src/pages/index.astro").read_text()
    for name in ("astro-logo-on-light.svg", "astro-logo-on-dark.svg"):
        assert (LOGOS / name).read_text().strip() in astro, f"Astro の画面の {name} の写しが違う"
    streamlit = (REPO / "src/Python/streamlit/fmt_app.py").read_text()
    assert squash((LOGOS / "streamlit-mark-color.svg").read_text()) in streamlit, "Streamlit の画面の写しが違う"
    # S400: 利用条件が未確認の手元用ロゴ（data/logos/）は dist に入らない（取得済みでも。dist が無ければ build の前なので飛ばす）
    sys.path.insert(0, str(REPO / "src/Python/tools"))
    import fetch_logos

    local = {sha for _, sha in fetch_logos.LOGOS.values()}
    dists = [d for d in (SVELTE / "dist", SVELTE / "dist.base") if d.is_dir()]  # dist.base は追跡されている古い束
    files_in = [p for d in dists for p in d.rglob("*") if p.is_file()]
    leaked = [p for p in files_in if hashlib.sha256(p.read_bytes()).hexdigest() in local or p.name in {f"{n}.svg" for n in fetch_logos.LOGOS}]
    assert not leaked, f"手元用のロゴが dist に入っている: {leaked}"
    print(f"dist に手元用のロゴは入っていない（{len(files_in)} ファイルを検査、取得済み {len(list(fetch_logos.DEST.glob('*.svg')))} 件）")
    print("公式ロゴの検査: OK")


if __name__ == "__main__":
    sys.exit(main())
