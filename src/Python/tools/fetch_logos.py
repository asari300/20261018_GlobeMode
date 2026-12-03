#!/usr/bin/env python3
"""フレームワークの公式ロゴを data/logos/ に取得する（S400。手元の表示だけに使う）。

利用条件を確かめていない（ユーザーが 2026-12-03 に「問合せせず使う。ローカルのみで実行する」と決めた）ので、
取得物は gitignore 済みの data/logos/ に置き、リポジトリにも配布物にも入れない（doc/licenses.md の 5）。

    python3 src/Python/tools/fetch_logos.py          # 取得して検査する（mise run logos:fetch）
    python3 src/Python/tools/fetch_logos.py --test   # 検査の規則と「コミットされない」ことの試験（mise run check）

標準ライブラリだけ。URL は https の公式の配布元だけ（GitHub は固定したコミットの raw）、SHA256 が合わなければ捨てる。
SVG は信用できない入力として検査する（50 KB 以下、script・外部参照・イベント属性・DOCTYPE を含むものは断る）。改変しない。
"""
import hashlib
import re
import subprocess
import sys
import urllib.request
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[3]
DEST = ROOT / "data" / "logos"
MAX_BYTES = 50 * 1024
HOSTS = {"raw.githubusercontent.com", "rocket.rs", "phoenixframework.org", "marimo.io"}
GH = "https://raw.githubusercontent.com"

# 名前 -> (取得元 URL, SHA256)。確認日 2026-12-03。取得元を替えたら SHA256 も替える（初回の値を持つ）
LOGOS = {
    "tauri": (f"{GH}/tauri-apps/tauri-docs/f4c459dd2cab2749d9abdccbcda2ad456386dbec/src/assets/logo_light.svg", "93416df559a53c98392b5ceb056b29da6faedb84b79f52855b2383e74ef1de23"),
    "leptos": (f"{GH}/leptos-rs/leptos/24c92826cda42e6cae2699b4420c18a505805568/docs/logos/Leptos_logo_abbreviation__square_RGB.svg", "cbfe9cf84e70e2bbb3c9e9b3f253a6ec32b0c4b9c8a8fb15165230eb24568a66"),
    "rocket": ("https://rocket.rs/images/logo.svg", "4d2af8b6a01f985c6d6cfec1605ed2b8ab96d4a1b5621c89099c555010fec93f"),
    "loco": (f"{GH}/loco-rs/loco/40833bf130248100e069ba17a26f7381ed08ac24/website/public/icon.svg", "829062230a303150338987c0354df988bbcc7e0fad6a3c50015a3fa0cfb4aba8"),
    "fastapi": (f"{GH}/fastapi/fastapi/0f7b6fd38a70f53680cc4b78123873c41c6ae04a/docs/en/docs/img/logo-teal.svg", "98cacbb6a2589f9930d8bf00001b28d927d53dac0c53076857d16f5570cc808a"),
    "phoenix": ("https://phoenixframework.org/images/icon.svg", "d5db7c19a3a7c62662456945ee3696c40f1b230fe9627e68e79774ad41f8b4e6"),
    "gleam": (f"{GH}/gleam-lang/website/1c924f4cd85a20be5e465cffad3334c323bd7e89/priv/images/lucy/lucy.svg", "76cf56faede291b1bb70c9fc003ccd90a7736991622be37e2f25027b927371d2"),
    "marimo": ("https://marimo.io/logotype-wide.svg", "e672df17e1e5b17de5e68b171ec32cc0934f47af2e1eede821e7a9d3be41013d"),
}
# 取得しないもの（自作のアイコンのまま）。理由は doc/research/framework-logos-2026-12-03.md の追記
SKIPPED = {
    "dioxus": "SVG の単体のロゴが公式に無い（README のバナーだけ。14 px では読めない）",
    "axum": "公式のロゴのファイルが見つからない",
    "actix-web": "公式の SVG は 965 KB（50 KB の上限を超える）。ほかは PNG だけ",
}

