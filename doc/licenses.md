# ライセンス方針

- GlobeMode は **MIT OR Apache-2.0** のデュアルライセンスで公開する（[ADR-0001](adr/0001-license-policy.md)）。
- この文書は依存を足すときの判断基準と、現時点の判定の一覧。依存を足す手順は `.claude/skills/add-dependency/SKILL.md` にある。
- 法的助言ではない。判断に迷ったら、依存を足す前に作業記録に書いて相談する。

## 1. 区分

| 区分 | ライセンス | 扱い |
| --- | --- | --- |
| **許可** | MIT、Apache-2.0、Apache-2.0 WITH LLVM-exception、BSD-2-Clause、BSD-3-Clause、ISC、Zlib、Unicode-3.0、CC0-1.0、BSL-1.0、PSF-2.0（S053、Python の typing-extensions）、BlueOak-1.0.0（S053、npm の lru-cache など）、0BSD、CDLA-Permissive-2.0（S053、loco-rs 1.2 の lettre 経由の quoted_printable と webpki-roots。いずれも制約の無い寛容な許諾。loco-rs 1.3.1 で lettre ごと外れた） | そのまま依存してよい。配布物にライセンス文を同梱する |
| **条件付き** | MPL-2.0、EPL-2.0（別ライセンスとの OR を含む） | 改変しないで使う場合に限る。改変するなら、そのファイルを元のライセンスのまま公開する。cargo-deny では個別に例外として登録する |
| **任意の feature に限る** | LGPL-2.1-or-later（KLU など） | 既定の配布物には含めない。利用者が自分でビルドする任意の feature に限る |
| **禁止** | GPL-2.0 / 3.0、AGPL-3.0、OSMC-PL、SSPL、CC BY-NC、PolyForm（非商用）、独自の source-available | 依存しない。リンクもしない。コードを複製しない |

## 2. 主な依存の判定（2026-10-18 に作り、依存を足すたびに更新する）

