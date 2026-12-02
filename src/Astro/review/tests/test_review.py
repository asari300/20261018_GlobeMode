#!/usr/bin/env python3
"""レビュー画面（src/Astro/review、S389）を Playwright の Chromium で確かめる。

  uv run python src/Astro/review/tests/test_review.py     # 先に pnpm build（mise run review:test がやる）

dist/ を localhost で配り、見本の 6 案（tests/fixtures）で次を確かめる。
一覧（6 案・絞り込み）→ 1 案（iframe は sandbox="allow-scripts" だけ、t で明暗が iframe に届く、数字キーで 3 軸を採点、→ で次の案）
→ 集計（書き出した Markdown とダウンロードに点が入る）→ 再読み込みで採点が残る → 貼り付けで読み込める → 見比べ・2 段の採点・各アプリが開く。
console の error と、配った origin の外への要求は失敗。
"""

from __future__ import annotations

import functools
import http.server
import re
import threading
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

DIST = Path(__file__).resolve().parents[1] / "dist"


def serve():
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass

    handler = functools.partial(Quiet, directory=str(DIST))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def main() -> int:
    assert (DIST / "index.html").exists(), "dist/ が無い（pnpm build）"
    server = serve()
    base = f"http://127.0.0.1:{server.server_port}"
    errors: list[str] = []
    with sync_playwright() as p:
        browser = p.chromium.launch()
        ctx = browser.new_context(accept_downloads=True)
        page = ctx.new_page()
        # /apps/ は localhost の別ポートへ fetch（no-cors）して応答を探る。応答しないアプリが普通で、Chromium はその失敗を
        # 「Failed to load resource: net::ERR_CONNECTION_REFUSED」というコンソールの error に出す（ページの JS からは消せない。S391）。配った origin の外の localhost への失敗だけ数えない
        def own_error(m):
            url = m.location.get("url", "")
            probe = m.text.startswith("Failed to load resource") and url.startswith(("http://localhost:", "http://127.0.0.1:")) and not url.startswith(base + "/")
            return m.type == "error" and not probe

        page.on("console", lambda m: own_error(m) and errors.append(m.text))
        page.on("pageerror", lambda e: errors.append(str(e)))
        # 各アプリの確認（localhost の別ポートへの fetch）は意図どおりなので、外への要求とは数えない
        page.on("request", lambda r: not r.url.startswith(base) and not r.url.startswith(("http://localhost", "http://127.0.0.1")) and errors.append("外への要求 " + r.url))

        # 1. 一覧
        page.goto(base + "/")
        page.wait_for_selector("astro-island[component-url*=GalleryControls]:not([ssr])", state="attached")  # hydration を待つ
        cards = page.locator("li[data-id]")
        expect(cards).to_have_count(6)
        page.get_by_label("配置").select_option(label="上下 2 段")
        expect(page.locator("li[data-id]:visible")).to_have_count(2)
        page.get_by_label("配置").select_option(label="すべて")
        expect(page.locator("li[data-id]:visible")).to_have_count(6)
        page.locator("li[data-id=V001] a").first.click()

        # 2. 1 案。キーボードだけで 3 軸を採点する
        page.wait_for_url("**/v/V001/")
        frame_el = page.locator("iframe[title]").first
        expect(frame_el).to_have_attribute("sandbox", "allow-scripts")
        page.locator("body").press("5")  # 1 軸目
        page.keyboard.press("ArrowDown")
        page.keyboard.press("4")
        page.keyboard.press("ArrowDown")
        page.keyboard.press("3")
        expect(page.get_by_role("button", name="見やすさ 5 点")).to_have_attribute("aria-pressed", "true")
        expect(page.get_by_role("button", name="操作の速さ 4 点")).to_have_attribute("aria-pressed", "true")
        expect(page.get_by_role("button", name="密度 3 点")).to_have_attribute("aria-pressed", "true")
        page.get_by_label("メモ").fill("見本のメモ | 縦棒")
        # 明暗: t で iframe に postMessage が届く（案は ?theme= で始まり、メッセージで切り替わる）
        inner = lambda: next(f for f in page.frames if f.url.endswith("/variants/V001.html") or "/variants/V001.html?" in f.url)
        expect(frame_el).to_have_attribute("src", "/variants/V001.html?theme=light")
        page.locator("h1").click()
        page.keyboard.press("t")
        page.wait_for_function("() => document.querySelector('iframe').contentWindow !== null")
        for _ in range(30):
            if inner().evaluate("document.documentElement.dataset.theme") == "dark":
                break
            page.wait_for_timeout(100)
        assert inner().evaluate("document.documentElement.dataset.theme") == "dark"
        # 画面幅
        page.get_by_role("button", name="390", exact=True).click()
        assert frame_el.evaluate("e => e.getBoundingClientRect().width") == 390
        page.locator("h1").click()
        page.keyboard.press("ArrowRight")
        page.wait_for_url("**/v/V002/")
        page.goto(base + "/v/V001/")
        expect(page.get_by_role("button", name="見やすさ 5 点")).to_have_attribute("aria-pressed", "true")  # 保存されている

        # 3. 集計
        page.goto(base + "/summary/")
        expect(page.get_by_label("書き出す Markdown")).to_have_value(re.compile(r"\| V001 \| .*\| 5 \| 4 \| 3 \|"))  # hydration を待つ
        md = page.get_by_label("書き出す Markdown").input_value()
        assert "| V001 | L01 左にツリー | S01 フラット | 5 | 4 | 3 |  | 12 | 見本のメモ \\| 縦棒 |" in md, md
        expect(page.locator("tbody tr").first).to_contain_text("V001")
        with page.expect_download() as dl:
            page.get_by_role("button", name="scoring.md をダウンロード").click()
        saved = Path(dl.value.path()).read_text(encoding="utf-8")
        assert saved == md and dl.value.suggested_filename == "scoring.md"

        # 4. 読み込み（貼り付け）: 別の点を持つ表で V003 を採点し、V001 は残る
        page.get_by_label("貼り付けて読む", exact=False).fill(md.replace("| V003 | L02 上下 2 段 | S01 フラット |  |  |  |  |  |  |", "| V003 | L02 上下 2 段 | S01 フラット | 1 | 1 | 1 | 1 | 4 |  |"))
        page.get_by_role("button", name="読み込む").click()
        expect(page.get_by_role("status")).to_contain_text("2 案を読んだ")
        assert "| V003 | L02 上下 2 段 | S01 フラット | 1 | 1 | 1 | 1 | 4 |  |" in page.get_by_label("書き出す Markdown").input_value()

        # 5. ほかの画面
        page.goto(base + "/compare/?ids=V001,V003,V005")
        expect(page.locator("iframe")).to_have_count(3)
        page.get_by_role("button", name="明暗を同時に切り替え", exact=False).click()
        page.goto(base + "/stage/")
        expect(page.locator("ul.cards > li")).to_have_count(3)  # 配置 3 種の代表
        for cb in page.get_by_role("checkbox").all():
            cb.check()
        page.get_by_role("button", name="② へ進む").click()
        expect(page.locator("h2")).to_have_count(3)
        page.goto(base + "/apps/")
        expect(page.locator("tr[data-app]")).to_have_count(13)
        expect(page.get_by_text("確認中…")).to_have_count(0, timeout=10_000)  # 探る要求がすべて終わるまで待つ（失敗のコンソール出力を毎回通す）
        browser.close()
    server.shutdown()
    assert not errors, errors
    print("OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
