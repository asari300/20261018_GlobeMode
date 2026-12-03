from pathlib import Path

import httpx
import pytest

from app import app

# worktree の src/Rust/... を指す（tests/ から 4 段上がるとリポジトリの根）
SAMPLE = Path(__file__).resolve().parents[4] / "src/Rust/mod/globe-mode-fmt/tests/data/objects_before.mo"


@pytest.fixture
def client():
    transport = httpx.ASGITransport(app=app)
    return httpx.AsyncClient(transport=transport, base_url="http://test")


@pytest.mark.anyio
async def test_healthz(client):
    async with client as c:
        r = await c.get("/healthz")
    assert r.status_code == 200
    assert r.json() == {"ok": True}


@pytest.mark.anyio
async def test_index_is_html(client):
    async with client as c:
        r = await c.get("/")
    assert r.status_code == 200
    assert "text/html" in r.headers["content-type"]
    assert 'id="format"' in r.text
    assert "id='gm-theme'" in r.text and "class='gm-fw'" in r.text  # S388: テーマの切り替えとフレームワークの表示


@pytest.mark.anyio
async def test_local_logo_only_when_present(client, tmp_path, monkeypatch):
    # S400: ロゴは手元の data/logos だけ。無ければ 404（CI と同じ）、あれば img 用の SVG（実行されないヘッダ付き）
    monkeypatch.setenv("GLOBE_LOGOS_DIR", str(tmp_path))
    async with client as c:
        assert (await c.get("/gm-logo.svg")).status_code == 404
        (tmp_path / "fastapi.svg").write_text("<svg xmlns='http://www.w3.org/2000/svg'/>")
        r = await c.get("/gm-logo.svg")
    assert r.status_code == 200 and r.headers["content-type"] == "image/svg+xml" and "sandbox" in r.headers["content-security-policy"]


@pytest.mark.anyio
async def test_format_sample(client):
    async with client as c:
        r = await c.post("/api/format", json={"text": SAMPLE.read_text(encoding="utf-8")})
    assert r.status_code == 200
    body = r.json()
    assert body["ok"] is True
    assert body["error"] is None
    assert "origin = {0, 0}" in body["text"]


@pytest.mark.anyio
async def test_format_syntax_error_is_ok_false(client):
    async with client as c:
        r = await c.post("/api/format", json={"text": "model A\n  Real x\nend A;\n"})
    assert r.status_code == 200
    body = r.json()
    assert body["ok"] is False
    assert body["text"] is None
    assert body["error"]


@pytest.mark.anyio
async def test_lint_sample(client):
    async with client as c:
        r = await c.post("/api/lint", json={"text": SAMPLE.read_text(encoding="utf-8")})
    assert r.status_code == 200
    messages = r.json()["messages"]
    assert isinstance(messages, list)
    assert messages, "sample has at least one lint message"
    for m in messages:
        assert set(m) == {"rule", "line", "column", "message"}


@pytest.mark.anyio
async def test_missing_binary_is_503(client, monkeypatch):
    monkeypatch.setenv("GLOBE_BIN", "/nonexistent/globe")
    async with client as c:
        r = await c.post("/api/lint", json={"text": "model A end A;"})
    assert r.status_code == 503
    assert "/nonexistent" not in r.text, "#82: 応答に GLOBE_BIN のパスを出さない"


@pytest.mark.anyio
async def test_unreadable_output_is_500_without_stderr(client, monkeypatch, tmp_path):
    fake = tmp_path / "globe"
    fake.write_text("#!/bin/sh\necho 'secret internal /srv/path' >&2\necho not-json\n")
    fake.chmod(0o755)
    monkeypatch.setenv("GLOBE_BIN", str(fake))
    async with client as c:
        r = await c.post("/api/format", json={"text": "model A end A;"})
    assert r.status_code == 500
    assert "secret" not in r.text and "/srv" not in r.text, "#82: 応答に stderr を出さない"


@pytest.mark.anyio
async def test_oversize_body_is_413(client):
    async with client as c:
        r = await c.post("/api/format", json={"text": "x" * (1 << 20)})  # JSON の枠で 1 MiB を超える
    assert r.status_code == 413


@pytest.mark.anyio
async def test_slow_globe_is_504(client, monkeypatch, tmp_path):
    slow = tmp_path / "slow.sh"
    slow.write_text("#!/bin/sh\nexec sleep 30\n")
    slow.chmod(0o755)
    monkeypatch.setenv("GLOBE_BIN", str(slow))
    monkeypatch.setenv("GLOBE_TIMEOUT_MS", "200")
    async with client as c:
        r = await c.post("/api/format", json={"text": "model A end A;"})
    assert r.status_code == 504


@pytest.mark.anyio
async def test_disable_must_be_a_rule_name(client):
    async with client as c:
        r = await c.post("/api/lint", json={"text": "model A end A;", "disable": ["--json"]})
    assert r.status_code == 422


@pytest.mark.anyio
async def test_unknown_rule_is_400(client):
    # #172: 形は正しいが知らない規則名。CLI は終了コード 2 で終わる。クライアントの誤りなので 500 にしない
    async with client as c:
        r = await c.post("/api/lint", json={"text": "model A end A;", "disable": ["no-such-rule"]})
    assert r.status_code == 400
    assert "no-such-rule" in r.json()["detail"]


@pytest.mark.anyio
async def test_lint_always_disables_the_connect_type_check(client, monkeypatch, tmp_path):
    # #73: 1 MiB の lint が 11.8 s・RSS 2.6 GB になるのを避けるため、型検査は常に止める（引数を JSON で返す偽の globe）
    fake = tmp_path / "globe"
    fake.write_text('#!/bin/sh\nprintf \'{"messages":[{"rule":"%s","line":1,"column":1,"message":"m"}]}\' "$*"\n')
    fake.chmod(0o755)
    monkeypatch.setenv("GLOBE_BIN", str(fake))
    async with client as c:
        r = await c.post("/api/lint", json={"text": "model A end A;", "disable": ["line-too-long"]})
    assert "--disable connect-type-mismatch" in r.json()["messages"][0]["rule"]


@pytest.mark.anyio
async def test_width_is_1_to_1000(client):
    # S383: Phoenix・Gleam 版と同じ範囲。外れたら globe を呼ぶ前に 422
    async with client as c:
        for width in (0, 1001, 2**64):
            r = await c.post("/api/format", json={"text": "model A end A;", "width": width})
            assert r.status_code == 422, width


@pytest.mark.anyio
async def test_non_numeric_content_length_is_400(client):
    # S383: int() の ValueError が 500 になっていた
    async with client as c:
        r = await c.post("/api/format", content=b"{}", headers={"content-length": "abc", "content-type": "application/json"})
    assert r.status_code == 400
