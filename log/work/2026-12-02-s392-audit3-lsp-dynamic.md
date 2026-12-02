# S392 `audit3-lsp-dynamic`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s392-audit3-lsp-dynamic` |
| worktree | `.git-worktree/s392-audit3-lsp-dynamic` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S392-audit3-lsp-dynamic/` |
| セッション記録 | なし（親のセッション `2026-11-02-a2580a13-…` の記録に含まれる） |

## 依頼

3 回目の監査の issue のうち #169（最優先）・#171・#170・#173・#182 を、1 件ずつ再現してから最小の変更で直す。直す前なら落ちる試験を 1 本ずつ足す。依存は足さない。

## 決めたこと

- #169 の上限は、監査の案の 2000 ではなくトークン 500（鎖は 250 段まで）。2000 にすると 900 段の木の JSON 化（LSP `icon.rs` の `expr`）が debug の 2 MB のスレッドで `stack overflow` になった（試験で気づいた。wasm の既定のスタックも 1 MB【未確認】）。MSL の 106 個は 200 でも全部読める。再帰の深さ（括弧）の `MAX_DEPTH = 64` は別に残す。fmt の `icon.rs` の `dynamics` と LSP の `expr` は木を辿るだけで、木の深さが上限で止まるので、`dynamic.rs` の 1 か所で守れる（`icon.rs` は触っていない。LSP の `icon.rs` は試験だけ足した）。
- #171 の桁数は 90 まで（`toFixed(d - 1 - e)` の e は最小 -4 なので d + 3 ≤ 100）、最小の長さは 200 まで。issue の案の 1〜100 だと `toFixed` が 100 を超えうる。
- #173 は issue の案のとおり `abs_libraries` を別に持つ。`libraries`（渡された名前）は木と `Workspace::with_libraries` が使い続ける（#115 の、開いた文書との名前合わせを変えないため）。
- #182 は issue の案のとおり `retired` を持つ（`files` はそのまま）。

## やったこと

- `globe-mode-fmt/src/dynamic.rs`（`MAX_TOKENS`）、`globe-mode-lsp/src/icon.rs`（試験）、`src/Svelte/src/lib/dynamic.ts`・`tests/test_dynamic.mjs`、`globe-mode-lsp/src/completion.rs`、`globe-mode-lsp/src/lib.rs`・`tests/cross_file.rs`、`globe-mode-db/src/lib.rs`。
- 再現: #169 は上限を外した試験で `stack overflow, aborting`（SIGABRT）、#171 は旧 `dynamic.ts` で `RangeError: toFixed() digits argument must be between 0 and 100`、#173 は試験で 4 件（期待 3 件）。#170・#182 は読んで原因が明らかで、試験の差（文字の境界・同じ `SourceFile`）で確かめた。
- 文書: CHANGELOG（Unreleased）、セッション文書、索引。

## 検証

- `mise run check`: 通った（fmt・clippy・test・deny・`uv sync --locked`）。1 回目は LSP の試験が debug の 2 MB のスレッドで `stack overflow`（上限 2000 の 900 段の JSON 化）で落ち、上限を 500 にして 2 回目で通った。共有 target が古い crate を使う誤りも 1 回あった（`touch -c` で直した）。
- `cargo test -p globe-mode-db`: 通った（新しい試験を含む lib 8 本）。`cargo test -p globe-mode-lsp --test cross_file`: 6 本通った。
- MSL の `msl_dynamic_select_coverage`: 106 個中 106 個が式の木（上限 200・500 の両方で）。
- `wasm:node`: 通った。`wasm:compare`: 466 / 480 件一致、既知の差 13 件、一致しないのは `Pendulum`/`dopri853` の 1 件（線形メモリ 6 MiB。既知）。
- `mise run ui:check`（svelte-check・build・`test_ui.py` の `sim_animation` を含む全部・`test_graph.py`）: 通った（EXIT 0）。
- `test_dynamic.mjs`: 通った。旧 `dynamic.ts` では `RangeError: toFixed() digits ...` で落ちることを確かめた。
- #170: 旧の `word_before` に新しい試験を当てて `is not a char boundary` の panic で落ちることを確かめた。
- `check_docs.py`: S392 のデッキ OK、相対リンク 6178 件中の切れ 0 件。`render_slides.py` は S392 のデッキだけ（3 画面幅 × 5 枚、問題 0 件）。全デッキは遅く（他の担当と並行）途中でやめた。

## 残したこと

- #182 は入力がパスごとに 1 つ残る（本文は空）。salsa の古い結果のメモが再び開くまで残るかは【未確認】。
