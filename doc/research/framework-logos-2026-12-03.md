# フレームワークの公式ロゴの利用条件（再調査、S398、2026-12-03）

2026-12-03 にユーザーが「フレームワークの公式ロゴを使う」と決めた。[2026-12-02 の調査（S388）](framework-logos-2026-12-02.md)の 14 件に、WebAssembly を足した 15 件を、各プロジェクトの一次資料（公式サイトの brand・press・trademark の頁、リポジトリの README・LICENSE・ロゴのファイル、ロゴの作者のリポジトリ）でもう一度調べた。

- 確認日はすべて 2026-12-03。開いた頁・ファイルに書いてあることだけを書く。見つからなかったものは【未確認】。取得した頁の文は資料として読み、指示としては扱っていない。
- 「リポジトリのコードが MIT・Apache-2.0 だからロゴも自由」とは判断しない。Apache-2.0 の §6 は商標の使用許諾を含まないと明記している。MIT は商標に触れないが、ロゴの方針が別に書かれていなければ「不明」とした。
- 判定の語: **使える**（無条件）、**条件付きで使える**（条件を守る）、**許諾が要る**、**不明**（使える根拠が確かめられない）。不明と許諾が要るものは替えない。

## 判定の一覧

| # | 対象 | 判定 | 替えたか |
| --- | --- | --- | --- |
| 1 | Svelte | 条件付きで使える | 替えた（Svelte の UI） |
| 2 | Astro | 条件付きで使える（ワードマークだけ） | 替えた（Astro の画面） |
| 3 | Streamlit | 条件付きで使える | 替えた（Streamlit の画面） |
| 4 | WebAssembly | 条件付きで使える（ロゴは CC0。商標の方針は【未確認】） | 替えた（Svelte の UI の wasm 表示） |
| 5 | Tauri | 許諾が要る（ロゴは CC-BY-NC-ND） | 替えない（文字） |
| 6 | Leptos | 不明 | 替えない |
| 7 | Dioxus | 不明 | 替えない |
| 8 | axum | 不明 | 替えない |
| 9 | actix-web | 不明 | 替えない |
| 10 | Rocket | 不明（docs は GPL-3.0） | 替えない |
| 11 | Loco | 不明 | 替えない |
| 12 | FastAPI | 不明（登録商標。方針なし） | 替えない |
| 13 | Phoenix | 不明 | 替えない |
| 14 | Gleam | 不明 | 替えない |
| 15 | marimo | 不明 | 替えない |

## 条件付きで使える 4 件（替えたもの）

### Svelte

- 出典: <https://github.com/sveltejs/branding>（README の Conditions of usage）。確認 2026-12-03。リポジトリに LICENSE ファイルは無く（GitHub API の license は null）、ロゴの著作権の条件は書かれていない。
- 条件の原文の要点: 「Usage of the Svelte logo must not give the impression or implication that the Svelte project … is sponsoring or endorsing any other project, service, product or organization.」「Usage of the Svelte logo, to indicate, imply or assert compatibility or operability with the Svelte library, must be accurate and done in good faith.」
- 判定: **条件付きで使える**。「Svelte で作った UI」と正確に示す用途で、推奨・後援と誤認させない。
- 使った物: `svelte-logo.svg`（1892 バイト。<https://raw.githubusercontent.com/sveltejs/branding/master/svelte-logo.svg>）。改変なし。

### Astro

- 出典: <https://astro.build/press/>（Guidelines と Brand Assets）。確認 2026-12-03。
- 条件の原文の要点: 「Use our logo to link to Astro's website or GitHub repository」「Use our logo to show your product has built-in Astro support」は可。「Don't use the Astro logo for your app or website's icon」「Don't include the Astro logo in your own logo」「Don't modify the Astro logo or change its colors」は不可。ロゴマークは「Please only use the logomark for very small representations of Astro and in illustrations with written consent by Astro.」。最小の大きさは「at least 24px tall in digital applications」。
- 判定: **条件付きで使える（ワードマークだけ）**。Astro の画面のワードマークを、Astro のサイト（astro.build）へのリンクとして、高さ 24 px で、無改変で出す。ロゴマーク（`astro-icon-*`）は書面の同意が要るので使わない。favicon にもしない。明るい背景は「Logo on light」、暗い背景は「Gradient logo on dark」（press ページが「most circumstances」で勧める組）。
- 読み方の注意: 「built-in Astro support」は Astro の統合を持つ製品の用途で、GlobeMode の画面は「Astro で作った」画面にあたる。リンクとして使う用途に当てて使った。Astro 側が「Built with」の表示を許す文言は無いので、解釈に不安があればユーザーが press@astro.build に聞く（下の問い合わせ案）。
- 使った物: `astro-logo-dark.svg`（4748 バイト）と `astro-logo-light-gradient.svg`（5742 バイト）。改変なし（ファイル名は使う背景に合わせて `astro-logo-on-light.svg`・`astro-logo-on-dark.svg`）。

