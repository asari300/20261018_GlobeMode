#!/usr/bin/env python3
"""save_session_log.py の伏せ字の規則の試験（S218）。トークンの種類ごとに redact と leftovers を確かめる。"""

import gzip
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from save_session_log import leftovers, redact, save  # noqa: E402

# 本物ではない並び（種類ごとの接頭辞と長さだけ合わせる）
TOKENS = [f"{p}_{'a1B2' * 9}" for p in ("ghp", "gho", "ghu", "ghs", "ghr")]


class Redact(unittest.TestCase):
    def test_github_tokens_of_every_kind(self):
        for t in TOKENS:
            text = f"token is {t} ok"
            self.assertNotIn(t, redact(text), t)
            self.assertTrue(leftovers(text), t)           # 伏せていない文は --check が拾う
            self.assertFalse(leftovers(redact(text)), t)

    def test_env_style_names_and_bearer(self):
        # 名前の前に `_` が付く形（\b では当たらなかった。#90）
        for text in ("ANDROID_KEYSTORE_PASSWORD=hunter2hunter2", "export GITHUB_TOKEN=abcd1234efgh",
                     'MY_SECRET="abcd1234efgh"', "TAURI_SIGNING_PRIVATE_KEY=abcd1234efgh",
                     "Authorization: Bearer abcd1234efgh"):
            self.assertNotIn("1234", redact(text), text)
            self.assertTrue(leftovers(text), text)
            self.assertFalse(leftovers(redact(text)), text)

    def test_json_quoted_key_pem_and_authorization_token(self):
        # S383: キーの直後に引用符が来る JSON、PEM の秘密鍵（END が切れたものも）、Authorization: token
        pem = "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEAabcdefghij\nklmnopqrstuvwxyz0123456789\n-----END RSA PRIVATE KEY-----"
        cut = "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASC\nKgwggSkAgEAAoIBAQC7VJTUt9Us8cKj\n… （残り 9 字は生ログを参照）"
        for text, secret in (('{"password": "hunter2hunter2"}', "hunter2"), ('{"password":"hunter2hunter2"}', "hunter2"),
                             (f"key:\n{pem}\nend", "MIIE"), (f"key:\n{cut}", "MIIE"),
                             ("Authorization: token gho_short", "gho_short"), ('"Authorization": "Basic dXNlcjpwYXNz"', "dXNlcjpwYXNz")):
            self.assertNotIn(secret, redact(text), text)
            self.assertTrue(leftovers(text), text)
            self.assertFalse(leftovers(redact(text)), text)
        self.assertIn("end", redact(f"key:\n{pem}\nend"))      # PEM の外は残す
        self.assertIn("残り", redact(f"key:\n{cut}"))

    def test_numeric_value_after_quoted_key_is_kept(self):
        text = "{'time_to_first_token': 25.680112}"        # 数値は秘密ではない（log/sessions にある形）
        self.assertEqual(redact(text), text)
        self.assertFalse(leftovers(text))

    def test_max_tokens_is_kept(self):
        self.assertEqual(redact("max_tokens=12345678"), "max_tokens=12345678")

    def test_more_secret_shapes(self):
        # 監査: 名前の後ろに _KEY が続く形、--password の空白区切り、短い引用符つきの値、接頭辞つきの素のトークン
        for text, secret in (("AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", "wJalrXUtnFEMI"),
                             ("SECRET_KEY=django-insecure-abcdefghijklmnop", "django-insecure"),
                             ("curl --password hunter2hunter2 https://x.example", "hunter2"),
                             ("password: 'hunter2'", "hunter2"),
                             ("npm_" + "a1B2" * 9, "a1B2a1B2"),
                             ("glpat-abcdefghij1234567890", "abcdefghij"),
                             ("key AIza" + "SyA-b_c1" * 4 + "xyz", "SyA-b_c1"),
                             ("jwt eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dBjftJeZ4CVPmB92K27uhbUJU1p1r", "eyJzdWIi")):
            self.assertNotIn(secret, redact(text), text)
            self.assertTrue(leftovers(text), text)
            self.assertFalse(leftovers(redact(text)), text)

    def test_harmless_lookalikes_are_kept(self):
        for text in ("max_tokens=4096", "token_count: 12345", "docker login --password-stdin", '{"password": null}',
                     "{'time_to_first_token': 25.680112}"):
            self.assertEqual(redact(text), text)
            self.assertFalse(leftovers(text), text)


class Save(unittest.TestCase):
    def test_lone_surrogate_keeps_md_and_raw_copy(self):
        # 単独のサロゲート（JSON としては正しい）で .md の書き込みが落ちて、前の .md が空にならない
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            src = d / "t.jsonl"
            rec = {"type": "assistant", "timestamp": "2026-01-02T03:04:05Z", "message": {"role": "assistant", "content": [{"type": "text", "text": "cut here \ud83d"}]}}
            src.write_text(json.dumps(rec) + "\n", encoding="utf-8")      # json.dumps は \ud83d のまま書く
            out = d / "out"
            out.mkdir()
            old = out / "2026-01-02-sid.md"
            old.write_text("previous good log", encoding="utf-8")
            md = save({"session_id": "sid", "transcript_path": str(src)}, out)
            self.assertEqual(md, old)
            self.assertIn("cut here", md.read_text(encoding="utf-8"))
            self.assertTrue((out / "raw" / "2026-01-02-sid.jsonl.gz").stat().st_size > 0)
            with gzip.open(out / "raw" / "2026-01-02-sid.jsonl.gz") as f:
                self.assertEqual(f.read(), src.read_bytes())


if __name__ == "__main__":
    unittest.main()
