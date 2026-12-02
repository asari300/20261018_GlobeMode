# ADR-0042 見た目の案のレビュー画面は、Svelte の島を持つ Astro の静的サイトにする

- 状態: Accepted（2026-12-02、S389）

## 背景

UI の見た目の案（約 100 種。S387 が `doc/design/variants/` に静的 HTML で作る）を、ユーザーが 1 つの画面で見比べて採点したい。ユーザーの指示は「WebApp は Astro のアイランドアーキテクチャを使用し、全部のレビューができるような統合インターフェースを作成して」。採点は `doc/design/scoring.md` の表に戻す。GlobeMode の各 UI（Svelte・Leptos・Dioxus・整形のウェブアプリ群）も同じ画面から開きたい。

## 決定

1. **`src/Astro/review/` に Astro の静的サイト**（`astro build` → `dist/`）を置く。サーバ・API ルートは持たない（`src/Astro/fmt` は CLI を呼ぶので server 出力だが、こちらは `globe` を呼ばない）。
2. **島は操作のある部品だけ**: 一覧の絞り込み（`client:load`）、サムネイル（`client:visible`。画面に入ってから iframe を読む）、1 案・見比べ・2 段の採点・集計（`client:load`）、各アプリ（`client:idle`）、画面の明暗。カードの並びや見出しは Astro が静的に出す。
3. **島のフレームワークは Svelte だけ**（本体の UI と同じ。`@astrojs/svelte`）。React・Vue などは足さない。島どうしの共有は `store.svelte.ts` の 1 つの状態で、保存は localStorage。Astro の島は別々に hydrate されるので、最初は空で始めて各島が `onMount` で読む（SSR との食い違いを避ける）。
4. **案の HTML は信頼しない**: iframe は `sandbox="allow-scripts"` だけ（`allow-same-origin` は付けない）。明暗は URL の `?theme=` と `postMessage` で伝える（`src` を変えて読み直さない）。「各アプリ」は localhost だけを確かめて開く。
5. **Markdown と JSON の読み書きは島から切り離した純粋な関数**（`src/lib/scoring.ts`）にし、Node の試験で往復（書く → 読む → 書く）を守る。
6. **案の置き場は設定 1 か所**（環境変数 `REVIEW_VARIANTS_DIR`、既定 `doc/design/variants`、無ければ試験の見本 `tests/fixtures` で動いて画面に出す）。`manifest.json` の形は S387 と決め、壊れていればビルドが誤りを全部まとめて出して止まる。
7. CI は別のジョブ `review`（`ci_plan.py` の出力 `review`）。`globe` も Rust も要らないので、`astro`（fmt）のジョブには足さず、ASTRO_FILES を `src/Astro/fmt/*` に狭めた。Playwright は Python（`uv`）で回す（リポジトリの他の UI の試験と同じ。npm の Playwright は足さない）。

## 結果

- 依存は `@astrojs/svelte`・`svelte`・`typescript`（dev。peer）の 3 つ。MIT と Apache-2.0 で、推移的依存の MPL-2.0 は fmt と同じ Vite の `lightningcss`（ビルド時だけ）。[licenses.md](../licenses.md) に書いた。
- 見本の 6 案で、一覧 → 1 案 → 採点 → 書き出しが Playwright で通る。本物の案（S387）は置けば同じ画面で動く。
- 採点はブラウザの localStorage にしか無い。消えないよう、書き出して `doc/design/scoring.md` に置くのは人の操作（画面は repo のファイルを書かない）。