| 対象 | ライセンス | 判定 | メモ |
| --- | --- | --- | --- |
| Rumoca（`rumoca-*`） | Apache-2.0（NOTICE は無い） | 許可 | git の `rev` で固定する。改変した場合は §4b に従って明記する。商標は許諾されないので、製品名に使わない。S012: `globe-mode-exec/src/rumoca/plugins/rk.rs` は Rumoca の `crates/rumoca-solver-diffsol/src/me_integrator.rs`（Apache-2.0）を写して改変したもので、ファイルの先頭に明記した。S094: `globe fmu export` が出す FMU の C と `modelDescription.xml` は Rumoca の組み込みターゲット `fmi2` のテンプレート（改変していない）の描画物で、テンプレートの文面を多く含む。S098: 描画物はテンプレートの文面を写した Rumoca の Work の派生物として扱い、Apache-2.0 §4(a)(c) に合わせて FMU の `documentation/licenses/Rumoca-LICENSE.txt` に Rumoca の著作権表示（`Copyright 2025-2026 CogniPilot Foundation`）と Apache-2.0 の全文を同梱する（下の「生成コード」） |
| zenoh | EPL-2.0 OR Apache-2.0 | **禁止（`bans`）** | IDE に要らない。Rumoca の umbrella crate を使わなければ入らない |
| diffsol | MIT | 許可 | 既定のソルバ。S011 から Rumoca が数値の修正を当てた 0.13.2（Rumoca の `vendor/diffsol`、修正の記録は `RUMOCA_PATCH.md`）を `[patch.crates-io]` で使う（[ADR-0013](adr/0013-exec-backend.md)）。S012 で `globe-mode-exec` の直接の依存にした（自前の積分器 esdirk34・trbdf2・tsit45。0.13 で、同じ patch 版。[ADR-0014](adr/0014-session-route-wasm.md)） |
| rumoca-sim、rumoca-solver、rumoca-solver-diffsol、rumoca-solver-rk45、rumoca-phase-solve、rumoca-exec-cranelift | Apache-2.0（Rumoca のワークスペース） | 許可 | S011 で導入（`globe-mode-exec` だけ。cargo-deny の `wrappers`）。feature は `solver-diffsol` と `solver-rk45` だけ（zenoh・UDP・gamepad は入らない）。S012 で `rumoca-phase-solve`・`rumoca-solver-diffsol`・`rumoca-solver-rk45` を exec の直接の依存にした（session の道。どれも Cargo.lock に既にあり、外部の package は増えていない） |
| Cranelift 0.125（cranelift-*、regalloc2、target-lexicon、wasmtime-internal-*） | Apache-2.0 WITH LLVM-exception | 許可 | S011 で `rumoca-exec-cranelift` 経由（wasm 以外で無条件）。region（MIT）、arbitrary（MIT OR Apache-2.0）も同じ経路 |
| nalgebra-sparse 0.11 | Apache-2.0 | 許可 | S011 で diffsol 経由 |
| nalgebra 0.34 | Apache-2.0 | 許可 | diffsol の推移的依存で Cargo.lock に既にある。S286 で `globe-mode`（facade）の直接の依存にした（線形化の A の固有値。`default-features = false, features = ["std"]`、wasm32 でもビルドできる） |
| self_cell 1.3 | Apache-2.0 OR GPL-2.0-only | 許可（Apache-2.0 を選ぶ） | S011 で rumoca-solver-diffsol 経由。S012 で `globe-mode-exec` の直接の依存にした（問題とソルバの自己参照。rumoca-solver-diffsol と同じ使い方） |
| atomic-wait 1.1 | BSD-2-Clause | 許可 | S011 で faer の rayon（spindle）経由 |
| instant 0.1 | BSD-3-Clause | 許可 | S011 で rumoca-solver が wasm32 のときだけ使う。保守終了の勧告 RUSTSEC-2024-0384 を deny.toml の `ignore` に理由付きで足した |
| MSL 4.1.0 の参照結果（MAP-LIB_ReferenceResults、ブランチ v4.1.0） | リポジトリに LICENSE が無い【未確認】 | 取得だけ（コミットしない） | S011。`cargo xtask fetch-msl-ref` が固定したコミットから `data/msl-ref/` に取り、試験の比較にだけ使う。配布物に入れない |
| wasm-bindgen 0.2.129 | MIT OR Apache-2.0 | 許可 | S012 で導入（`globe-mode-wasm` の JS の束ね）。CLI と版を合わせるため Cargo.toml で `=0.2.129` に固定する |
| wasm-bindgen-cli 0.2.129（`github:wasm-bindgen/wasm-bindgen`） | MIT OR Apache-2.0 | 許可（ツール） | S012。mise で取得するツールで、リンクしない（`wasm-bindgen --target nodejs` で糊を作るだけ） |
| Leptos 0.8.23（S153、`src/Rust/apps/experimental/leptos` の試験版 UI だけ。`csr` feature。推移的に `leptos_macro`・`leptos_dom`・`reactive_graph`・`tachys`・`server_fn`・`any_spawner`・`gloo-net` など。その workspace の `Cargo.lock` の 531 パッケージ。`web-sys`・`wasm-bindgen-futures` は MIT OR Apache-2.0） | MIT（leptos 系は MIT。`cargo deny list`＝2026-11-05 で GPL・LGPL が出るのは OR の片側（`self_cell` の Apache-2.0 OR GPL-2.0-only、`r-efi` の MIT OR Apache-2.0 OR LGPL-2.1-or-later）だけで、許可側を選ぶ） | 許可 | [ADR-0035](adr/0035-experimental-ui-leptos.md)。別の workspace（ルートの workspace・配布物には入らない）。cargo deny は desktop と同じ流儀の `leptos/deny.toml` で通した（advisories・bans・licenses・sources とも ok）。出典: https://crates.io/crates/leptos （確認 2026-11-05。0.9.0-rc1 は採らない） |
| Dioxus 0.7.10（S155、`src/Rust/apps/experimental/dioxus` の試験版 UI だけ。`default-features = false`、feature `minimal`・`web`。推移的に `dioxus-core`・`dioxus-web`・`dioxus-html`・`dioxus-signals`・`dioxus-hooks`・`dioxus-interpreter-js` など dioxus 系。その workspace の `Cargo.lock` の 624 パッケージ。`js-sys`・`web-sys`・`wasm-bindgen-futures` は MIT OR Apache-2.0） | MIT OR Apache-2.0（dioxus 系はすべて。`cargo deny list`＝2026-11-05 で GPL・LGPL が出るのは Leptos 版と同じ OR の片側（`self_cell`、`r-efi`）だけで、許可側を選ぶ） | 許可 | [ADR-0036](adr/0036-experimental-ui-dioxus.md)。別の workspace（ルートの workspace・配布物には入らない）。cargo deny は `dioxus/deny.toml` で通した（advisories・bans・licenses・sources とも ok）。出典: https://crates.io/crates/dioxus （確認 2026-11-05。最新は 0.8.0-alpha.3 で、安定版の 0.7.10 を採る） |
| getrandom 0.3 | MIT OR Apache-2.0 | 許可 | S012 で `globe-mode-exec` の wasm32 のときだけの直接の依存（feature `wasm_js`。diffsol → faer → rand の乱数の backend）。Cargo.lock に既にある |
| SUNDIALS（sundials-sys 0.6.2） | BSD-3-Clause（sundials-sys、同梱の SUNDIALS 7.1.1 とも。sundials-sys の `vendor/LICENSE` で確認、2026-10-30） | 許可 | S032 で導入（S034 で IDA を足した）。`globe-mode-exec` の optional な依存で、feature `sundials` を立てたときだけ入る（CLI は `--features sundials` で転送）。wasm では使えない。sundials-sys の feature は `cvode`・`ida`・`build_libraries`・`static_libraries` だけ（`default-features = false` で arkode・kinsol を切る）で、同梱のソースから cmake で CVODE・IDA と serial N_Vector・密な行列・密な線形ソルバ・Newton 法などを静的ライブラリにしてリンクする。`klu`（LGPL。suitesparse_sys が入る）・`nvecopenmp`・`nvecpthreads` は使わない。ビルド時の依存: bindgen 0.68.1（BSD-3-Clause）・cmake 0.1.58（MIT OR Apache-2.0）と、bindgen の推移的依存（clang-sys、cexpr、nom、which、peeking_take_while、lazycell、libloading、prettyplease など）。ビルドには cmake・C コンパイラ・libclang が要る。`cargo deny --all-features check` は ok（advisories・bans・licenses・sources。2026-10-30）。`deny.toml` は `all-features = false` のままで、既定の `cargo deny check` はこの依存を見ない（Cargo.lock には載る）。個々の推移的依存のライセンスの確認は cargo-deny の判定に任せた【crates.io での個別の確認は未確認、2026-10-30】 |
| faer、egg、petgraph | MIT / Apache-2.0 | 許可 | — |
| rowan 0.17.0（`globe-mode-syntax`、S268。推移的に countme 3.0.1・hashbrown 0.14.5・memoffset 0.9.1・text-size 1.1.1。rustc-hash 1.1.0 は既にあった） | MIT OR Apache-2.0（rowan・countme・hashbrown・text-size。memoffset は MIT。rustc-hash 1.1.0 は Apache-2.0/MIT。Cargo.toml の `license` で確認、2026-11-15） | 許可 | Track B の B1（[ADR-0039](adr/0039-native-cst-parser.md)）。`cargo deny check` は ok（advisories・bans・licenses・sources。2026-11-15）。出典: https://crates.io/crates/rowan |
| lsp-types 0.97.0（fluent-uri 0.1.4、serde_repr 0.1.21） | MIT OR Apache-2.0（fluent-uri は MIT。crates.io の metadata で確認、2026-10-30） | 許可 | S038 で導入（`globe-mode-lsp`。型だけ使い、JSON-RPC は自前）。推移的依存で新しく入るのは fluent-uri と serde_repr の 2 つ。`cargo deny check` は ok |
| serde、serde_json、clap | MIT OR Apache-2.0 | 許可 | S002 で導入 |
| ignore 0.4.34、globset 0.4.21（globe-mode-cli、S060） | MIT OR Unlicense | 許可（MIT を選ぶ） | `globe fmt` / `globe lint` のディレクトリの走査で `.gitignore` を守る。ruff と同じ crate。ほかの推移的依存（walkdir・bstr・regex-automata・crossbeam-deque など）は Cargo.lock に既にある。`cargo deny check licenses` 通過、2026-11-01 |
| toml 0.8.23（globe-mode-fmt の optional な feature `config`、S130） | MIT OR Apache-2.0 | 許可 | 設定ファイル `globe-mode.toml` を読む。CLI と LSP だけが feature を立て、既定と wasm は依存 0 のまま（[ADR-0024](adr/0024-own-formatter-and-lint.md)）。rumoca-core の依存として Cargo.lock に既にあり（serde_spanned・toml_datetime・toml_edit・toml_write・winnow も同じ）、新しい crate は入らない |
| sha2 | MIT OR Apache-2.0 | 許可 | S003 で導入（xtask の sha256）。S069 で desktop（別 workspace）も MSL の sha256 の照合に使う（`Cargo.lock` に既にあった） |
| salsa 0.28.5 | Apache-2.0 OR MIT | 許可 | S004 で導入（`globe-mode-db`）。推移的な依存も cargo deny で ok |
| rumoca-ir-dae、rumoca-eval-dae、rumoca-core | Apache-2.0（Rumoca のワークスペース） | 許可 | S005 で導入（`globe-mode-frontend` だけ）。DAE の incidence を自前で作るため。rumoca-compile の推移的依存なので、新しい外部依存は増えない |
| zip | MIT | 許可 | S003 で導入（xtask で MSL を展開）。**9 系を使う**: 2 系には展開時の脆弱性（RUSTSEC-2026-0367 / 0368 / 0369）がある。S069 で desktop（別 workspace、`default-features = false, features = ["deflate"]`）も MSL の展開に使う。`zip` 9.2.1 のほか `typed-path`・`zopfli`・`nix`・`cfg_aliases` が `Cargo.lock` に増えた（desktop の `cargo deny` は ok）。S094 で `globe-mode-fmi` の feature `export` も FMU（zip）を書くのに使う（同じ 9 系・同じ feature。Cargo.lock に増えたパッケージは 0） |
| MSL 4.1.0、Rumoca の CLI（照合用） | BSD-3-Clause / Apache-2.0 | 許可 | `cargo xtask fetch-*` で sha256 を固定して取得する。配布物には入れない（`data/` は git 管理外）。MSL を同梱するならライセンス文を付ける。P5b の FMU（`globe fmu export --runtime p5b`）は `-L` のルートの `LICENSE` を `resources/lib/LICENSE` に写す（S239） |
| cargo-deny | MIT OR Apache-2.0 | 許可（ツール） | mise で入れる。配布物には入らない |
| cargo-cyclonedx 0.5.9（CycloneDX/cyclonedx-rust-cargo） | Apache-2.0（`cargo info cargo-cyclonedx` と crates.io の API の license 欄、2026-11-16。0.5.9 は 2026-03-19 公開。0.5.10 は 2026-11-06 公開で、公開から 2 週間たっていないので使わない） | 許可（ツール） | S380 で導入。配布物ごとの CycloneDX の SBOM を作る（下の 4）。**mise.toml に `"github:CycloneDX/cyclonedx-rust-cargo" = "cargo-cyclonedx-0.5.9"` で固定**し、GitHub Release の実行ファイル（mise.lock に checksum と provenance）を使う。配布物には入らない |
| fmi、fmi-schema、fmi-sys、fmi-export | MIT OR Apache-2.0 | 許可（ライセンスは）。**入れない（自前で作る）**。S206（2026-11-07）にユーザーが「案 B は自前で作成」と決めた（[ADR-0026](adr/0026-fmi-import-placement.md) の (m)）。下の理由は S204 の時点の記録 | S204（2026-11-06）で `fmi` 0.8.0 を optional な依存として試した結果、推移的に **zip 8.6.0**（勧告 RUSTSEC-2026-0367・0368・0369・0429 の 4 件。FMU の展開に使われる）と **libbz2-rs-sys**（`bzip2-1.0.6`。deny.toml の許可に無い）が入り、Cargo.lock が 67 パッケージ増え、FMI 3.0 が Reference-FMUs で動かなかったので入れなかった（[ADR-0026](adr/0026-fmi-import-placement.md) の (g)）。S057 の調査（crates.io で確認、2026-11-01）: `fmi-sys` の build に bindgen（libclang）、`fmi-schema` は `hard-xml`（MIT）など。使うかは [ADR-0026](adr/0026-fmi-import-placement.md) の (b) |
| fmi-rs 0.3.4、fmusim | BSD-2-Clause | 許可（本体）。`fmi-rs` の依存 `colored`（MPL-2.0）は条件付き | 依存には足していない（S057。crates.io とリポジトリで確認、2026-11-01）。fmusim は検証の道具（別プロセスで呼ぶだけ）。`fmi-rs` の build.rs は C をコンパイルし wasm32 で落ちた |
| FMI ヘッダ（fmi2Functions.h など）と XSD、Reference-FMUs | BSD-2-Clause | 許可 | ヘッダの先頭と LICENSE.txt で確認（2026-11-01）。仕様書の文書は CC BY-SA 4.0 なので複製しない。Reference-FMUs は `cargo xtask fetch-reference-fmus` で sha256 を固定して取得（`data/`、コミットしない）。試験の fixture に `modelDescription.xml` 4 つをコミットし、`tests/data/LICENSE` に原文を置いた |
| libloading 0.9.0・zip 9.0.5・tempfile 3.27.0（新しい crate `globe-mode-fmi-import`） | ISC・MIT・MIT OR Apache-2.0 | 許可 | S204 で導入（FMU の共有ライブラリの読み込み・展開・一時ディレクトリ。[ADR-0026](adr/0026-fmi-import-placement.md)）。3 つとも Cargo.lock に既にあった（libloading 0.9.0 は rustler 経由、zip 9 は xtask と `globe-mode-fmi` の `export`、tempfile は推移的）。`cargo deny check` で確認、2026-11-06。**FMU は任意のネイティブコードを実行する**ので、読み込む前に利用者へ警告する（CLI は標準エラーに 1 行）。FMI のヘッダは複製せず、型を手で書いた（ヘッダは BSD-2-Clause、2026-11-06 に v2.0.5・v3.0.2 の先頭で再確認） |
| roxmltree 0.21.2（memchr 2.8、既に Cargo.lock にある） | MIT OR Apache-2.0 | 許可 | S057 で導入（`globe-mode-fmi`。`modelDescription.xml` の読み取り）。crates.io の license 欄と `cargo deny check` で確認、2026-11-01。Cargo.lock に増えたのは roxmltree だけ。wasm32 でも通る |
| FMPy | BSD-2-Clause | 許可（ツール） | 検証の道具。リポジトリの LICENSE.txt で確認、2026-11-01。Python の開発依存に足すかは P5 で決める |
| FMU Compliance Checker（fmuCheck） | BSD-3-Clause | 許可（ツール） | 開発終了、FMI 1/2 のみ。FMI 2 の Export の検査にだけ使う |
| rustler 0.39.0（rustler_codegen 0.39.0、inventory 0.3.25、libloading 0.9.0） | rustler・rustler_codegen は MIT/Apache-2.0、inventory は MIT OR Apache-2.0、libloading は ISC（cargo metadata の license 欄と `cargo deny check` で確認、2026-11-02） | 許可 | S082 で導入（`globe-mode-nif` の直接の依存）。Cargo.lock に新しく入るのはこの 4 つ（libloading は Windows で enif_* を引くときだけ使う）。BEAM の API を呼ぶだけで Erlang/OTP（Apache-2.0）はリンクしない。Elixir 側（`src/Elixir/globe_mode`）の Hex の依存は 0。`cargo deny check` は ok |
| pyo3 0.30.1（pyo3-ffi、pyo3-macros、pyo3-macros-backend、pyo3-build-config） | MIT OR Apache-2.0（cargo metadata の license 欄と `cargo deny check` で確認、2026-10-31） | 許可 | S039 で導入（`globe-mode-py` の直接の依存。feature `abi3-py312` は maturin が pyproject.toml の `[tool.maturin]` から立てる）。Cargo.lock に新しく入るのはこの 5 つだけ（heck・target-lexicon・libc・once_cell・portable-atomic・proc-macro2・quote・syn は既にある）。`cargo deny check` は ok |
| maturin 1.x（Python 側のビルド依存） | MIT OR Apache-2.0 | 許可（ツール） | S039 で pyproject.toml の `[build-system]` に入れた（uv_build から切り替え）。wheel のビルドにだけ使い、配布物には入らない。mise には入れない（`uv sync` が隔離環境で取る） |
| polars 2.0.0、plotly 7.1.0（Python。polars はルートの依存、plotly は dev グループ。`pyproject.toml`） | MIT（polars は `License :: OSI Approved :: MIT License` と LICENSE の原文、plotly は `License-Expression: MIT`。インストール済みの METADATA で確認、2026-11-05） | 許可 | polars は `[project] dependencies`（wheel の依存になる。結果の表 `table()` と列の道が使う）。plotly は dev グループ（#185。wheel の `src/Python/mod` は import せず、ノートブック `src/Python/marimo/analysis_app.py` だけが使う。`pip install globe-mode` では入らない） |
| pytest 9（Python、開発依存） | MIT | 許可 | S039。`uv run pytest`（`src/Python/tests`）。配布物には入らない。推移的依存は iniconfig・pluggy（どちらも MIT） |
| Svelte、CodeMirror 6、sigma.js、graphology、cosmos.gl、xyflow、maxGraph | MIT / Apache-2.0 | 許可 | npm 側は `pnpm licenses` で確かめる |
| Tauri 2.12（`tauri`、`tauri-build`、`tauri-runtime-wry`、`wry`、`tao`、`webkit2gtk`・`gtk`・`glib`（gtk-rs 0.18、Linux）、`webview2-com`（Windows）など。desktop の `Cargo.lock` の 406 パッケージ） | MIT OR Apache-2.0 が大半（`cargo metadata` の license 欄を集計、2026-10-31: MIT OR Apache-2.0 186、MIT 98、Apache-2.0 OR MIT 30、Unicode-3.0 18、MPL-2.0 5、ほかに Zlib・BSD-3-Clause・Unlicense など）。GPL・AGPL・NC は 0 | 許可（MPL-2.0 の 5 つだけ条件付き） | S049 で導入（`src/Rust/apps/desktop`。**別の Cargo workspace**）。MPL-2.0 は `cssparser`・`cssparser-macros`・`dtoa-short`・`selectors`（tauri-utils → dom_query 経由）と `option-ext`（dirs-sys 経由）。どれも改変せずに使い、`src/Rust/apps/desktop/deny.toml` の `exceptions` に crate ごとに足した。LGPL は `r-efi`（`MIT OR Apache-2.0 OR LGPL-2.1-or-later` の 2 つ。MIT を選ぶので LGPL は適用されない）だけ。保守終了の勧告 RUSTSEC-2024-0370（proc-macro-error。gtk-rs・dom_query の proc-macro でビルド時のみ）を同じ `deny.toml` の `ignore` に理由付きで足した。`cargo deny --manifest-path src/Rust/apps/desktop/Cargo.toml --config src/Rust/apps/desktop/deny.toml check` は ok（advisories・bans・licenses・sources）。ルートの `deny.toml` は desktop を見ない（別 workspace）ので、desktop.yml が同じ検査を回す。Linux の配布物は OS の WebKitGTK（`libwebkit2gtk-4.1`）を動的リンクで使い、同梱しない（WebKitGTK のライセンスは LGPL 系とされる【一次資料での確認は未了】）。Windows は WebView2 ランタイム（OS 側）。公式の `tauri-cli` は `cargo install`（ビルド用のツール。配布物に入らない） |
| tauri-plugin-updater 2.14.1（S135、Desktop の自動更新。推移的に `minisign-verify` 0.3.0（MIT）、`reqwest` の rustls 系（`rustls`・`ring` 0.17・`rustls-platform-verifier`・`webpki-root-certs` 1.0）、`tar`・`tempfile` など。desktop の `Cargo.lock` に 48 パッケージ（新しい版を含む）が増えた） | Apache-2.0 OR MIT。増えた 48 は MIT OR Apache-2.0 系 40、MIT 2、ISC 2、BSD-3-Clause 1、Zlib OR Apache-2.0 OR MIT 1、`ring` の Apache-2.0 AND ISC 1、`webpki-root-certs` の CDLA-Permissive-2.0 1（`cargo metadata` の license 欄、2026-11-03）。GPL・AGPL・NC は 0 | 許可 | `src/Rust/apps/desktop` の Desktop だけ（`cfg(not(any(target_os = "android", target_os = "ios")))`。Android の lib には入らない）。CDLA-Permissive-2.0 は許可の一覧にあり（S053）、desktop の `deny.toml` の `allow` にも足した。`cargo deny … --config src/Rust/apps/desktop/deny.toml check` は advisories・bans・licenses・sources とも ok（2026-11-03）。JS は npm の `@tauri-apps/plugin-updater` を入れず、`withGlobalTauri` が注入する `window.__TAURI__.updater` を使う（既存の `tauri-backend.ts` と同じ方針）。出典: [crates.io: tauri-plugin-updater](https://crates.io/crates/tauri-plugin-updater)（確認日 2026-11-03） |
| tauri-plugin-dialog 2.8.4・tauri-plugin-fs 2.7.1（S141、Desktop の「開く」「保存」。推移的に `rfd` 0.17.2。desktop の `Cargo.lock` に 3 パッケージが増えた） | `tauri-plugin-dialog`・`tauri-plugin-fs` は Apache-2.0 OR MIT、`rfd` は MIT（`cargo metadata` の license 欄、2026-11-04）。GPL・AGPL・NC は 0 | 許可 | `src/Rust/apps/desktop` の Desktop だけ（updater と同じ `cfg(not(any(target_os = "android", target_os = "ios")))`）。`rfd` の Linux の GTK3 は webkit2gtk が既に引く `gtk` と同じ。権限は `capabilities/desktop.json` の 4 つだけ（fs は dialog で選んだパスのみ）。`cargo deny … --config src/Rust/apps/desktop/deny.toml check` は advisories・bans・licenses・sources とも ok（2026-11-04、`deny.toml` の変更なし）。JS は npm の `@tauri-apps/plugin-*` を入れず `window.__TAURI__.dialog` / `fs` を使う。出典: [crates.io: tauri-plugin-dialog](https://crates.io/crates/tauri-plugin-dialog)・[tauri-plugin-fs](https://crates.io/crates/tauri-plugin-fs)（確認日 2026-11-04） |
| Android の Gradle の枠（`src/Rust/apps/desktop/gen/android`。`cargo tauri android init` の生成物）: Gradle Wrapper（`gradle-wrapper.jar`）、Android Gradle Plugin 9.3.1、Kotlin Gradle Plugin 2.2.10、`androidx.webkit` 1.14.0・`androidx.appcompat` 1.7.1・`androidx.activity` 1.10.1 | Apache-2.0【版ごとの一次資料での確認は未了】 | 許可 | S092 で導入。Gradle のプラグインはビルド用で APK に入らない。androidx の 3 つは APK に入る。Rust 側は desktop の `Cargo.lock` から変わっていない（Android 向けの crate も lock に元からある）。APK は署名なしの debug（`android.yml`）で、配布はしていない |
| npm（src/Svelte、S041・S042）: Svelte 5.57、Vite 8.3、@sveltejs/vite-plugin-svelte、CodeMirror 6（state・view・commands・language）、uPlot 1.6（S042、プロット）、svelte-check、typescript 6 | MIT（50）/ Apache-2.0（4）/ ISC（1）/ BSD-3-Clause（1）/ MPL-2.0（2、下記）（`pnpm licenses list`、2026-10-31 確認。推移的依存を含め計 58 パッケージ。配布物に入る prod は CodeMirror の 12 個と uPlot（依存なし）で全部 MIT） | 許可 | MPL-2.0 は Vite 8 が引く `lightningcss`（とその linux-x64 のバイナリ）だけ。ビルド時の CSS 変換にだけ使い、`dist/` にも配布物にも入らず、改変もしないので、cbindgen と同じく許可（ツールとして）。TypeScript は 7 でなく 6 に固定（svelte-check 4.7 が 7 を単独では受けない）。GPL・LGPL・NC は 0 |
| npm（src/Svelte、S046）: sigma 4.0.4、graphology 0.26.0、graphology-layout-forceatlas2 0.10.1（推移的に graphology-utils 2.5.2、graphology-types 0.24.8、events 3.3.0） | 6 パッケージとも MIT（`pnpm licenses list`、registry.npmjs.org の package.json、2026-10-31 確認。S041・S042 の 58 と合わせて計 64 パッケージ） | 許可 | connect グラフの表示（`src/Svelte/src/lib/graph/`）で配布物に入る（prod）。GPL・LGPL・AGPL・NC は 0 |
| Playwright（Python、開発依存） | Apache-2.0 | 許可 | スライドのブラウザ検査（`render_slides.py`）。配布物には入らない |
| mise | MIT | 許可（ツール） | ツールの版の管理。配布物には入らない |
| cbindgen | MPL-2.0（ツール） | 許可（ツールとして） | 生成するヘッダには `header=` で GlobeMode のライセンス表示を入れる |
| uniffi | MPL-2.0 | 条件付き | 今は使わない |
| JointJS core | MPL-2.0 | 条件付き | 回路図ライブラリの第二候補 |
| ELK.js | EPL-2.0 | 条件付き | 改変しないで使う場合に限る |
| KLU、BTF、LDL、CSparse | LGPL-2.1-or-later | 任意の feature に限る | 既定の配布物には入れない |
| npm（src/Svelte、S395）: three 0.187.0 | MIT（`npm view three license`、`pnpm licenses list`、2026-12-03。推移的依存は 0。LICENSE の著作権表示は `Copyright © 2010-2026 three.js authors`。GPL・LGPL・AGPL・NC は 0） | 許可 | MultiBody の 3D のアニメーション（`lib/MultiBody3d.svelte`）。**ユーザーが 2026-12-03 に UI の依存へ足すことを承認した**（[ADR-0043](adr/0043-sim-animation.md) の決定 3）。版は 0.187.0 に固定（公開 2026-10-30、2 週間以上前）。3D のタブを開いたときだけ動的 import する（初回の束は +1 kB 弱）。型の `@types/three` は入れない（推移的に fflate・meshoptimizer・@dimforge/rapier3d-compat など 6 個を引くため。`src/three.d.ts` で any）。`THIRD-PARTY-npm.md` の生成（`npm_licenses.py`）は通り、three の LICENSE の写しが載る。出典: [npm: three](https://www.npmjs.com/package/three)（確認日 2026-12-03） |
| npm（src/Svelte、S163）: @lezer/highlight 1.2.5 | MIT | 許可 | 構文の色付けのタグ。`@codemirror/language` の依存として既に入っていたものを、直接 import するために `package.json` へ足した（`pnpm licenses list`、2026-11-05） |
| npm（src/Svelte、S053）: @codemirror/autocomplete 6.20、@codemirror/lint 6.9 | MIT | 許可 | 補完と波線。CodeMirror の他のパッケージと同じ作者・同じライセンス（`pnpm licenses list`、2026-10-31） |
| npm（src/VSCode/globe-mode、S059）: vscode-languageclient 9.0.1 と推移的に vscode-jsonrpc・vscode-languageserver-protocol・vscode-languageserver-types・minimatch・semver・brace-expansion・balanced-match | MIT（minimatch・semver は ISC） | 許可 | VS Code 拡張の LSP クライアント。`dist/extension.js` に束ねて VSIX に同梱する（`pnpm licenses list`、2026-11-01） |
| npm（src/VSCode/globe-mode、S059、開発依存）: esbuild 0.25.12 | MIT | 許可 | 束ねるだけ。配布物には入らない |
| npm（src/VSCode/globe-mode、S165、開発依存）: @vscode/test-electron 3.1.0（と推移的に jszip・pako・ora・http-proxy-agent・https-proxy-agent・semver ほか）、vscode-textmate 9.3.2、vscode-oniguruma 2.0.1 | MIT（jszip は MIT OR GPL-3.0-or-later で MIT を選ぶ。pako は MIT AND Zlib。semver・inherits・signal-exit は ISC） | 許可 | 本物の VS Code を起動して拡張を試す（`vscode.yml`）と、TextMate 文法を VS Code と同じ Oniguruma で当てる試験だけ。VSIX には入らない（`pnpm licenses list`、2026-11-05） |
| npm: @vscode/vsce（VSIX を作る公式の CLI） | MIT（本体） | **使わない**（S059） | 推移的に `@vscode/vsce-sign`（ライセンス欄が無い署名用のバイナリ）と WTFPL・Artistic-2.0 などを引き込む。VSIX は `pack_vsix.py`（Python の標準ライブラリだけ）で作る |
| Python（extra `widget`、S078・S097）: anywidget 0.11.0 と推移的に ipywidgets 8.1・ipython 9.18・traitlets 5.16・psygnal 0.16・comm 0.2・jupyterlab-widgets・widgetsnbextension・matplotlib-inline・ipython-pygments-lexers・prompt-toolkit・pexpect・ptyprocess・wcwidth・executing・pure-eval・stack-data・asttokens | MIT（anywidget・wcwidth・executing・pure-eval・stack-data）、BSD-3-Clause（ipywidgets ほか）、ISC（pexpect・ptyprocess）、Apache-2.0（asttokens） | 許可 | `globe_mode.widget.SimulationPlot`（marimo・Jupyter の折れ線）。S097 から extra `widget`（`pip install "globe-mode[widget]"`）で、extra なしの wheel には付かない（wheel に同梱はしない）。インストール済みの METADATA で確認（2026-11-02） |
| ウェブアプリ群（S053、[web-apps.md](web-apps.md)。各アプリは独立したプロジェクトで、ルートの workspace・`pyproject.toml`・配布物には入らない。詳しい表は各アプリの README） | 下記 | 許可 | ライセンスは各アプリの README の表のとおり。確認日 2026-10-31 |
| ├ Rust: axum 0.8（MIT）、tokio（MIT）、actix-web 4.18（MIT OR Apache-2.0）、rocket 0.5.2（MIT OR Apache-2.0）、loco-rs 1.3（Apache-2.0） | MIT / Apache-2.0 | 許可 | `src/Rust/apps/web-*`。独立した workspace で、`cargo deny --config deny.toml check licenses` は axum・actix・rocket で ok。rocket の r-efi（MIT OR Apache-2.0 OR LGPL-2.1-or-later）は MIT を選び、Linux のビルドには入らない。**loco は通らない**: 推移的依存に colored 2.2 / 3.1（MPL-2.0。改変しないので条件付きで許可）があり（loco-rs 1.2 では webpki-roots〔CDLA-Permissive-2.0〕と quoted_printable〔0BSD〕も lettre 経由で入っていたが、S397 の 1.3.1 で外れた）。開発時だけ scraper 経由の cssparser・selectors・dtoa-short（MPL-2.0）。どれも改変せず、配布物にも入らないので §1 に足して許可した。ルートの `deny.toml` は変えていない |
| ├ Elixir: phoenix 1.8、bandit、jason、plug、telemetry ほか 16 本 | MIT / Apache-2.0 | 許可 | `src/Elixir/phoenix_fmt`。Hex のメタデータで確認 |
| ├ Gleam: wisp 2.2、mist 6.0、gleam_json、gleam_stdlib ほか 22 本 | Apache-2.0（hpack_erl だけ MIT） | 許可 | `src/Gleam/wisp_fmt`。hex.pm の `meta.licenses` で確認 |
| ├ Gleam: gleam_stdlib 1.0.5、gleeunit 1.11.0（dev） | Apache-2.0 | 許可 | `src/Gleam/globe_mode`（S087）。`wisp_fmt` と同じ版で、上の行に含まれる |
| ├ Python: streamlit 1.66（Apache-2.0）、marimo 0.25（Apache-2.0、ルートの dev グループ。#185）、fastapi 0.162（MIT）、uvicorn（BSD-3）、httpx（BSD-3、fastapi_fmt の dev グループ。試験の ASGITransport だけ。#185）、starlette（BSD-3）、pydantic（MIT） | （対象の欄のとおり） | 許可 | `src/Python/{streamlit,marimo,fastapi_fmt}`。推移的依存のうち certifi は MPL-2.0（改変しないので条件付きで許可）、typing-extensions は PSF-2.0（§1 に足した）。配布物には入らない |
| ├ TypeScript: astro 7.4（MIT）、@astrojs/node（MIT）、推移的依存 197 本（MIT 166、ISC 11、BSD 11、Apache-2.0 3、CC0 1、BlueOak-1.0.0 3、MPL-2.0 2） | （対象の欄のとおり） | 許可 | `src/Astro/fmt`。MPL-2.0 は Vite の `lightningcss`（ビルド時だけ、上と同じ扱い）。astro の optional な `sharp`（LGPL-3.0-or-later）は `pnpm-workspace.yaml` の `ignoredOptionalDependencies` で除外した（画像機能は使わない） |
| ├ TypeScript: astro 7.4（MIT）、@astrojs/svelte 9.1（MIT）、svelte 5.57（MIT）、typescript 6.0（Apache-2.0。dev）、推移的依存 197 本（MIT 169、ISC 7、BSD 11、Apache-2.0 4、BlueOak-1.0.0 3、MPL-2.0 2、CC0 1） | （対象の欄のとおり） | 許可 | `src/Astro/review`（S389。UI の見た目のレビュー画面。静的サイトで、島だけ Svelte）。MPL-2.0 は Vite の `lightningcss`（ビルド時だけ、上と同じ扱い）。astro の optional な `sharp`（LGPL）は `pnpm-workspace.yaml` で除外。GPL・LGPL・NC は 0（`pnpm licenses list`、2026-12-03。S399 で astro 7.4.4 → 7.4.13） |
| UMFPACK、SPQR（russell_sparse 経由を含む） | GPL-2.0-or-later | **禁止** | russell_ode は使わない |
| OpenModelica（omc、OMSimulator、tree-sitter-modelica、modelica-language-server） | OSMC-PL 1.8 / AGPL-3.0 | **禁止（リンク・複製）** | `omc` を別プロセスで呼ぶ照合用途だけはよい |
| Slint | GPL-3.0 / 独自 | 禁止 | — |
| Cosmograph | CC BY-NC 4.0 / 商用 | 禁止 | cosmos.gl（MIT）とは別物 |
| symbolica | source-available | 禁止 | — |
| fdg-sim 0.4 系、fdg-img、fdg-macroquad | GPL-3.0 | 禁止 | 0.6 / 0.9 以降の fdg-sim は MIT |
| Dyad | PolyForm Strict を改変したもの | 禁止 | — |

## 3. 監査の仕組み

- **cargo-deny**（S002 で導入。設定は [deny.toml](../deny.toml)）: `licenses.allow` に §1 の許可リストを入れ、条件付きのものは `exceptions` で個別に許す。
  - 保守終了の勧告（unmaintained）は、Rumoca 経由のものに限って理由を書いて例外にする（bincode、paste）。
  - `bans` に `zenoh*`、`russell_sparse` と、umbrella crate の `rumoca` を入れる。
  - `wrappers = ["globe-mode-frontend", "globe-mode-exec"]` で、Rumoca を使える crate を制限する。
- **cargo-about**（S052 で導入。設定は [about.toml](../about.toml)、テンプレートは [about.hbs](../about.hbs)）: 配布物に入れる `THIRD-PARTY.md` を生成する（4 を参照）。`accepted` は deny.toml の `licenses.allow` と同じ集合で、許可外のライセンスが 1 つでもあれば `--fail` で失敗する。
- **npm 側**: `pnpm licenses list` を CI で検査する（ci.yml のジョブ `ui`）。配布物に付ける表は [`.github/scripts/npm_licenses.py`](../.github/scripts/npm_licenses.py) が `pnpm licenses list --long --json` から作り、許可外のライセンス（GPL・LGPL・AGPL・NC など。allow は deny.toml と同じ集合に、ビルド時だけの `lightningcss` 用の MPL-2.0 を足したもの）が 1 つでもあれば失敗する（S380）。
- **SBOM**（S380）: リリースごとに CycloneDX 1.5 の JSON を [`.github/scripts/make_sbom.sh`](../.github/scripts/make_sbom.sh) で作る。Rust は cargo-cyclonedx、npm は `pnpm sbom`、Python は `uv export --format cyclonedx1.5`（4 を参照）。
- **生成コード**（S098）: `globe fmu export`（FMI 2.0 / 3.0）が出す `sources/*.c|h`・`modelDescription.xml`・`buildDescription.xml` は Rumoca の組み込みターゲット `fmi2` / `fmi3` のテンプレート（Apache-2.0、改変していない）を描いたもので、テンプレートの C の文面をそのまま多く含む。生成物の扱いを Apache-2.0 は特に定めないので、安全側に判断して Rumoca の Work の派生物として扱い、§4(a)（ライセンスの写しを渡す）と §4(c)（著作権表示を残す）に合わせて、FMU の `documentation/licenses/Rumoca-LICENSE.txt`（FMI 3.0 の規格が使用許諾を置く場所。2.0 でも `documentation/` は自由に置ける）に、出典（リポジトリと rev）・著作権表示・Apache-2.0 の全文を入れる。Rumoca の rev `276e82bd` の LICENSE は Apache-2.0 の全文に `Copyright 2025-2026 CogniPilot Foundation` を書き足したもので、NOTICE は無い（<https://github.com/CogniPilot/rumoca/blob/276e82bd0fd48960ac201e782918d28bf19cf7ce/LICENSE>、cargo の git checkout で確認、2026-11-02）。モデルの式（利用者の Modelica から来た部分）の権利は利用者のもので、GlobeMode は主張しない。

## 4. GlobeMode の配布物に入れるもの

- `LICENSE-MIT`、`LICENSE-APACHE`
- `THIRD-PARTY.md`（cargo-about。`globe` のバイナリに入る Rust の依存の一覧とライセンス文。S052）
- Release の資産と artifact `third-party`・`sbom`: `THIRD-PARTY-wheel.md`・`THIRD-PARTY-desktop.md`・`THIRD-PARTY-wasm.md`・`THIRD-PARTY-npm.md` と `sbom-*.cdx.json`（S380。下の節）
- 寄稿の扱い: Apache-2.0 §5 に従い、寄稿は MIT OR Apache-2.0 で受け入れる。README に明記する。

### 配布物のサードパーティのライセンス表（S052、2026-10-31）

- **何を同梱するか**: `release.yml` が作る 3 つのアーカイブ（linux x86_64 / linux aarch64 / windows x86_64）それぞれに、`globe`・`LICENSE-MIT`・`LICENSE-APACHE`・`README.md` と並べて `THIRD-PARTY.md` を入れる。中身は `globe`（globe-mode-cli。feature `sundials` なし）の依存の crate 名・版・リポジトリと、ライセンスごとの全文。
- **作り方**: release.yml のジョブ `third-party` が `cargo install --locked --features cli --version 0.9.2 cargo-about`（EmbarkStudios、MIT OR Apache-2.0）を入れ、次を 1 回だけ回す。3 つのビルドはその artifact を取り込む。

  ```bash
  cargo about generate --locked --fail --manifest-path src/Rust/mod/globe-mode-cli/Cargo.toml about.hbs -o THIRD-PARTY.md
  ```

- **範囲**: `about.toml` の `targets` は 3 つの配布ターゲットの和集合。他のターゲットにしか入らない crate は除く。dev 依存と GlobeMode 自身の crate（`publish = false`）は入れない。build 依存は入れる。
- **許可外のライセンス**: `accepted` が allow の一覧だけなので、満たせない crate があれば cargo-about が失敗し、成果物は出ない（確認の結果は作業記録の `log/work/2026-10-31-s052-release-rc1-about.md`）。
- **含めていないもの**（S052 の時点）: npm の分、wasm・Desktop・Python の wheel、`sundials` ビルド、CycloneDX の SBOM。wheel は S074、残りのうち `sundials` を除くものは S380 で足した（下の節）。
- 出典: https://github.com/EmbarkStudios/cargo-about 、https://embarkstudios.github.io/cargo-about/ （0.9.2 の docs/src、2026-10-31 確認）。

### 配布物のライセンス表の続きと SBOM（S380、2026-11-16）

- **ライセンス表**（release.yml のジョブ `third-party` が、`globe` と wheel の表と一緒に作る。どれも許可外のライセンスがあれば失敗する）:

  | ファイル | 範囲 | 作り方 |
  | --- | --- | --- |
  | `THIRD-PARTY-desktop.md` | Desktop（Tauri。別の workspace）の Rust の依存。sidecar の `globe` は `THIRD-PARTY.md`。targets は linux x86_64・windows x86_64・macOS arm64 | cargo-about。設定は [src/Rust/apps/desktop/about.toml](../src/Rust/apps/desktop/about.toml)（deny.toml の allow と同じ集合で、`CDLA-Permissive-2.0` と、改変せずに使う `MPL-2.0` の 5 crate を足した） |
  | `THIRD-PARTY-wasm.md` | ブラウザ版の wasm（`globe-mode-wasm`、target `wasm32-unknown-unknown`） | cargo-about。`--target` で targets を上書き。設定はルートの `about.toml` |
  | `THIRD-PARTY-npm.md` | `src/Svelte` の npm パッケージ（UI。Desktop とブラウザ版に入る）。dev 依存も含める（Svelte の実行時などが dist に入るため。dist に入らないビルド用の分も載る） | `npm_licenses.py`。各パッケージの LICENSE の写しを載せる |

  `about.hbs` の前書きは、`globe` のバイナリに限らない書き方にした。
- **SBOM**（CycloneDX 1.5、JSON。release.yml のジョブ `sbom`）: `sbom-globe-<target>`（4 つ）、`sbom-wheel-<target>`（4 つ。wheel の `_native`）、`sbom-desktop-<target>`（3 つ）、`sbom-wasm-wasm32-unknown-unknown`、`sbom-npm`（`pnpm sbom`。dev 依存も含む）、`sbom-python`（`uv export --format cyclonedx1.5`。wheel が宣言する依存と extra `widget`。wheel には入らず、`uv.lock` の版）。Rust の分は dev 依存を `scope: excluded` として含む。
- **置き場所**: artifact `third-party`（`THIRD-PARTY*.md`）と `sbom`（`sbom-*.cdx.json`）。タグの push では Release の資産にもして、SHA256SUMS の対象に入れる。アーカイブ・wheel・bundle の中身は変えない（Desktop の bundle にライセンス表を同梱するのは未）。ブラウザ版は web.yml が `globe-web/` に `THIRD-PARTY-wasm.md`・`THIRD-PARTY-npm.md`・`sbom-wasm-…`・`sbom-npm` を入れる。
- **確認**（2026-11-16、dry run の artifact）: どの表も許可外のライセンスは 0 件（cargo-about は `--fail` つきで成功。npm は 66 パッケージが MIT 58・Apache-2.0 4・MPL-2.0 2〔`lightningcss`、ビルド時だけ〕・ISC 1・BSD-3-Clause 1）。SBOM（14 個）の license 欄に GPL 系は `self_cell` の `Apache-2.0 OR GPL-2.0-only` だけで、Apache-2.0 を選ぶ。Python の SBOM（`sbom-python`）には uv の出力に license 欄が無く、手元で入れて調べた 46 配布物に GPL 系は無い（docutils は分類子に GPL・BSD・Public Domain が並ぶ。wheel に入らず marimo 経由で pip が入れる。一次資料の確認は未）。
- 出典: https://cyclonedx.org/ 、https://github.com/CycloneDX/cyclonedx-rust-cargo （0.5.9 のヘルプと `cargo info`、2026-11-16 確認）、`pnpm sbom --help`（pnpm 12.14.0）、`uv export --help`（uv 0.13.1）。

## 5. ロゴ・商標（S398、2026-12-03）

各 UI の右下の「Built with <フレームワーク>」に、利用条件が確かめられたものだけ公式のロゴを使う。ロゴは npm・Cargo の依存ではないので、cargo-about・`npm_licenses.py` の表（`THIRD-PARTY*.md`）には出ない。**この節と `src/Svelte/src/assets/logos/README.md` が台帳**。判断の根拠（15 件の判定と出典）は [research/framework-logos-2026-12-03.md](research/framework-logos-2026-12-03.md)。

| ロゴ | 入る配布物 | 取得元・取得日 | SHA256（先頭 12 桁。全文は logos/README.md） | 条件 |
| --- | --- | --- | --- | --- |
| `svelte-logo.svg` | Desktop・Android・ブラウザ版の dist（`src/Svelte`） | <https://raw.githubusercontent.com/sveltejs/branding/master/svelte-logo.svg>、2026-12-03 | `87df40b8fbb4…` | 推奨・後援と思わせない。互換性・動作を示すときは正確に（<https://github.com/sveltejs/branding>） |
| `webassembly-icon.svg` | 同上（wasm で動く版だけ） | <https://raw.githubusercontent.com/carlosbaraza/web-assembly-logo/master/dist/icon/web-assembly-icon.svg>、2026-12-03 | `59adfc16172a…` | 作者が CC0 1.0。商標の方針は【未確認】 |
| `astro-logo-on-light.svg`・`astro-logo-on-dark.svg` | Astro の整形・lint のウェブアプリ（`src/Astro/fmt`。配布物には入らず、画面だけ） | <https://astro.build/press/>、2026-12-03 | `3715854e907b…`、`d457e09e03ff…` | 無改変・色を変えない・アプリのアイコンにしない・高さ 24 px 以上・astro.build へのリンクとして使う。ロゴマークは書面の同意が要るので使わない |
| `streamlit-mark-color.svg` | Streamlit の画面（`src/Python/streamlit`。wheel には入らない） | <https://streamlit.io/images/brand/streamlit-mark-color.svg>、2026-12-03 | `6470810ccb12…` | 「made with Streamlit」を正しく示す用途（<https://streamlit.io/brand>） |

- **ロゴは各プロジェクトの商標**で、GlobeMode は各プロジェクトと提携・後援の関係にない。README（英語・日本語）に 1 文ずつ書いた。表示は小さな右下の「Built with …」だけにし、「Powered by」「公式」とは書かない。
- **改変しない**: 大きさの指定と、Streamlit の写しの改行・字下げの除去だけ。単色化・色替えはしない。明暗は、公式が背景別に出している版（Astro）か、どちらの背景でも 3:1 以上で見える色のロゴ（Svelte・Streamlit・WebAssembly。`test_logos.py` で確認）で扱う。
- **Tauri**: ロゴは CC-BY-NC-ND（NC は許可外）で、商標の方針も「ロゴは問い合わせ」。文字の「Tauri」は条件の範囲（TAURI は The Tauri Programme within the Commons Conservancy の商標。<https://tauri.app/>）。
- **台帳に載せないもの**（利用条件が確かめられない）: Tauri・Leptos・Dioxus・axum・actix-web・Rocket・Loco・FastAPI・Phoenix・Gleam・marimo。リポジトリにも配布物にも入らない。自作の頭文字・四角のアイコンのまま。ただし **S400（2026-12-03、ユーザーが「問合せせず使う。ローカルのみで実行する」と決めた）から、手元の表示だけ** `mise run logos:fetch` で取得したロゴを使える（次の 5.1）。
### 5.1 手元だけのロゴ（S400）

上の「台帳に載せないもの」のうち 8 件（Tauri・Leptos・Rocket・Loco・FastAPI・Phoenix・Gleam・marimo）は、`mise run logos:fetch`（`src/Python/tools/fetch_logos.py`）が公式の配布元から `data/logos/<名前>.svg` に取得し、**手元で動かすときの各 UI の右下の表示だけ**に使う。Dioxus・axum・actix-web は使える SVG が見つからず取得しない（[research](research/framework-logos-2026-12-03.md) の「ローカルだけで使う」）。

- **コミットしない**: `data/logos/` は `.gitignore` 済み（`fetch_logos.py --test` が `mise run check` で、置き場が ignore され `git ls-files data/logos` が空であることを確かめる）。
- **配布物に入れない**: Svelte の UI は `tauri dev` の dev サーバだけが `/__local-logos/tauri.svg` で配り、`dist/` に入れない（`src/Svelte/tests/test_logos.py` が dist の全ファイルに 8 件の SHA256・名前が無いことを確かめる）。ウェブアプリは起動した手元のサーバが `/gm-logo.svg` で返し、`data/logos` が無ければ 404（画面は自作のアイコンのまま）。Leptos は `mise run leptos:build` が、`data/logos/leptos.svg` があるときだけ gitignore 済みの `dist/` にコピーする。marimo は起動時に data URI にして `<img>` に入れる（その場の画面だけ）。release.yml・web.yml・desktop.yml・android.yml・ui-bench.yml は `data/logos` を取得しない。
- **公開しない**: スクリーンショット・文書・スライドの図に載せない。README に同じ注意を書いた。
- 取得は SHA256 の照合と、SVG の検査（50 KB 以下、script・外部参照・イベント属性・DOCTYPE を拒否）を通ったものだけ。改変しない。ここは台帳ではなく、許諾が得られたことにもならない（判定は 5 の表のとおり変えない）。

- Desktop・ブラウザ版の配布物のロゴの一覧は、このファイルで足りる（`release.yml` の生成物は変えていない）。ロゴを足す・替えるときは、README の表と `test_logos.py` の `MAIN` も直す。
