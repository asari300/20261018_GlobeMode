# S398 `framework-logos`

| | |
| --- | --- |
| 日付 | 2026-12-03 |
| ブランチ | `feature/s398-framework-logos` |
| worktree | `.git-worktree/s398-framework-logos` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S398-framework-logos/` |
| セッション記録 | なし（親のセッション `2026-11-02-a2580a13-…` の記録に含まれる） |

## 依頼

ユーザーが 2026-12-03 に「フレームワークの公式ロゴを使う」と決めた。S388 の右下の表示のうち、利用条件が許すものを公式のロゴに替える。許諾が要る・不明のものは替えず、問い合わせの案をつける（送らない）。

## 決めたこと

- 15 件（S388 の 14 件と WebAssembly）を一次資料で調べ直し、判定: 条件付きで使える 4（Svelte・Astro・Streamlit・WebAssembly）、許諾が要る 1（Tauri。ロゴは README が CC-BY-NC-ND）、不明 10（Leptos・Dioxus・axum・actix-web・Rocket・Loco・FastAPI・Phoenix・Gleam・marimo）。詳細は `doc/research/framework-logos-2026-12-03.md`。
- 不明は、リポジトリの MIT・Apache-2.0 が商標に及ばない（Apache-2.0 §6）ことと、方針が見つからないことから替えない。FastAPI は登録商標と明記されているのに方針が無いので特に避けた。Rocket の docs は GPL-3.0。
- Astro は、ワードマークだけ（ロゴマークは書面の同意が要る）を astro.build へのリンクとして高さ 24 px で使う。「Built with」の表示の解釈は press ページに文言が無いので、ユーザーの判断に残した。
- WebAssembly はロゴの作者のリポジトリの CC0（採用の経緯は WebAssembly/design の Issue 980）。商標の方針は【未確認】。wasm の版の Svelte の UI にだけ入れた（Leptos・Dioxus の画面の wasm 表示は文字のまま）。
- 置き場は `src/Svelte/src/assets/logos/` の 1 か所。Astro・Streamlit は写し。改変なし（Streamlit の写しは改行・字下げの除去と根の width・height だけ）。
- 配布物の台帳は `doc/licenses.md` の 5 とフォルダの README。`release.yml` は変えない（ロゴは npm・Cargo の依存でない）。
- 表示の文言は「Built with …」の `title` と `aria-label`。README に商標の旨（英語・日本語）と TAURI の帰属の注記。

## やったこと

- `src/Svelte/src/assets/logos/`（SVG 5 つ、README）、`src/Svelte/src/lib/FrameworkBadge.svelte`、`src/Svelte/tests/test_ui.py`（右下の検査に img と名前）、新しい `src/Svelte/tests/test_logos.py`、`mise.toml`（ui:check に追加）。
- `src/Astro/fmt/src/pages/index.astro`（明暗で切り替えるワードマーク、リンク）、`test/api.test.mjs`。
- `src/Python/streamlit/fmt_app.py`・`test_fmt_app.py`。
- 文書: research 2026-12-03、licenses.md の 5、web-apps.md の 2.1、features.md、roadmap.md、CHANGELOG、doc/design/apply.md、README、セッション文書。

## 検証

- Rust は触っていないので `mise run check` は回していない。
- `test_logos.py`: OK（SHA256 一致、コントラスト: Svelte 3.53（明）/ 5.35（暗）、WebAssembly 5.34 / 3.54、Streamlit 3.30 / 5.73、Astro 17.58（明）/ 18.92（暗））。
- Astro: `pnpm test` 10 pass、`pnpm build` 成功、Chromium で明暗とも表示（高さ 24 px、背景に合う版が出る）を目で確認。
- Streamlit: `pytest` 5 passed（写しの一致を含む）。
- Svelte: `pnpm check` 0 errors、`pnpm build` 成功、Chromium で明暗の右下を目で確認。`test_ui.py` は右下の検査（img 2 つ・名前・コントラスト）まで通り、続く MSL.json の項目で落ちた（この worktree に data/msl が無い。変更と無関係。CI の `ui` が回す）。
- `check_docs.py`: デッキ OK、相対リンク切れ 0 件。`render_slides.py`（自分のデッキ）: 問題 0 件。

## 残したこと

- ユーザーの判断: 11 件に問い合わせるか（案は research。送っていない）。Astro の「Built with」の解釈。
- Leptos・Dioxus の wasm 表示にロゴは付けていない。
