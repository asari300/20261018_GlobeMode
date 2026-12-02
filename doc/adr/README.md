# ADR（設計判断の記録）

| 番号 | 題名 | 状態 |
| --- | --- | --- |
| [0001](0001-license-policy.md) | ライセンス方針 | Accepted |
| [0002](0002-rumoca-adapter.md) | Rumoca をアダプタ経由の git 依存で使う | Accepted |
| [0003](0003-toolchain.md) | ツールチェーン（mise・uv・cargo） | Accepted |
| [0004](0004-ui-tauri-svelte.md) | UI は Tauri 2 + Svelte 5 | Accepted |
| [0005](0005-lazy-query-db.md) | salsa による遅延評価とシミュレーション前のアサーション | Accepted |
| [0006](0006-incremental-ci.md) | CI は差分だけを検査し、大きな変更のときだけ全体を検査する | Accepted |
| [0007](0007-unsupported-classification.md) | 「コンパイラが未対応」（GM-U）を、コードの規則と既知の制約の一覧で振り分ける | Accepted |
| [0008](0008-local-llm-reviewer.md) | ローカル LLM は副レビュアーとし、スキルから OpenAI 互換 API で呼ぶ | Accepted |
| [0009](0009-structural-index-and-init.md) | S7 は Pantelides 法で構造インデックスを見積もり、S8 は初期条件の数と属性で判定する | Accepted |
| [0010](0010-omc-comparison.md) | omc との照合は別プロセスで行い、checkModel の数と translateModel の文言で突き合わせる | Accepted |
| [0011](0011-init-system-matching.md) | S8 は初期化系（DAE とその微分 + 初期条件）をマッチングして、冗長な初期条件と初期条件の無い未知数を名指しする | Accepted |
| [0012](0012-loops-and-preflight.md) | S9 は BLT と貪欲な tearing で非線形の代数ループの反復変数を見る。S10 は静的な部分（パラメータと start 値の評価、experiment annotation）から始める | Accepted |
| [0013](0013-exec-backend.md) | P3 の実行系は、Rumoca の実行系（rumoca-sim）を globe-mode-exec に閉じ込めて使う。結果は中立の型で返し、MAP-LIB の参照結果と矩形の管で比べる | Accepted |
| [0014](0014-session-route-wasm.md) | wasm32 と自前の積分器は、Rumoca の FMI ME 風の host に数値積分のプラグインを差す session の道で回す。ネイティブの bdf・dopri45・auto は型付きの道のまま（wasm-bindgen、auto の切り替え、パラメータの上書き、MAT v4） | Accepted |
| [0015](0015-auto-and-reference-tolerance.md) | `auto` は方向微分が作れないときに切り替えない。MSL の突き合わせは参照結果と同じ許容誤差（注釈の 0.1 倍、`--tolerance-scale`）で回す（ADR-0014 (d) の一部を覆す） | Accepted |
| [0016](0016-preflight-on-build-lowering.md) | プリフライトは組み立ての lowering の結果で行い（lowering は 1 回）、実行系の中の段（プリフライト・lowering・組み立て・初期化・積分）を `run_with_progress` で知らせる | Accepted |
| [0017](0017-lowering-limit-and-hard-timeout-retry.md) | MSL の実行（`msl-sim`）では lowering の段に別の上限（150 s）を掛け、外から止めたもの（その上限で止めたものを除く）も時間切れと同じく回し直す。親は段ごとの秒を記録する | Accepted |
| [0018](0018-no-preflight-limit.md) | プリフライトに上限を掛けない。DrumBoiler で詰まるのはプリフライトの評価ではなく、組み立ての段も通る Rumoca の実行時オブジェクトの組み立て（根の条件の構造解析）なので、上流に回す（ADR-0017 の結果の見込みを取り下げる） | Accepted |
| [0019](0019-rpi-aarch64-environment.md) | Raspberry Pi（aarch64）を開発と MSL の全体実行の機械にする。`fetch-rumoca` は `target_arch` で配布物を選び、メモリは swap 8 GB で補う。elixir（erlang の glibc）は入れず、CI は x86_64 のまま | Accepted |
| [0020](0020-init-resettle-check.md) | プリフライトで初期化系を 2 回解き、2 回目で値が動いたら警告 GM-W10004 を出す（Rumoca は初期化方程式が読む関係式の反転で解き直さず、残差の評価を公開していない）。実行は変えない | Accepted |
| [0021](0021-resettle-only-when-relations-flip.md) | 初期化の解き直し（GM-W10004）は、1 回目のあとに関係式の記憶が変わったときだけ行う（ADR-0020 の案 D を狭めた形。Lightning の費用を省く） | Accepted |
| [0022](0022-structural-parameter-overrides.md) | パラメータの上書き（`--param`）があれば、ライブラリだけの session を複製して上書きを組み込んでからコンパイルする（実行時の上書きは同じ名前の修飾で写された値と時間イベントに届かず、黙って誤る） | Accepted |
| [0023](0023-desktop-and-web-process-layout.md) | 検査と実行は UI のプロセスから分ける。Desktop は `globe` の CLI を Tauri の sidecar にして stdio の JSON-RPC（`globe lsp` の枠）で話し、Web は Web Worker の wasm のまま。ワーカーは 1 つで 1 度に 1 要求、落ちたら作り直す。wasm の線形メモリは目標 128 MiB / 1 GiB、上限 2 GiB | Accepted |
| [0024](0024-own-formatter-and-lint.md) | 整形器と lint は Rumoca に依存しない自前の crate `globe-mode-fmt`（依存 0、wasm 可）で作り、CLI `globe fmt` / `globe lint`・LSP・wasm・ウェブアプリ群（web-apps.md の契約）の共通のエンジンにする。上流の tool-fmt は折り返し・並べ替え・空行を持たないため不採用 | Accepted |
| [0025](0025-native-library-closure.md) | ネイティブの `Workspace::with_libraries`（CLI・`globe lsp`・Desktop の sidecar）も、wasm の分割読み込みと同じく閉包のファイルだけを Session に読む。全部読む道は `with_libraries_full` に残す | Accepted |
| [0026](0026-fmi-import-placement.md) | FMI Import の置き方。`modelDescription.xml` は自前（`roxmltree`）で読む。共有ライブラリの読み込みは Desktop・CLI の別プロセスに限る。ME は GlobeMode のソルバで積分する。ユーザーの「A、B 両方」（2026-11-06）を、案 A（自前の C ABI。新 crate `globe-mode-fmi-import`、CS を実装）を既定、案 B（`fmi` 0.8）を同じ trait の任意の実装、と解釈した。B は zip 8.6.0 の脆弱性（RUSTSEC-2026-0367 など 4 件）と FMI 3.0 の不具合で入れていない | Accepted |
| [0028](0028-auto-esdirk34-fallback.md) | `auto` の回し直しは BDF → esdirk34 → dopri45 の順にする（dopri45 は硬い系で予算を使い切るため、陰的な esdirk34 を先に）。歩が丸めの幅より進まない失敗も対象。回し直しには元の予算を渡す（残りの時間を渡す版は Lightning が減った。(c) は ADR-0041 で改めた）。全例題で実行できた 309 → 310、管 301 のまま、減ったモデル 0 | Accepted |
| [0029](0029-external-builtin-rewrite.md) | `external "builtin"` が組み込みの数学関数を呼ぶだけの関数は、Dae を直列化の形で書き換えて組み込み演算にする（Rumoca の公開 API に hook が無く、構築 API は閉包だけのため）。MSL 4.0.0 の `Modelica.Math` の 13 個。限界は serde の形が非公開の契約であること | Accepted |
| [0030](0030-desktop-msl-placement.md) | Desktop は MSL を同梱せず、初回に app data dir の `msl/4.1.0/` へ取得する（URL・sha256・目印は xtask の `fetch-msl` と同じ。ダウンロードは `curl`、展開は `zip`）。`--library`・`GLOBE_LIBRARY` があれば取得せずそれを優先。xtask のコードは共有せず、定数の一致を CI で確かめる | Accepted |
| [0031](0031-fmi-export-p5a-first.md) | FMI Export は P5a（Rumoca の組み込みターゲット `fmi2` のテンプレートを改変せずに使う。Rumoca は frontend の `fmi_export.rs` からだけ呼ぶ）を先行し、P5b（自前のランタイム、S095）を並行して進める。FMI 2.0 のソースの FMU（ME・CS）、`globe fmu export` | Accepted |
| [0032](0032-p5b-own-runtime.md) | P5b の自前のランタイムは、FMI 2.0 ME の 35 関数を自前の cdylib `globe-mode-fmu` で出す（`fmi-export` 0.3.0 は FMI 3.0 のみで依存が増えるので採らない）。S095 はモデル（Decay）を crate に固定し、載せ替えの 3 つの道（FMU ごとにビルド・Rumoca で compile・Solve IR の解釈実行）は持ち越し | Accepted |
| [0033](0033-progress-and-cancel.md) | 進捗は段と積分の時刻 t（100 ms に 1 回まで）。中断は呼び手の持つトークン（`Arc<AtomicBool>`）を実行系が段の境目と session の道の `advance_to` の区切りで見る。facade に `SimulateHandle`、C はコールバックの戻り値、NIF は `cancel(token)`、Python はコールバックと Ctrl-C、wasm は postMessage と `terminate()`、LSP は `$/progress` と `$/cancelRequest`。止めたら途中の列と `GM-I11004` | Accepted |
| [0034](0034-ui-bench-method.md) | UI の比較は `GM-SMOKE` の行の末尾に `ready_ms`・`decay_ms`・`msl_ms` を足して測る（ブラウザは `bench_ui.py` の Playwright、Desktop は `GLOBE_DESKTOP_BENCH` と `desktop.yml` の Linux・Windows。S160 で macOS も）。RSS はプロセスごとの最大の 1 つ、バンドルは配るもの。3 回の中央値を `doc/bench/ui.md` の 4 UI × 3 OS の表に。しきい値は置かない | Accepted |
| [0035](0035-experimental-ui-leptos.md) | Leptos 版 UI は UI と計算（facade `globe-mode`）を 1 つの wasm に入れる（メインスレッドが止まるのは試験版だけの例外）。別の workspace、`trunk` を使わず `cargo build` → `wasm-bindgen --target web`（`mise run leptos:build`）。機能は textarea・検査・実行・MSL・ダークモード。測定は `bench_ui.py browser --ui leptos`、CI には入れない | Accepted |
| [0036](0036-experimental-ui-dioxus.md) | Dioxus 版 UI は Leptos 版（ADR-0035）と同じ作り（UI と計算を 1 つの wasm、別の workspace、CI に入れない）。違いは、Dioxus 0.7.10（`minimal` + `web`）、`dx` を使わず `cargo build` → `wasm-bindgen --target web`（`mise run dioxus:build`）、状態は `Signal`。測定は `bench_ui.py browser --ui dioxus` | Accepted |
| [0037](0037-icon-diagram-as-shape-data.md) | Icon / Diagram は形のデータ（JSON）で UI に渡し、UI が SVG の要素を組み立てる。字句解析だけで読み、`extends` の基底のアイコンを 1 段重ねる（Icon は S244、Diagram の読み取りは S245） | Accepted |
| [0038](0038-linearize-numeric.md) | 線形化は `ModelInstance` の上の数値の中心差分で行い、解析ヤコビ行列は使わない（S254） | Accepted |
| [0039](0039-native-cst-parser.md) | Track B の B1 は独立した crate `globe-mode-syntax` に置き、rowan の CST と、誤りがあっても木を作る寛容なパーサ（全バイトを木に残す。式・修飾・注釈の中身は不透明）を自前で書く。Rumoca にもまだつながない（S268。S269 で式、S272 で名前解決 `globe-mode-resolve` を付記） | Accepted |
| [0040](0040-multi-solver-compare.md) | 複数のソルバで 1 つのモデルを回して比べる。検査とコンパイルは 1 回、並列は同じコンパイル結果を共有するスレッド（最大 4 本。wasm は逐次）、比較は MSL の参照結果と同じ矩形の管（閾値 10^-n）。最大次数 `SimSettings.max_order` は cvode・ida だけが使い、持たないソルバは情報 GM-I10005 で注記する（S322） | Accepted |
| [0041](0041-auto-remaining-budget.md) | `auto` の回し直しには予算の残りを渡し、残りが無ければ回し直さず時間切れで返す（ADR-0028 (c) を改める）。放置した型付きの道のスレッドもトークンを見る（#6・#46） | Accepted |
| [0042](0042-review-ui-astro-islands.md) | UI の見た目の案のレビュー画面は、Svelte の島を持つ Astro の静的サイト（`src/Astro/review`）。iframe は sandbox の `allow-scripts` だけ、Markdown の読み書きは島から切り離した純粋な関数、CI は別のジョブ `review` | Accepted |
| [0043](0043-sim-animation.md) | 実行の結果のアニメーション。`DynamicSelect` の 2 番目の式は Rust（`globe-mode-fmt`）が小さな式の木にし、UI が結果の時刻の値で評価する（読めない式は静的な値に落として数える）。実行したモデルの図・アイコンだけ、本文を変えたら静的に戻す。3D（MultiBody）は three.js を推薦（足すかはユーザーの判断。S386） | Accepted（3D の描画は Proposed） |

0027 は欠番（git の履歴にも無い）。

書式: `NNNN-<題名>.md`。章は「状態 / 背景 / 決定 / 結果」の4つ。決定を覆すときは古い ADR を消さず、状態を Superseded にして新しい番号で書く。