BAD = [
    (re.compile(rb"<\s*(script|foreignObject|iframe|object|embed)\b", re.I), "実行できる要素"),
    (re.compile(rb"\son[a-z]+\s*=", re.I), "イベント属性"),
    (re.compile(rb"(?:xlink:)?href\s*=\s*[\"']\s*(?!#)", re.I), "外部参照（href は #id だけ許す）"),
    (re.compile(rb"url\(\s*[\"']?\s*(?!#)", re.I), "外部参照（url()）"),
    (re.compile(rb"@import|<!DOCTYPE|<!ENTITY|javascript:", re.I), "DOCTYPE・ENTITY・import・javascript:"),
]


def check_svg(data: bytes) -> str | None:
    """断る理由。通れば None"""
    if len(data) > MAX_BYTES:
        return f"{len(data)} バイト（上限 {MAX_BYTES}）"
    if not re.match(rb"\s*(<\?xml[^>]*\?>\s*)?(<!--.*?-->\s*)*<svg[\s>]", data, re.S):
        return "SVG ではない"
    for rx, why in BAD:
        if rx.search(data):
            return why
    return None


def fetch(url: str) -> bytes:
    u = urlparse(url)
    if u.scheme != "https" or u.hostname not in HOSTS:
        raise ValueError(f"許していない取得元: {url}")
    req = urllib.request.Request(url, headers={"User-Agent": "logo-fetch/1"})  # 既定の Python-urllib は rocket.rs が 403 にする
    with urllib.request.urlopen(req, timeout=30) as r:
        data = r.read(MAX_BYTES + 1)
    return data


def run() -> int:
    DEST.mkdir(parents=True, exist_ok=True)
    bad = 0
    for name, (url, sha) in LOGOS.items():
        try:
            data = fetch(url)
            got = hashlib.sha256(data).hexdigest()
            why = check_svg(data) or (None if got == sha else f"SHA256 が違う（{got}）")
        except Exception as e:  # ネットワークの失敗も 1 件ずつ報告して続ける
            why = str(e)
        if why:
            print(f"NG   {name}: {why}")
            bad += 1
        else:
            (DEST / f"{name}.svg").write_bytes(data)
            print(f"OK   {name}: {len(data)} バイト <- {url}")
    for name, why in SKIPPED.items():
        print(f"skip {name}: {why}")
    print("取得したロゴは各プロジェクトの商標で、利用条件を確かめていない。手元の表示だけに使い、スクリーンショットや配布物に含めて公開しない。")
    return 1 if bad else 0


def git(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True)


def test() -> int:
    ok = b'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><use xlink:href="#a"/><path fill="url(#g)"/></svg>'
    assert check_svg(b"<?xml version='1.0'?>\n<!-- c -->\n" + ok) is None and check_svg(ok) is None and check_svg(b'<?xml version="1.0"?>\n' + ok) is None
    for bad in (
        b"<html></html>",
        ok.replace(b"<use", b"<script>alert(1)</script><use"),
        ok.replace(b"<path", b'<path onload="x()"'),
        ok.replace(b'"#a"', b'"https://example.com/a.svg"'),
        ok.replace(b"url(#g)", b"url(http://example.com/g)"),
        b'<!DOCTYPE svg [<!ENTITY x "y">]>' + ok,
        ok + b" " * MAX_BYTES,
    ):
        assert check_svg(bad), bad[:60]
    for u in ("http://rocket.rs/a.svg", "https://example.com/a.svg"):
        try:
            fetch(u)
            raise AssertionError(u)
        except ValueError:
            pass
    assert all(urlparse(u).hostname in HOSTS and len(s) == 64 for u, s in LOGOS.values())
    # 置き場が gitignore 済みで、ロゴが 1 つも追跡されていない（リポジトリにも配布物にも入れない）
    for name in [*LOGOS, *SKIPPED]:
        assert git("check-ignore", "-q", f"data/logos/{name}.svg").returncode == 0, f"data/logos/{name}.svg が gitignore されていない"
    assert git("ls-files", "data/logos").stdout.strip() == "", "data/logos が追跡されている"
    print("fetch_logos --test: OK")
    return 0


if __name__ == "__main__":
    sys.exit(test() if "--test" in sys.argv else run())
