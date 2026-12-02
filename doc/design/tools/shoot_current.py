"""今の Svelte の UI（web.yml の artifact globe-web）を静的に配り、明・暗で撮る（S387）。

使い方: uv run --no-sync python doc/design/tools/shoot_current.py <globe-web を展開したフォルダ>
出力: doc/design/current/current-{light,dark}.jpg
"""

import functools
import http.server
import sys
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright

OUT = Path(__file__).resolve().parents[1] / "current"


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self) -> None:
        # wasm のワーカーが SharedArrayBuffer を使うので _headers と同じ COOP・COEP を付ける
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        super().end_headers()

    def log_message(self, *a: object) -> None:
        pass


def main(dist: str) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=dist))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{server.server_port}/"
    with sync_playwright() as p:
        b = p.chromium.launch()
        page = b.new_page(viewport={"width": 1440, "height": 900})
        page.goto(url)
        page.wait_for_selector(".cm-editor", timeout=60_000)
        msl = page.get_by_role("button", name="MSL を読む")
        if msl.count():
            msl.click()
            page.wait_for_selector("aside.library", timeout=180_000)
        page.get_by_role("button", name="実行", exact=True).click()
        page.wait_for_selector("svg", timeout=120_000)
        page.wait_for_timeout(1500)
        for scheme in ("light", "dark"):
            page.emulate_media(color_scheme=scheme)
            page.wait_for_timeout(300)
            page.screenshot(path=str(OUT / f"current-{scheme}.jpg"), full_page=True, type="jpeg", quality=35)
        b.close()
    server.shutdown()


if __name__ == "__main__":
    main(sys.argv[1])
