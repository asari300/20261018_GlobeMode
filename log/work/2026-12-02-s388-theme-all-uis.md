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

- `mise run check`: 通った（`test result: ok` 105 件、失敗 0。main を取り込んだあと）。ルートの workspace の Rust は変えていない。
- ウェブアプリの試験（`GLOBE_BIN` は共有 target の release の `globe`）: FastAPI 13 passed、Phoenix 12 tests 0 failures、Gleam wisp 10 passed、Astro 8 pass、Streamlit 5 passed。Rust の 4 種（axum・actix・rocket・loco）は手元では回していない（CI のジョブ `web` が `cargo test`）。
- HTML の 8 画面を Playwright で静的に開き、明・暗の両方で body のコントラスト 17.2（明）・16.0（暗）、select で切り替え → 再読み込みで残ることを確かめた（使い捨ての確認。試験には入れていない）。
- Leptos: `leptos:build`（release の wasm32、37 分）、fmt・clippy 通過、`cargo deny` は url 2.5.8 の RUSTSEC-2026-0592 で落ちたので `cargo update -p url --precise 2.5.9` で通した。`test_leptos.py` OK（`GM-SMOKE check=ok simulate=ok msl=ok`。dist に MSL.json を写して回した）。
- Dioxus: 同じ（build 36 分、fmt・clippy 通過、url 2.5.9 で deny 通過、`test_dioxus.py` OK）。
- Svelte: `pnpm check`（svelte-check）0 errors。`test_ui.py` の 1 本は手元では回していない（wasm:build が要る。CI のジョブ `ui` の `mise run ui:check`）。
- `check_docs.py`: S388 のデッキ OK、相対リンク 6110 件中の切れ 0 件。`render_slides.py`: S388 のデッキ 7 枚 × 3、問題 0 件。
- ステージした差分の漏洩検査: 0 件。
- url の advisory は desktop・web-actix・web-loco の Cargo.lock にも残る（どれも 2.5.8。ルートの workspace には url が無い）。触っていない。

## 残したこと

- 公式のロゴを使うかはユーザーの判断。
- Rust のアプリの crate の版、marimo の残りのノートブックの右下。
