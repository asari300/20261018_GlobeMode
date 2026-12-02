# S394 `audit3-web-desktop`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s394-audit3-web-desktop` |
| worktree | `.git-worktree/s394-audit3-web-desktop` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S394-audit3-web-desktop/` |
| セッション記録 | なし（親のセッション `2026-11-02-a2580a13-…` の記録に含まれる） |

## 依頼

3 回目の監査の issue のうち #172・#178・#179・#180・#181・#183・#184・#185 を、1 件ずつ再現してから最小の変更で直し、直す前なら落ちる試験を足す。依存は足さない。

## 決めたこと

- #172: 契約に無かった点を、多数派と安全な側に決めて web-apps.md に書いた。知らない規則名は 400、本文は 8 実装とも 1 MiB で 413。CLI 経由のアプリは、各アプリに規則の一覧を持たず、CLI の終了コード 2 を 400 にする（規則を足しても直さなくてよい）。
- #179: データを失わない側。直接書く道は作らず、理由を出して断る。限界を `write_atomically` の `shortcut:` に書いた。
- #181: `write_mo` は一時ファイル + rename（#179 と同じ決め）。`read_mo` のリンクは見送り（同じ利用者の権限でリンクを仕込める人は先を直接読める。リンクで置いた `.mo` を開けなくなる害のほうが大きい）。
- #183: 絞らない実行（`--filter`・`--limit`・`--class`・`--shard`・`--library` が無い）だけ `gone` を回帰に数える。`--accept-gone` を足した。
- #185: marimo・plotly・httpx は使っている（ノートブック・CI の試験）ので消さず dev グループへ動かした。wasip2・globe-mode-py の workspace 依存は使われていないので消した。

## やったこと

ウェブアプリ 8 実装（Rust 4・FastAPI・Astro・Phoenix・Gleam）と試験、`globe-mode-fmt` の `lint.rs`、`globe-mode-cli` の `write_atomically`、Desktop の `main.rs` と `tauri-backend.ts`、`xtask/diff_frontend.rs`、`src/Astro/review` の `scoring.ts`・`view.ts`、`pyproject.toml`・`mise.toml`・`mise.lock`・`Cargo.toml`・両方の `uv.lock`、doc/licenses.md・web-apps.md・ADR-0003・mise-setup.html・各 README・CHANGELOG・roadmap。

## 検証

- `mise run check`: 成功（終了コード 0。fmt・clippy・test・deny・`uv sync --locked`、`ci_plan` の試験を含む）。
- 直す前に落ちることを確かめたもの: axum（知らない規則名で 200）、FastAPI（500）、`lint` の 2 乗（本文を 4 倍にして時間が 16.25 倍。直した後は 4.8 倍）。Phoenix・Gleam・Astro・actix・loco・Rocket・xtask・`globe fmt`・review・Desktop は、直す前のコードと食い違う期待を書いた試験（直す前に実行はしていない。**ここは確かめていない**）。
- ウェブアプリ: axum 2・actix 5・Rocket 8・loco 6（`cargo test --test api`）、FastAPI 14（pytest）、Astro `fmt` 9（node --test）、Phoenix 13（mix test）、Gleam 11（gleam test）、marimo の試験 6、Astro `review` 10、Svelte の `test_tauri.mjs` ok。`gleam:test`・`elixir:test`（mise のタスク）は NIF の release ビルドを伴う。Phoenix・Gleam は各ディレクトリで直接回した。
- Desktop: 手元に WebKitGTK が無く `cargo test` を回せない。`read_mo`・`write_mo`・`write_atomically` と試験を切り出して `rustc --test` で 3 本通した。
- `check_docs.py`: スライド全部 OK / リンク 6181 件中の切れ 0 件。`render_slides.py` は S394 のデッキだけ回して問題 0 件（全デッキの回しは 40 分近くかかるので CI に任せた）。
- `mise install --locked`: `bun@latest` が lock に無いという全体設定の ERROR（既知。S394 の変更とは無関係）。`mise.lock` の rust の `targets` は `mise.toml` と揃えた。
- `msl:diff-frontend` は回していない（Track B の段は変えていない）。#183 は小さな入力の試験（`gone_models_are_a_regression_only_for_a_full_run`）で確かめた。

## 残したこと

- Desktop の試験（`cargo test --manifest-path src/Rust/apps/desktop/Cargo.toml`）は手元に WebKitGTK が無く動かせない。関数を切り出して `rustc --test` で通した。本物は CI の `desktop` ジョブ。
- 直接書く道（`--in-place-unsafe`）が要る人が出たら足す。
