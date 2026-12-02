# 公式ロゴ（S398）

右下のフレームワークの表示（S388）に使う、各プロジェクトの公式ロゴ。**このフォルダが正**で、Astro の画面と Streamlit の画面には同じ SVG の写しを入れる（[doc/web-apps.md](../../../../../doc/web-apps.md) の 2.1）。**改変しない**（大きさの指定と、Streamlit の写しの改行・字下げの除去だけ）。判断の根拠は [doc/research/framework-logos-2026-12-03.md](../../../../../doc/research/framework-logos-2026-12-03.md)、全体の扱いは [doc/licenses.md](../../../../../doc/licenses.md) の「ロゴ・商標」。

Each logo is a trademark of its own project. GlobeMode is not affiliated with, sponsored by, or endorsed by any of these projects; the logos only say what the UI was built with.
各ロゴは各プロジェクトの商標で、GlobeMode は各プロジェクトと提携・後援の関係にない。ロゴは「これで作った」ことを示すだけ。

| ファイル | 取得元（取得日 2026-12-03） | SHA256 | 条件 |
| --- | --- | --- | --- |
| `svelte-logo.svg` | <https://raw.githubusercontent.com/sveltejs/branding/master/svelte-logo.svg> | `87df40b8fbb4afb4d720b517c369f7e5f23fb818efc62ad581cb734765c54e1a` | <https://github.com/sveltejs/branding> の Conditions of usage: Svelte が他の製品を後援・推奨していると思わせない。互換性・動作を示すときは正確に |
| `astro-logo-on-light.svg` | <https://astro.build/assets/press/astro-logo-dark.svg>（press ページの「Logo on light」。名前を使う背景に合わせて変えた） | `3715854e907bf8fa68a729f4b6637c7f745ec41d02174ad5006470e9d0ac51de` | <https://astro.build/press/> の Guidelines: 無改変・色を変えない・アプリのアイコンにしない・自分のロゴに含めない。高さ 24 px 以上。Astro のサイトへのリンクとして使う |
| `astro-logo-on-dark.svg` | <https://astro.build/assets/press/astro-logo-light-gradient.svg>（「Gradient logo on dark」） | `d457e09e03ff65594c9f58fae933238484d805a225a39822724a9eab80746dd4` | 同上 |
| `streamlit-mark-color.svg` | <https://streamlit.io/images/brand/streamlit-mark-color.svg> | `6470810ccb123fd5e4d22ec2a351de7ff79e831645be563fc4a3fb60f05a66b8` | <https://streamlit.io/brand>: 「You may use Streamlit logos in visuals to truthfully refer to and/or to link to the applicable programs, products, services provided by or made with Streamlit.」それ以外は書面の許諾 |
| `webassembly-icon.svg` | <https://raw.githubusercontent.com/carlosbaraza/web-assembly-logo/master/dist/icon/web-assembly-icon.svg>（ロゴの作者のリポジトリ。コミット 2017-02 の投票で採用） | `59adfc16172ad52c99436b44ef60e2aa3120a45cd82fbf57e4cc184f1f55511c` | 作者が CC0 1.0 で公開（同リポジトリの LICENSE）。WebAssembly の商標の方針は【未確認】 |

- Astro の画面は、明るい配色では `astro-logo-on-light.svg`、暗い配色では `astro-logo-on-dark.svg` を出す。ロゴマーク（`astro-icon-*`）は書面の許諾が要るので使わない。
- Tauri・Leptos・Dioxus・axum・actix-web・Rocket・Loco・FastAPI・Phoenix・Gleam・marimo は、使える条件が確かめられなかったので入れていない（自作のアイコンのまま）。
- `src/Svelte/tests/test_logos.py` がこの表の SHA256 と、明暗の背景に対するロゴの色のコントラストを確かめる。
