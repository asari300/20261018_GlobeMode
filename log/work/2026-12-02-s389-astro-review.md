# S389 `astro-review`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s389-astro-review` |
| worktree | `.git-worktree/s389-astro-review` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S389-astro-review/` |
| セッション記録 | なし（専用の記録が無い。親のセッション `log/sessions/2026-11-02-a2580a13-…` に含まれる。そのファイルは親が更新するので、ここでは触らない） |

## 依頼

「WebApp は Astro のアイランドアーキテクチャを使用し、全部のレビューができるような統合インターフェースを作成して。」
解釈: UI の見た目の案（S387 が `doc/design/variants/` に作る約 100 種）と GlobeMode の各 UI を、1 つの Astro の画面で見比べて評価軸ごとに 1〜5 点を付け、結果を `doc/design/scoring.md` の形で書き出す。

## 決めたこと

- Astro の静的サイト（サーバなし）、島は Svelte だけ。決めた理由は [ADR-0042](../../doc/adr/0042-review-ui-astro-islands.md)。
- S387 は未マージなので、manifest と案の形（S387 と決めた約束）を満たす見本の 6 案を `tests/fixtures/` に作った。置き場の既定は `doc/design/variants`、無ければ見本で動く（画面に出す）。
- CI は既存の `astro` ジョブに足さず、別のジョブ `review`（`ci_plan.py` の出力 `review`）にした。`astro`（fmt）は `globe` のビルドが要るため、レビュー画面の変更だけで Rust をビルドさせない。ASTRO_FILES は `src/Astro/fmt/*` に狭めた。
- Playwright は Python（uv）で回す（リポジトリの他の UI と同じ）。CI の `uv sync` は `--no-install-project`（maturin の Rust ビルドを避ける）、mise のタスクは `uv run --no-sync`。
- iframe の `src` の `?theme=` は開いたときの 1 回だけ。明暗の切り替えで `src` を変えると読み直すので、`postMessage` だけにした（試験で、読み直さずに届くことを確かめた）。

## やったこと

- `src/Astro/review/`: 6 画面（一覧・1 案・見比べ・2 段の採点・集計・各アプリ）、純粋な関数 `scoring.ts`・`manifest.ts`・`view.ts`・`apps.ts`、README、`.gitignore`（`.astro/`）。
- `mise.toml` に `review:dev`・`review:build`・`review:test`。`ci_plan.py`・`test_ci_plan.py`・`ci.yml`（ジョブ `review`）。
- 文書: ADR-0042、licenses.md、web-apps.md の 6 章、architecture.md、features.md、roadmap.md、CHANGELOG（Unreleased）、CLAUDE.md の 2 章の表に 1 行、sessions の索引。

## 検証

- Node の試験 8 本通過（8 本目は、main に入った S387 の本物の manifest と空の `scoring.md` が読めること）。`review:test` は見本 6 案でビルドする（S387 が main に入って既定の置き場が本物の 100 案になったため。`REVIEW_VARIANTS_DIR=tests/fixtures`）。ビルド通過（11 ページ）。Playwright 1 本を 3 連続で通過（hydration の待ちを足してから）。
- `review:test` は見本 6 案でビルドする（S387 が main に入って既定の置き場が本物の 100 案になったため。環境変数 `REVIEW_VARIANTS_DIR=tests/fixtures`）。`test_ci_plan.py` 30 本通過。`check_docs.py` 切れ 0 件、スライド OK、`render_slides.py` 問題 0 件。
- `astro dev` で `/`・`/v/V002/`・`/variants/V001.html`・`/compare/` が 200（古い dev サーバが残った状態では 500 になった。止めて `.astro` を消せば直る）。
- pnpm のライセンス: 推移的依存を含め 198 本。GPL・LGPL・NC は 0。
- Rust は触っていないので `mise run check` は回していない。
- CI の `review` ジョブは feature ブランチの `gh workflow run ci.yml -f full=true` で確かめる（結果は最終報告に書く）。

## 残したこと

- main に入った本物の案での確認。S387 の作業中の worktree（読むだけ）の manifest と案 100 本では、ビルド 105 ページと一覧・見比べを目で確かめた。`scoring.md` の 配置・スタイルの列は S387 と同じ「L01 Rumoca 型」の書き方にした。2 段の採点の「選ぶ: ■」は localStorage だけで、`scoring.md` には書き出さない。
- サムネイルは、サーバの HTML に iframe を入れず hydrate 後に作る（`loading="lazy"` だけだと 100 個の iframe が DOM に入る。一覧を開いて 8 個だけになることを確かめた）。
- 各アプリの iframe は、応答する localhost のアプリが無く、表示を確かめていない（応答の判定は `fetch(mode: no-cors)`）。
- 採点は localStorage にしか無い。repo の `doc/design/scoring.md` への反映は人の操作。
- ADR 番号・S 番号は並行の担当と衝突しうる。マージ直前に索引を見て振り直す。
