# S399 `review-dev-fix`

| | |
| --- | --- |
| 日付 | 2026-12-03 |
| ブランチ | `feature/s399-review-dev-fix` |
| worktree | `.git-worktree/s399-review-dev-fix` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S399-review-dev-fix/` |
| セッション記録 | なし（親のセッションの記録に含まれる） |

## 依頼

`mise run review:dev` が全ページ HTTP 500（`Unexpectedly unable to find a component instance for route /`）になる不具合の原因を切り分けて直す。採点用の安定した起動（`review:serve`）を足す。

## 決めたこと

- 原因は astro 7.4.4〜7.4.8 の dev で、冷えた cache の起動だけ起きる。astro を 7.4.13 に上げて直した（7.4.9 以降で直る。2 週間以上たった最新の patch）。`@sveltejs/vite-plugin-svelte` の `prebundleSvelteLibraries: false` は効かないので入れなかった。`optimizeDeps.include` なども試す前に、版の更新で直ったので入れていない。
- 試験は、使用中の cache に触れないよう `REVIEW_CACHE_DIR`（`vite.cacheDir`）を一時ディレクトリにして、`--ignore-lock` で前面起動する。
- `review:serve` = build → `astro preview`（4322）。採点はこちら。

## やったこと

`package.json`・`pnpm-lock.yaml`（astro 7.4.13）、`astro.config.mjs`（`REVIEW_CACHE_DIR`）、`test/dev-cold.test.mjs`、`mise.toml`（`review:serve`、説明）、README、`doc/design/scoring.md`、`doc/licenses.md`、CHANGELOG、roadmap、セッション文書、索引。

## 検証

- `mise run review:test` を 3 回: すべて通過（Node の試験 11 本〔dev-cold を含む〕、ビルド 11 ページ、Playwright OK）。
- 版ごとの dev（`node_modules/.vite`・`.astro` を消して起動）: 7.4.4・7.4.7・7.4.8 は `/`・`/stage/` が 500、7.4.9・7.4.10・7.4.13 は 200。`dev-cold.test.mjs` は 7.4.4 で 500 により落ち、7.4.13 で通る（約 5 秒）。
- `review:serve` の中身（`pnpm build`〔105 ページ〕→ `astro preview`）を 4392 で確かめ、`/`・`/stage/`・`/summary/`・`/v/V001/`・`/apps/`・`/compare/`・`/variants/V001.html` がすべて 200（4322 は使用中の dev があるかもしれないので使わなかった）。
- `check_docs.py`: デッキ全件 OK / リンク 6254 件中の切れ 0 件。`render_slides.py`（S399 のデッキ）: 問題 0 件。
- `pnpm licenses list`: 197 本、GPL・LGPL・NC は 0。Rust は触っていない。

## 残したこと

- 原因は【推定】（7.4.13 の `handle-request.js` が環境の登録を引き継ぐ）。上流の issue・更新履歴に明記は無かった。
- 採点中に同じチェックアウトで `review:test` を回すと `dist/` が見本の 6 案で作り直される（README に注意を書いた）。
