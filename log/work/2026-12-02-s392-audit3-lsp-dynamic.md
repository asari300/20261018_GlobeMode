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

（締めで書く）

## 残したこと

- #182 は入力がパスごとに 1 つ残る（本文は空）。salsa の古い結果のメモが再び開くまで残るかは【未確認】。
