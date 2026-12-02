# S390 `marimo-theme`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s390-marimo-theme` |
| worktree | `.git-worktree/s390-marimo-theme` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S390-marimo-theme/` |
| セッション記録 | なし（親のセッション `2026-11-02-a2580a13-…` の記録に含まれる） |

## 依頼

S388 の `[tool.marimo.display] theme = "system"` は利用者の設定より強く、設定画面の明・暗が効かない。ユーザーの決定: 利用者が選んだ明・暗が効くようにする。

## 決めたこと

- 優先順位（marimo 0.25.1 の `_config/manager.py`・`reader.py` と、<https://docs.marimo.io/guides/configuration/>、確認日 2026-12-02）: 弱い順に 利用者の設定 < pyproject.toml < ノートブックの PEP 723 < 環境変数 < CLI の `--config`。`mo.App(...)` に theme は無い。theme の環境変数も無い。既定を置いて利用者が変えられる層は無い。
- 手段が無いので `pyproject.toml` の設定を外した。選んでいなければ marimo の既定の light。OS に合わせたい利用者は設定画面で System を選ぶ。
- `fmt_app.py` の右下は `currentColor` だけで、追従する。固定の色は無い（コメントだけ直した）。

## やったこと

- `pyproject.toml` の `[tool.marimo.display]` を外し、理由のコメントを残した。
- `src/Python/marimo/test_fmt_app.py` に `test_pyproject_does_not_override_user_theme`。
- 文書: web-apps.md の 2.1、features.md、roadmap.md、CHANGELOG（Unreleased。S388 の記述）、セッション文書、索引。

## 検証

- `uv sync --locked`、`GLOBE_BIN=<release の globe> uv run --no-sync pytest -q src/Python/marimo/test_fmt_app.py`: 6 passed。
- `check_docs.py`: S390 のデッキ OK、相対リンク 6173 件中の切れ 0 件。`render_slides.py`: 5 枚 × 3、問題 0 件。Rust は触っていないので `mise run check` は回していない。

## 残したこと

- 既定を OS に合わせるには、利用者の設定を配る案内が要る（書いていない）。
- CLI の `--config` は入っている版の `marimo edit --help` に出なかった【未確認】。
