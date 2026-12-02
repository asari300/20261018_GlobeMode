# S388 `theme-all-uis`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s388-theme-all-uis` |
| worktree | `.git-worktree/s388-theme-all-uis` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S388-theme-all-uis/` |
| セッション記録 | なし（親のセッション `2026-11-02-a2580a13-…` の記録に含まれる） |

## 依頼

1. 全 UI で、ダークモードとライトモードを切り替えられるようにする。
2. フレームワークのアイコン（Svelte など）を右下に出す。公式のロゴは複製せず、使える条件を調べてユーザーの判断用に報告する。

## 決めたこと

- 配色の変数の正は `src/Svelte/src/theme.css`。各アプリは同じ名前・値を写して持ち、共有のビルドの仕組みは足さない（アプリは独立したプロジェクト）。写しの場所は web-apps.md の 2.1。配色の値は変えていない（S387 の採点のあとで変わる見込み）。
- HTML の 8 画面は共有していない（axum・actix-web・Rocket は同じ中身の写し）。同じ断片を 8 か所に入れ、各ページの固定の色を変数に置き換えた。保存した選択は `<head>` で先に当てる（ちらつきを防ぐ）。
- フレームワーク側に仕組みがあるものはそれに乗る: Streamlit はメニューの Theme（既定は OS）のまま、marimo は `pyproject.toml` の `[tool.marimo.display] theme = "system"`（プロジェクトの設定は利用者の設定より強いので、marimo の設定画面の theme は効かなくなる）。VS Code のパネルは変更なし。
- Leptos・Dioxus は既存の 3 択のボタンを残し、`aria-label`（見える文字を含む）と localStorage を足した（select に作り替えない）。
- Svelte の右下は `pointer-events: none`（既存の試験と利用者のクリックを奪わない）。`App.svelte` の変更は import と 1 行。
- ロゴは同梱しない。条件が書いてあったのは Svelte・Astro（条件付き）と Tauri（許諾が要る）だけ。
- 版は分かるものだけ: Svelte（`svelte/package.json`。tsconfig に `resolveJsonModule`）、Astro（`Astro.generator`）、Streamlit・marimo（`__version__`）。Rust のアプリは出さない。

## やったこと

- ウェブアプリ 8 画面: `src/Rust/apps/web-{axum,actix,rocket,loco}/src/index.html`、`src/Python/fastapi_fmt/static/index.html`、`src/Elixir/phoenix_fmt/priv/index.html`、`src/Gleam/wisp_fmt/src/wisp_fmt/page.gleam`、`src/Astro/fmt/src/pages/index.astro`。試験を 1 本ずつ（Rust 3 種は lib.rs の単体試験、Rocket・FastAPI・Phoenix は既存の index の試験に追記、Gleam・Astro は新しい 1 本）。
- Leptos・Dioxus: `style.css`・`src/main.rs`・`Cargo.toml`（web-sys の feature `Storage`）・試験。
- Svelte: `src/lib/FrameworkBadge.svelte`、`App.svelte`、`tsconfig.json`、`tests/test_ui.py` に 1 本。
- Streamlit・marimo の `fmt_app.py` の右下、Streamlit の試験 1 本、ルートの `pyproject.toml`、anywidget の軸の文字色。
- 文書: web-apps.md の 2.1、features.md、roadmap.md、CHANGELOG、`doc/research/framework-logos-2026-12-02.md`。

## 検証

（締めで数字を入れる）

## 残したこと

- 公式のロゴを使うかはユーザーの判断。
- Rust のアプリの crate の版、marimo の残りのノートブックの右下。
