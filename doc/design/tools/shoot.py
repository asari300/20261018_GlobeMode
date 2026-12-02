"""UI 案を file:// で開いて撮り、コンソールの誤りと横のはみ出しを数える（S387）。

使い方: uv run --no-sync python doc/design/tools/shoot.py [--out DIR] [--mobile] [V001 V002 …]
  id を省くと全案。撮影は既定で log/local/design/（コミットしない）。
  終了コード: 誤りかはみ出しが 1 件でもあれば 1。
"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

VARIANTS = Path(__file__).resolve().parents[1] / "variants"
ROOT = Path(__file__).resolve().parents[3]


def main(argv: list[str]) -> int:
    out = Path(argv[argv.index("--out") + 1]) if "--out" in argv else ROOT / "log/local/design"
    ids = [a for a in argv if a.startswith("V")] or sorted(p.stem for p in VARIANTS.glob("V*.html"))
    out.mkdir(parents=True, exist_ok=True)
    bad = 0
    with sync_playwright() as p:
        b = p.chromium.launch()
        for vid in ids:
            url = (VARIANTS / f"{vid}.html").as_uri()
            for theme in ("light", "dark"):
                page = b.new_page(viewport={"width": 1440, "height": 900})
                errs: list[str] = []
                page.on("console", lambda m, e=errs: m.type == "error" and e.append(m.text))
                page.on("pageerror", lambda x, e=errs: e.append(str(x)))
                page.goto(f"{url}?theme={theme}")
                page.screenshot(path=str(out / f"{vid}-{theme}.jpg"), type="jpeg", quality=60)
                # 中身が枠の外へ出ていないか（body の横スクロール）
                over = page.evaluate("document.documentElement.scrollWidth - innerWidth")
                if errs or over > 0:
                    bad += 1
                    print(f"NG {vid} {theme}: errors={errs} overflow={over}")
                page.close()
            if "--mobile" in argv:
                page = b.new_page(viewport={"width": 390, "height": 844})
                page.goto(url)
                over = page.evaluate("document.documentElement.scrollWidth - innerWidth")
                page.screenshot(path=str(out / f"{vid}-mobile.jpg"), type="jpeg", quality=50)
                if over > 0:
                    bad += 1
                    print(f"NG {vid} mobile: overflow={over}")
                page.close()
        b.close()
    print(f"{len(ids)} 案を撮った（{out}）。NG {bad} 件")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
