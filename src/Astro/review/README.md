# GlobeMode 見た目のレビュー（Astro）

UI の見た目の案（約 100 種。`doc/design/variants/`）と GlobeMode の各 UI を、**1 つの画面で見比べて採点する**静的サイトです（S389）。
サーバは要らず、`astro build` で `dist/` に出ます。島（操作のある部品）だけが Svelte で、ほかは静的な HTML です。

English summary: A static Astro site (Svelte islands only where interaction is needed) to browse, compare and score the UI design variants under `doc/design/variants/` and to list/open GlobeMode's own UIs. Scores live in localStorage and round-trip to `doc/design/scoring.md` (Markdown) or JSON. Score with `mise run review:serve` (static build + `astro preview`, stable); edit the UI with `mise run review:dev`; test with `mise run review:test`.

## 起動

前提: mise で node と pnpm が入っていること（リポジトリ直下の `mise.toml`）。

```bash
mise run review:serve    # 採点はこちら。ビルドして静的に配る http://localhost:4322（源のファイルが変わっても動き続ける）
mise run review:dev      # 画面を直すとき。開発サーバ http://localhost:4322（fmt の Astro は 4321 なので同時に動く）
mise run review:build    # dist/ に静的サイト。どの静的サーバでも配れる（例: python3 -m http.server -d src/Astro/review/dist）
mise run review:test     # Node の試験 → 見本 6 案でビルド → Playwright（本物の案があっても画面の試験は見本で回す）
```

`review:serve` と `review:dev` はどちらも 4322 なので、同時には動かせない。採点中にそのチェックアウトで `review:test` を回さない（`dist/` を見本の 6 案で作り直すため）。

### dev が全経路 500 になった件（S399）

Astro 7.4.4〜7.4.8 では、依存の最適化の cache（`node_modules/.vite`）が無い最初の `astro dev` だけ、全ページが HTTP 500（`Unexpectedly unable to find a component instance for route /`）になり、止めて起動し直すまで戻らなかった。`mise run review:dev` は毎回 `pnpm install --frozen-lockfile` を回すので、cache が消えた直後に当たりやすい。
**7.4.9 以降で直る**（7.4.4・7.4.7・7.4.8 で 500、7.4.9・7.4.10・7.4.13 で 200 を確かめた）ので 7.4.13 に上げた。更新履歴に明記はなく、原因は【推定】: dev の環境の登録が、リクエストが見る manifest と別の物に付いていた（7.4.13 の `vite-plugin-app/handle-request.js` が登録を引き継ぐ）。`@sveltejs/vite-plugin-svelte` の「cache が無いと optimizeDeps.force を立てる」ことは原因ではない（`prebundleSvelteLibraries: false` で消しても 500 だった）。
試験 `test/dev-cold.test.mjs` が、空の `REVIEW_CACHE_DIR`（一時ディレクトリ。使用中の cache には触れない）で dev を起動し、`/`・`/stage/`・`/v/V001/` が 200 になることを確かめる（約 5 秒）。

## 案の置き場

設定は 1 か所です（`src/lib/load.ts`）。

| 順 | 場所 | 使うとき |
| --- | --- | --- |
| 1 | 環境変数 `REVIEW_VARIANTS_DIR` | 別の場所の案を見たい |
| 2 | `doc/design/variants/`（`manifest.json` があるとき） | 既定（S387。100 案） |
| 3 | `tests/fixtures/`（3 配置 × 2 スタイルの見本 6 案） | 1 も 2 も無いとき。画面の上に「見本の案」と出る |

`manifest.json` の形（S387 と決めた）: `{"axes":[{id,name,criteria}], "layouts":[{id,name,note}], "styles":[{id,name}], "variants":[{id,layout,style,file,title,tools}]}`。`file` は manifest からの相対の `.html`。
壊れていると、ビルドが誤りを全部まとめて出して止まります（`src/lib/manifest.ts`）。
置き場の `.html` と画像・css は `/variants/` で配ります（`manifest.json` は配らない）。各案は `?theme=light|dark` で始まり、親からの `postMessage({type:"gm-theme", theme})` で明暗が変わります。

## 画面

| 画面 | URL | 島 | できること |
| --- | --- | --- | --- |
| 一覧 | `/` | `GalleryControls`（`client:load`）、`Thumb`（`client:visible`） | 全案の縮小表示（画面に入ったものだけ読む）。配置・スタイル・道具・採点済みで絞り込み、合計点で並べ替え |
| 1 案 | `/v/V001/` | `Viewer`（`client:load`） | 大きな iframe、明暗（`t`）、幅 1440・1024・390、前後（←→）、軸の選択（↑↓）、点（1〜5。0 で消す）、メモ。軸の基準を横に出す |
| 見比べ | `/compare/?ids=V001,V003` | `Compare`（`client:load`） | 2〜4 案を横に並べ、明暗を同時に切り替える。URL で共有できる |
| 2 段の採点 | `/stage/` | `TwoStage`（`client:load`） | ① 配置の代表 1 案を並べて 3 つ選ぶ → ② 選んだ配置の案を採点 |
| 集計 | `/summary/` | `Summary`（`client:load`） | 順位（1 軸あたりの平均）、軸ごとの平均、上位 N 案、書き出しと読み込み |
| 各アプリ | `/apps/` | `Apps`（`client:idle`） | Svelte・Leptos・Dioxus・整形のウェブアプリ 10 実装の名前・起動のコマンド・URL。localhost が応答していれば iframe で開く |