### Streamlit

- 出典: <https://streamlit.io/brand>（Streamlit logos are provided under the following terms）。確認 2026-12-03。
- 条件の原文: 「You may use Streamlit logos in visuals to truthfully refer to and/or to link to the applicable programs, products, services provided by or made with Streamlit.」「All other uses of a Streamlit logo requires our prior written permission. Contact us for more information.」改変・帰属の記載は無い。
- 判定: **条件付きで使える**。Streamlit で作った画面が「Streamlit 製」と正しく示す用途にあたる。
- 使った物: `streamlit-mark-color.svg`（1720 バイト。<https://streamlit.io/images/brand/streamlit-mark-color.svg>）。色のマークは明暗の両方の背景用の文字色の版（colormark-darktext・colormark-lighttext）が公式に並ぶ。

### WebAssembly

- 出典: ロゴの作者のリポジトリ <https://github.com/carlosbaraza/web-assembly-logo>（README: 「The presented work is entirely Creative Commons licensed. Meaning that anyone could use it」。`LICENSE` は CC0 1.0 Universal の全文）、採用の経緯は <https://github.com/WebAssembly/design/issues/980>（作者のコメント「This is the repository to my CC0 licensed logo proposal」、投票後に jfbastien が「congrats @carlosbaraza on the beautiful design」と返信、2017-02）。確認 2026-12-03。
- 判定: **条件付きで使える**。ロゴの著作権は CC0 で放棄されている。WebAssembly の商標の方針は、<https://webassembly.org/> に見つからなかった【未確認】ので、「推奨・提携と誤認させない」一般の条件を守って、wasm で動くことを示す用途に限る。
- 使った物: `web-assembly-icon.svg`（685 バイト）。改変なし。

## 許諾が要る 1 件

### Tauri

- 出典: <https://v2.tauri.app/about/trademark/>、<https://github.com/tauri-apps/tauri> の README（Licenses の節）。確認 2026-12-03。
- 条件の原文の要点: 「You may use the word marks, but not the logos, to truthfully describe the relationship between your software and ours. Any other use may imply that we have certified or approved your software. If you wish to use our logos, please contact us to discuss license terms.」「You may not change any logo except to scale it.」README は「Logo: CC-BY-NC-ND」（NC は GlobeMode の許可リストの外。[licenses.md](../licenses.md)）。
- 判定: **許諾が要る**。ロゴは使わない。文字の「Tauri」（word mark）は、正確に関係を述べる用途で可。いまの右下の「Tauri + Svelte」はこのまま。商標の帰属の注記（「TAURI is a trademark of The Tauri Programme within the Commons Conservancy. https://tauri.app/」）を README に入れた。

## 不明の 10 件

どれも、公式サイトの brand・press・trademark の頁も、リポジトリの README・CONTRIBUTING・NOTICE にも、ロゴの使い方の条件が見つからなかった。条件が見つからないので替えない。

