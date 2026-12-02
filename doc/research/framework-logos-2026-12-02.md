# フレームワークの公式ロゴの利用条件（S388、2026-12-02）

S388 で各 UI の右下にフレームワークの名前を出した。アイコンは公式のロゴを複製せず、頭文字か四角の自作の inline SVG にした。公式のロゴを使えるかの判断材料として、各フレームワークのロゴ・商標の条件を調べた。

- 確認日はすべて 2026-12-02。開いたページに書いてあることだけを書き、見つからなかったものは【未確認】とした。
- 「コードが MIT・Apache-2.0 だからロゴも自由に使える」とは言えない。著作権のライセンスに商標の使用許諾は含まれない。
- Tauri の商標ガイドラインには、利用者のアプリが TAURI を使っていると書いてよいとある。名前を文字で出すことは条件の範囲に入る。

| フレームワーク | 公式ロゴの扱い（条件の要約） | 同梱して表示してよいか | 出典 URL |
| --- | --- | --- | --- |
| Svelte | sveltejs/branding の README の「Conditions of usage」: Svelte が他の製品を後援・推奨していると思わせない。互換性・動作を示すためにロゴを使うなら正確に行う。ロゴ自体の著作権ライセンスの記載は無い | 条件付き（「Svelte で作った」の表示は互換性の表示に当たると読める。推奨と誤認させない） | <https://github.com/sveltejs/branding> |
| Tauri | 商標ガイドライン: ロゴは拡大縮小以外の改変不可。公式・推奨と誤認させる使い方は不可。「If you wish to use our logos, please contact us to discuss license terms」。文字で「アプリが TAURI を使っている」と書くのは可。商標の帰属の注記が要る | 条件付き（ロゴ画像は個別の許諾が要る書きぶり。文字の表記は可） | <https://v2.tauri.app/about/trademark/> |
| Leptos | リポジトリ（MIT）と公式サイトにロゴ・商標の記載が無い | 【未確認】 | <https://github.com/leptos-rs/leptos>、<https://leptos.dev/> |
| Dioxus | リポジトリ（MIT OR Apache-2.0）にロゴ・商標の記載が無い。公式サイトの brand ページは調べていない | 【未確認】 | <https://github.com/DioxusLabs/dioxus> |
| axum | リポジトリ（MIT）にロゴ・商標の記載が無い | 【未確認】 | <https://github.com/tokio-rs/axum> |
| actix-web | リポジトリ（MIT OR Apache-2.0）にロゴ・商標の記載が無い | 【未確認】 | <https://github.com/actix/actix-web> |
| Rocket | README は「ウェブサイトの docs は別の条件（docs/LICENSE）」とする。ロゴの記載は無く、docs/LICENSE がロゴに及ぶかは判断できない | 【未確認】 | <https://github.com/rwf2/Rocket>、<https://raw.githubusercontent.com/rwf2/Rocket/master/docs/LICENSE> |
| Loco | リポジトリ（Apache-2.0）にロゴ・商標の記載が無い。loco.rs は調べていない | 【未確認】 | <https://github.com/loco-rs/loco> |
| Astro | press ページの Guidelines: Astro のサイトへのリンク、製品が Astro に対応していることを示す使い方は可。アプリ・サイトのアイコンにする、自分のロゴに含める、改変・色の変更は不可 | 条件付き（無改変で、アプリのアイコンにしない） | <https://astro.build/press/> |
| FastAPI | ドキュメントのフッター: 「The FastAPI trademark is owned by @tiangolo and is registered in the US and across other regions.」。ロゴの使用条件は無い | 【未確認】（登録商標。条件は見つからない） | <https://fastapi.tiangolo.com/> |
| Phoenix | README はソースが MIT とするだけで、ロゴの記載は無い | 【未確認】 | <https://github.com/phoenixframework/phoenix> |
| Gleam（wisp） | branding のページにロゴ（Lucy）の使用条件の記載が無い。wisp は個別に調べていない | 【未確認】 | <https://gleam.run/branding/> |
| Streamlit | リポジトリ（Apache-2.0）にロゴ・商標の記載が無い。公式のロゴの使用規約は見つからない | 【未確認】 | <https://github.com/streamlit/streamlit> |
| marimo | リポジトリ（Apache-2.0）と marimo.io にブランド・プレスの規約のページが見当たらない | 【未確認】 | <https://github.com/marimo-team/marimo>、<https://marimo.io/> |

## ユーザーの判断用のまとめ

- 条件が書いてあり、満たせば使えそうなもの: Svelte（推奨と誤認させない）、Astro（無改変・アプリのアイコンにしない）。
- 許諾が要るもの: Tauri（ロゴは問い合わせ。文字の「Tauri」は今のままでよい）。
- 残り 11 件は条件が見つからない。使うなら各プロジェクトに問い合わせるか、brand のページを探し直す。
- 今の実装（名前の文字と自作の頭文字の図）は、どのロゴも同梱していない。