画面全体の明暗は右上の「OS に合わせる・明・暗」（`ThemeSwitch`）。キーボードだけで一覧から採点まで通ります。

## 採点の保存と書き出し

- 島の状態は localStorage（キー `globe-review-scores-v1`。壊れていたら空から）。別のタブの採点も `storage` イベントで取り込む。
- **書き出し**: 集計の画面で `scoring.md`（`| id | 配置 | スタイル | <軸の name…> | 合計 | メモ |`、1 行 1 案。配置・スタイルの列は `L01 Rumoca 型` のように id と名前）をダウンロード・クリップボードへ。JSON（`{id: {scores: {軸の id: 点}, memo}}`）も出せる。
- **読み込み**: 既存の `scoring.md`（または JSON）を貼り付けか、ファイル選択で読む。同じ id の採点は読んだもので置き換わり、表に無い案は触らない。
- Markdown の読み書きは島から切り離した `src/lib/scoring.ts`（純粋な関数）。メモの `|`・`\`・改行は `\|`・`\\`・`<br>` で書く。

## 守り

- 案の iframe は `sandbox="allow-scripts"` だけ（`allow-same-origin` は付けない。案の HTML は信頼しない）。
- 「各アプリ」は localhost・127.0.0.1 だけを確かめて開く（`src/lib/apps.ts` の `isLocal`。外部の URL は開かない）。アプリの iframe は別のポート＝別の origin なので `allow-same-origin` を付けても、この画面の保存には触れない。
- 外部 CDN を使わない。

## 検査

| 試験 | 中身 |
| --- | --- |
| `test/lib.test.mjs`（`node --test`） | scoring.md の往復（書く → 読む → 書く で同じ。メモに `|`・`\`・改行）、合計、範囲外の点・未知の軸・未知の案、JSON、壊れた manifest の誤り、絞り込み・順位・平均、各アプリが localhost だけ、`doc/design` の本物の manifest と空の `scoring.md` が警告なしで読め、書き戻した見出しと V001 の行が `scoring.md` と同じ（あるときだけ） |
| `test/dev-cold.test.mjs`（`node --test`） | 冷えた cache の `astro dev` で `/`・`/stage/`・`/v/V001/` が 200（S399。astro 7.4.4〜7.4.8 では 500） |
| `tests/test_review.py`（Playwright） | 見本 6 案で 一覧（絞り込み）→ 1 案（sandbox、明暗が iframe に届く、3 軸をキーだけで採点）→ 集計（書き出した Markdown とダウンロードに点が入る）→ 貼り付けで読み込み → 見比べ・2 段・各アプリが開く。console の error と外への要求は失敗 |

CI は ci.yml のジョブ `review`（`ci_plan.py` の出力 `review`。`src/Astro/review/**` と `doc/design/variants/**` の変更で回る）。

## 依存

直接の依存（`package.json`）は次のとおり。島のフレームワークは Svelte だけ（本体の UI `src/Svelte` と同じ）。

| 名前 | 版 | ライセンス | 出典 URL | 確認日 |
| --- | --- | --- | --- | --- |
| astro | 7.4.13 | MIT | https://www.npmjs.com/package/astro | 2026-12-03 |
| @astrojs/svelte | 9.1.6 | MIT | https://www.npmjs.com/package/@astrojs/svelte | 2026-12-02 |
| svelte | 5.57.3 | MIT | https://www.npmjs.com/package/svelte | 2026-12-02 |
| typescript（dev。`@astrojs/svelte` の peer） | 6.0.3 | Apache-2.0 | https://www.npmjs.com/package/typescript | 2026-12-02 |

`pnpm licenses list`（2026-12-03）で推移的依存を含め計 197 パッケージ。MIT 169、ISC 7、BSD-2-Clause 8、Apache-2.0 4、BSD-3-Clause 3、BlueOak-1.0.0 3、MPL-2.0 2（Vite の `lightningcss` とその linux-x64 のバイナリ。ビルド時だけ）、CC0-1.0 1。GPL・LGPL・NC は 0。
`pnpm-workspace.yaml` で astro の optional な `sharp`（LGPL）を除外している（画像機能は使わない。`src/Astro/fmt` と同じ）。