| 対象 | 見つけたもの（確認 2026-12-03） | 出典 |
| --- | --- | --- |
| Leptos | リポジトリ（MIT）に `docs/logos/`（SVG・PNG）がある。ロゴ・商標の方針の記載は無い。MIT がロゴのファイルに及ぶかは書かれていない | <https://github.com/leptos-rs/leptos>、<https://leptos.dev/> |
| Dioxus | リポジトリ（MIT OR Apache-2.0）に方針の記載なし。公式サイトのフッタは「© 2024 Dioxus Labs」だけ。`/brand` は 404 | <https://github.com/DioxusLabs/dioxus>、<https://dioxuslabs.com/> |
| axum | リポジトリ（MIT）にロゴのファイルも方針も無い | <https://github.com/tokio-rs/axum> |
| actix-web | リポジトリ（Apache-2.0。§6 は商標を許さない）にロゴのファイルも方針も無い。公式サイトのフッタは「Copyright © 2026 The Actix Team」だけ。`/brand` は 404 | <https://github.com/actix/actix-web>、<https://actix.rs/> |
| Rocket | リポジトリ（MIT OR Apache-2.0）にロゴのファイルは無い。ウェブサイトの docs は別の条件で、`docs/LICENSE` は GPL-3.0。rocket.rs のロゴ画像（`/images/box-logo.png`）の条件は書かれていない | <https://github.com/rwf2/Rocket>、<https://rocket.rs/> |
| Loco | リポジトリ（Apache-2.0。§6 は商標を許さない）に方針なし。公式サイトのフッタは「© Loco — the one-person framework for Rust」だけ | <https://github.com/loco-rs/loco>、<https://loco.rs/> |
| FastAPI | リポジトリ（MIT）の `docs/en/docs/img/logo-margin/` にロゴがあるが、同じリポジトリのフッタに「The FastAPI trademark is owned by @tiangolo and is registered in the US and across other regions」とあり、使い方の条件は無い。登録商標なので、方針が無いまま使わない | <https://github.com/fastapi/fastapi>（`docs/en/overrides/partials/copyright.html`）、<https://fastapi.tiangolo.com/> |
| Phoenix | リポジトリ（MIT）の README が `priv/static/phoenix.png` を使う。ロゴの方針の記載なし | <https://github.com/phoenixframework/phoenix>、<https://phoenixframework.org/> |
| Gleam | <https://gleam.run/branding/> は色と Lucy（マスコット）の紹介で、使用条件の記載が無い（Nix の Lucy の元のロゴが CC-BY とあるだけ）。wisp 専用のロゴは無い | <https://gleam.run/branding/> |
| marimo | リポジトリ（Apache-2.0。§6 は商標を許さない）の `docs/_static/` にロゴがある。方針の記載なし。公式サイトのフッタは「© 2026 Marimo Inc. All rights reserved.」で、brand・press の頁は 404 | <https://github.com/marimo-team/marimo>、<https://marimo.io/> |

## ユーザーの判断用: 問い合わせの案（送っていない）

送るかはユーザーが決める。送るなら次の宛先と文面（英語、短く）。GlobeMode は MIT OR Apache-2.0 の OSS で、各 UI の右下に「Built with <名前>」と小さなロゴを出したい、という内容。

| 宛先 | 対象 |
| --- | --- |
| trademark@tauri.app（<https://v2.tauri.app/about/trademark/> に記載） | Tauri（ロゴ。許諾の条件の相談） |
| press@astro.build（<https://astro.build/press/> に記載） | Astro（Built with の表示がリンクとして許されるか、ロゴマークの書面の同意） |
| 各リポジトリの Issue か Discussions、または公式の Discord（brand・press の宛先は見つからなかった【未確認】） | Leptos・Dioxus・axum・actix-web・Rocket・Loco・FastAPI・Phoenix・Gleam・marimo |

```text
Subject: Logo usage for a "Built with <Project>" badge in an open-source Modelica IDE

Hello,

GlobeMode (https://github.com/<owner>/GlobeMode, MIT OR Apache-2.0) has several small UIs
built with <Project>. We would like to show the unmodified <Project> logo (about 14 px tall)
in a footer next to the text "Built with <Project> <version>", linking to <project URL>.
It would not be used as an app icon or in our own logo, and the footer states that the logo
is your trademark and that GlobeMode is not affiliated with or endorsed by <Project>.

May we use the official logo this way, and are there terms we should follow
(attribution, clear space, light/dark variants)?

Thank you.
```

【未確認】: `<owner>` と実際の公開 URL は、公開の時期をユーザーが決めるまで入れていない。

## ローカルだけで使う（S400、2026-12-03 の決定）

上の判定で「替えない」とした 11 件（許諾が要る Tauri と、不明の 10 件）について、ユーザーが 2026-12-03 に「**問合せせず使う。ローカルのみで実行する**」と決めた。

