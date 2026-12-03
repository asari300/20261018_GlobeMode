"""fmt_app が呼ぶ globe CLI を、例題 objects_before.mo で 1 往復させる（GLOBE_BIN、既定は PATH の globe）。"""

from pathlib import Path

import pytest

from globe_cli import format_text, lint_text, local_logo_uri

SAMPLE = Path(__file__).parents[2] / "Rust" / "mod" / "globe-mode-fmt" / "tests" / "data" / "objects_before.mo"


def test_format_inserts_origin():
    source = SAMPLE.read_text(encoding="utf-8")
    result = format_text(source)
    assert result["ok"], result["error"]
    assert "origin = {0, 0}" in result["text"]
    # 例題は origin を既に持つので、origin の無い入力で --no-insert-origin を確かめる（S209。S062 から古かった）
    bare = "model A\n  annotation(Icon(graphics={Rectangle(extent={{-100,100},{100,-100}})}));\nend A;\n"
    assert "origin" in format_text(bare)["text"]
    assert "origin" not in format_text(bare, insert_origin=False)["text"]


def test_format_reports_syntax_error():
    result = format_text("model A")
    assert not result["ok"] and result["text"] is None and result["error"]


def test_lint_returns_list():
    messages = lint_text(SAMPLE.read_text(encoding="utf-8"))
    assert isinstance(messages, list)
    assert all({"rule", "line", "column", "message"} <= m.keys() for m in messages)


def test_oversize_input_is_refused():
    with pytest.raises(RuntimeError, match="1 MiB"):
        format_text("x" * ((1 << 20) + 1))


def test_slow_globe_times_out(monkeypatch, tmp_path):
    slow = tmp_path / "slow.sh"
    slow.write_text("#!/bin/sh\nexec sleep 30\n")
    slow.chmod(0o755)
    monkeypatch.setenv("GLOBE_BIN", str(slow))
    monkeypatch.setenv("GLOBE_TIMEOUT_MS", "200")
    with pytest.raises(RuntimeError, match="時間内"):
        format_text("model A end A;")


def test_pyproject_does_not_override_user_theme():
    # S390: pyproject.toml の [tool.marimo.display] theme は利用者の設定（設定画面の明・暗）より強い。書かない
    import tomllib

    root = Path(__file__).parents[3] / "pyproject.toml"
    marimo = tomllib.loads(root.read_text(encoding="utf-8")).get("tool", {}).get("marimo", {})
    assert "theme" not in marimo.get("display", {})


def test_local_logo_only_when_present(monkeypatch, tmp_path):
    # S400: ロゴは手元の data/logos だけ。無ければ None（CI と同じ）、あれば <img> 用の data URI
    monkeypatch.setenv("GLOBE_LOGOS_DIR", str(tmp_path))
    assert local_logo_uri("marimo") is None
    (tmp_path / "marimo.svg").write_text("<svg xmlns='http://www.w3.org/2000/svg'/>")
    assert local_logo_uri("marimo").startswith("data:image/svg+xml;base64,")
    (tmp_path / "marimo.svg").write_bytes(b"x" * (50 * 1024 + 1))
    assert local_logo_uri("marimo") is None