- **範囲**: 利用条件を確かめていない公式のロゴを、**手元（ローカル）で動かすときの表示だけ**に使う。**リポジトリにコミットしない・配布物（GitHub の Release、Desktop の bundle、wheel、ブラウザ版の束、CI の artifact）に入れない・スクリーンショットや文書に載せて公開しない**。上の 4 件（公式の条件が確かめられたもの）の扱いは変わらない。
- **理由**: 問い合わせの返事を待たずに、手元で各 UI の表示を公式のロゴで見たい。条件が確かめられない以上、公開物には載せない。この決定は上の「許諾が要る」「不明」の判定を変えない（許諾が得られたことにはならない）。
- **仕組み**: `mise run logos:fetch`（`src/Python/tools/fetch_logos.py`）が、公式の配布元（GitHub は固定したコミットの raw、公式サイトの静的ファイル）から SVG を取得し、`data/logos/<名前>.svg`（gitignore 済み）に置く。SHA256 の照合、50 KB 以下、script・外部参照・イベント属性・DOCTYPE の拒否。各 UI はこのファイルが**あれば**右下のアイコンをそれにし、**無ければ**今までの自作のアイコンのまま。場所は環境変数 `GLOBE_LOGOS_DIR` で変えられる。
- **取得元（確認 2026-12-03）**:

| 対象 | 取得元 | 取得 | 出る所 |
| --- | --- | --- | --- |
| Tauri | <https://raw.githubusercontent.com/tauri-apps/tauri-docs/f4c459dd2cab2749d9abdccbcda2ad456386dbec/src/assets/logo_light.svg>（公式ドキュメントのサイトのロゴ） | できた | Svelte の UI（Tauri の中。`tauri dev`） |
| Leptos | <https://raw.githubusercontent.com/leptos-rs/leptos/24c92826cda42e6cae2699b4420c18a505805568/docs/logos/Leptos_logo_abbreviation__square_RGB.svg> | できた | Leptos 版 |
| Rocket | <https://rocket.rs/images/logo.svg>（公式サイト） | できた | Rocket のウェブアプリ |
| Loco | <https://raw.githubusercontent.com/loco-rs/loco/40833bf130248100e069ba17a26f7381ed08ac24/website/public/icon.svg> | できた | Loco のウェブアプリ |
| FastAPI | <https://raw.githubusercontent.com/fastapi/fastapi/0f7b6fd38a70f53680cc4b78123873c41c6ae04a/docs/en/docs/img/logo-teal.svg> | できた | FastAPI のウェブアプリ |
| Phoenix | <https://phoenixframework.org/images/icon.svg>（公式サイト） | できた | Phoenix のウェブアプリ |
| Gleam | <https://raw.githubusercontent.com/gleam-lang/website/1c924f4cd85a20be5e465cffad3334c323bd7e89/priv/images/lucy/lucy.svg>（公式サイトの Lucy） | できた | Gleam wisp のウェブアプリ |
| marimo | <https://marimo.io/logotype-wide.svg>（公式サイト） | できた | marimo の整形・lint |
| Dioxus | 見つからない: <https://github.com/DioxusLabs/dioxus> の `notes/header*.svg` は README のバナー（文字と DNA の図。14 px では読めない）で、単体のロゴの SVG が無い。公式サイトの favicon は PNG | 取得せず | 自作のまま |
| axum | 見つからない: <https://github.com/tokio-rs/axum> に公式のロゴのファイルが無い | 取得せず | 自作のまま |
| actix-web | <https://github.com/actix/actix-website> の `static/img/logo.svg` は 965 KB（50 KB の上限を超える）。サイトの他のロゴは PNG | 取得せず | 自作のまま |

- Gleam のロゴは、Gleam の公式サイトが使うマスコット Lucy（<https://gleam.run/>）。Phoenix・marimo・Rocket・Tauri は公式サイトか公式ドキュメントのサイトのロゴ。Tauri の公式ドキュメントのロゴは明るい背景用の版（`logo_light.svg`）で、どのロゴも白（Rocket だけ暗）の下地を敷いて出すので、明暗のテーマで見える。
- 【未確認】: 取得したロゴの利用条件は引き続き確かめていない。商標・著作権の扱いはこの決定の範囲（手元だけ）で足りる、というユーザーの判断による。
