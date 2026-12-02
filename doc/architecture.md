# GlobeMode アーキテクチャ

- 版: v0（2026-10-18、S001）。
- 判断の理由は [adr/](adr/) に、機能の一覧は [features.md](features.md) に、順序は [roadmap.md](roadmap.md) にある。

## 1. 全体像

計算はすべて Rust のコアで行う。UI と各言語の API は、同じ facade（`globe-mode`）と同じ protocol 型（`globe-mode-protocol`）を通してコアを呼ぶ。

```mermaid
flowchart LR
  subgraph Front["フロントエンド（Phase A: Rumoca / Track B: native）"]
    P[parse] --> O[outline] --> CI[class_index / class_interface]
    CI --> F[flat] --> D[dae_structure]
  end
  CI --> G[connect_graph]
  D --> S[simulatability S0–S10]
  S --> X[executable]
  X --> SIM[sim driver + Integrator]
  SIM --> R[(ResultStore)]
  X --> FMU[FMU export 2.0 / 3.0]
  IMP[FMU import] --> SIM
  subgraph Clients
    UI[Svelte 5 UI<br/>Tauri / Browser Worker]
    LSP[LSP]
    CLI[globe CLI]
    API[Python · Julia · Zig · Elixir · Gleam]
  end
  G & S & R --> Clients
```

## 2. 配置

### 2.1 ディレクトリ

ユーザーが作った言語別の構成に合わせる。

```text
Cargo.toml                      virtual workspace（resolver 3, edition 2024）
mise.toml / mise.lock           ツールの版（rust / uv / cargo-deny / wasm-bindgen / node / pnpm / zig / julia / erlang / elixir / gleam）。rust-toolchain.toml は置かない
pyproject.toml / uv.lock        Python の依存（uv）
src/Rust/mod/<crate>/           workspace の library crate（2.2 の表）
src/Rust/apps/desktop/          Tauri 2 のシェル（Linux・Windows・macOS・Android）
src/Rust/apps/experimental/     leptos/ と dioxus/（別の Cargo workspace。S153・S155）
src/Rust/apps/web-*/            整形・lint のウェブアプリ群 actix・axum・loco・rocket（別の Cargo workspace。[web-apps.md](web-apps.md)）
src/Rust/xtask/                 build、bump-rumoca、diff-frontend、licenses、wasm --threads
src/Svelte/                     Svelte 5 + TypeScript の UI（S395: MultiBody の 3D は three.js を動的 import）。Tauri・ブラウザ・Android で共用する（Backend・WorkerBackend・TauriBackend、CodeMirror 6、診断・プロット・graph・ライブラリツリー・実行の設定。Diagram ビューは未実装）
src/Python/mod/                 Python パッケージ globe_mode（PyO3 と maturin）
src/Python/marimo/              marimo のノートブックと anywidget
src/Python/streamlit/           結果ダッシュボードとパラメータスイープ
src/Python/fastapi_fmt/  src/Astro/fmt/  src/Elixir/phoenix_fmt/  src/Gleam/wisp_fmt/   整形・lint のウェブアプリ群の残り（web-apps.md）
src/Astro/review/               UI の見た目の案と各 UI を 1 画面で見比べて採点する Astro の静的サイト（Svelte の島。S389、ADR-0042）
src/Elixir/  src/Gleam/         Rustler の NIF を呼ぶ薄いラッパ
src/VSCode/globe-mode/          VS Code 拡張（S059）。`globe lsp` を起動してつなぐだけ（vscode-languageclient）。VSIX は pack_vsix.py で作る
src/Julia/   src/Zig/           C ABI を呼ぶ薄いラッパ
src/Modelica/                   サンプルモデルと検証用ライブラリ
data/msl/                       MSL 4.1.0（取得スクリプトで置き、sha256 で確かめる。コミットしない）
doc/  log/                      文書と記録
```

### 2.2 Rust crate（`src/Rust/mod/`）

`src/Rust/mod/` に crate があるものは実装済み。`globe-mode-solver` と `globe-mode-testkit` はまだ作っていない。「今後」と書いたものは予定。

| crate | 責務 | 主な依存 |
| --- | --- | --- |
| `globe-mode-core` **（S002）** | `TextRange`、`Diagnostic{code,severity,stage,message,file,range,notes}`、検査段階 `Stage`（S0〜S10）、診断コード。S005 で `normalize`（防火壁 0 の本文の正規化）、GM-U・GM-E6001・GM-I7001 のコード、`Diagnostic::is_unsupported`。S007 で S7・S8 のコード（`GM-I7002`、`GM-E7001`、`GM-E8001`、`GM-W8001`〜`GM-W8004`）。今後: ID、単位、修正案（fix） | serde |
| `globe-mode-ir` **（S002）** | フロントエンドに依存しない中立 IR: `Outline`（クラス・コンポーネント・extends・connect、S004 で flow / stream と input / output）、`ClassIndex`（字句的な名前解決、extends を含むインターフェース、S004）、`BalanceCount`（スカラー）、`DaeCounts`（配列ごと、S003）、`DaeStructure`（未知数・方程式・incidence・`state_refs`、`without_ranges`、`merged_incidence`、S005）、`FlatSummary`（部品ごとの方程式数、S005）。S007 で `ClassOutline.imports`、`Outline::defines`、`InitStructure`（状態・パラメータ・離散・代数のスカラーごとの `fixed` / 明示された start / 束縛と、初期方程式）。S009 で初期方程式の参照。S010 で `DaeStructure::nonlinear`（方程式ごとに非線形に現れる未知数）と `PreflightStructure`（パラメータと start 値の評価の失敗、experiment annotation の生の値）。S089 で `ClassIndex` の import による名前解決と、作り置きの索引に重ねる `over`。今後: `ConnectSet` | core |
| `globe-mode-frontend` **（S002）** | `trait Frontend{outline, check}`。feature `rumoca`（Phase A、`src/rumoca.rs`）と feature `native`（Track B）。S005 で `Checker`（ライブラリを一度だけ読んだ Session を使い回す）、`DaeStructure` の抽出（`structure.rs`）、GM-U の振り分け（`unsupported.rs`、[ADR-0007](adr/0007-unsupported-classification.md)）。S007 で初期化系の構造の抽出（`init.rs`）と import のアウトライン。S010 で線形・非線形の判定（`structure.rs`）、プリフライトの入力の取り出し（`preflight.rs`。Rumoca の `NumericEvaluator` と、experiment annotation の読み直し）、`Checker` の文書の和集合（`check_retaining`、[ADR-0005](adr/0005-lazy-query-db.md)）。S011 で `CompiledModel` と `compile_retaining`。S012 で in-memory のライブラリ（`Checker::with_library_sources`。ファイルの組を Rumoca の in-memory の組（DurableExternal）として読む。wasm32 用） S094 で `fmi_export`（Rumoca の組み込みターゲット `fmi2` で FMU のソースを描く。[ADR-0031](adr/0031-fmi-export-p5a-first.md)）。S180 でライブラリのモデル名の誤りに候補（`globe-mode-fmt` の `LibraryTree` を使う）と、`-L` がサブフォルダのときの案内 | rumoca-compile、rumoca-ir-dae・rumoca-eval-dae・rumoca-core（S005、同じ rev）、rumoca-phase-solve（S094）、globe-mode-fmt（S180、依存 0） |
| `globe-mode-db` **（S004）** | salsa のクエリ DB（§3.2）: `outline` → `outline_shape`（防火壁 1）→ `class_index` → `connect_graph`（S004）。`shape` → `source_shape`（防火壁 0）/ `shape_map` → `check` → `flat_summary` / `dae_shape`（防火壁 2）→ `structural`（S005）。`identifiers` / `defined_classes` / `class_files` → `deps_closure`（S007。`check` に渡すファイルの絞り込み）。`index_report`（S7）、`init_shape` → `init_report`（S8、S007）。`loop_report`（S9）、`preflight_shape` → `preflight_report`（S10、S010）。`GlobeDb::with_libraries` と `check_model`（S0〜S10）。S011 で `compiled_model`。S012 で `GlobeDb::with_library_sources`（ライブラリをファイルの組で渡す。wasm32 用）。実行したクエリの記録（テストと計測） | salsa、frontend、graph、analysis |
| `globe-mode-analysis` **（S005: S6、S007: S7・S8）** | Hopcroft–Karp、粗い Dulmage–Mendelsohn 分解、`StructuralReport`（S6 の GM-E6001）。S007 で Pantelides 法（`pantelides.rs`、`IndexReport`。構造インデックスの見込み、状態選択の候補、動的な状態の数）と初期化系の検査（`init.rs`、`InitReport`）。S009 で初期化系のマッチング（`init_system.rs`、`InitMatching`。DAE とその微分 + 初期条件の二部グラフを DM 分解し、冗長な初期条件と初期条件の無い未知数を名指しする）。S010 で S9（`loops.rs`、`LoopReport`。BLT（再帰を使わない Tarjan 法）、貪欲な tearing、非線形のループの反復変数の start 値）と S10 の判定（`preflight.rs`、`PreflightReport`）。[ADR-0009](adr/0009-structural-index-and-init.md)、[ADR-0011](adr/0011-init-system-matching.md)、[ADR-0012](adr/0012-loops-and-preflight.md)。今後: `SimulatabilityReport` | core、ir、serde（Rumoca に依存しない。wasm32 でビルドできる） |
| `globe-mode-graph` **（S004: connect グラフ）** | connect グラフを flatten せずに作る。辺の種類（flow / stream / real / boolean …）、depth による部分回路の展開、graphology JSON。今後: ライブラリ / incidence のグラフ、差分、ForceAtlas2 | serde_json |
| `globe-mode-exec` **（S011）** | 実行系。Phase A は Rumoca の実行系（feature `rumoca-exec`、`rumoca-sim` の diffsol の BDF と Dormand–Prince 5(4)）で `CompiledModel` を実行し、中立の `SimRun` と診断（S10 の数値の部分 `GM-W10002`、実行の `GM-E11001`〜`GM-E11006`・`GM-I11001`・`GM-W11001`・`GM-U0004` / `GM-U0005`）を返す（[ADR-0013](adr/0013-exec-backend.md)）。S012 で session の道（`rumoca/session.rs`。Rumoca の FMI ME 風の host に数値積分のプラグインを差す。wasm32 のすべてのソルバと自前の積分器が通る。ネイティブの bdf・dopri45・auto は型付きの道のまま）、自前の積分器 6 つ（`rumoca/plugins.rs`、`plugins/rk.rs`（diffsol の esdirk34・trbdf2・tsit45）、`plugins/fixed.rs`（euler・heun・rk4））、`auto` の dopri45 への切り替え（`GM-I11002`）、パラメータの上書き（`param_overrides`、`GM-E10006`）と `tunable_parameters`。wasm32 でビルドできる（[ADR-0014](adr/0014-session-route-wasm.md)）。S014 でプリフライトを組み立ての lowering の結果で行うようにし（lowering は 1 回。ネイティブの dopri45 を除く）、実行系の中の段（`ExecStage`）を知らせる `run_with_progress` を足した（[ADR-0016](adr/0016-preflight-on-build-lowering.md)）。S018 でプリフライトに初期化の解き直し（初期化系を 2 回解いて動けば `GM-W10004`。[ADR-0020](adr/0020-init-resettle-check.md)）を足した。S123 で進捗と中断の `run_observed`（`Progress`・`CancelToken`。段の前と `auto` の回し直しの前、session の道は積分器を包んで 1 歩ごとに見る。止めたら `GM-I11004` と `Termination::Cancelled`。[ADR-0033](adr/0033-progress-and-cancel.md)）を足し、facade に `SimulateHandle`・`Workspace::simulate_observed` を置いた。今後: FMU-ME アダプタ（P5） | rumoca-sim、rumoca-solver（失敗の型）、rumoca-phase-solve、rumoca-solver-diffsol、rumoca-solver-rk45、diffsol、self_cell、frontend、sim |
| `globe-mode-syntax` **（S268・S269・S272）** | Track B の B1（[ADR-0039](adr/0039-native-cst-parser.md)）。Modelica 3.6 の字句解析（`lex`。全バイトがトークン）と、rowan の CST を作る寛容なパーサ（`parse`。誤りがあっても木を作り、`Error` 節点と `ParseError` を残す。木の文字列は元と一致）。クラスの定義・`extends`・`import`・部品の宣言・`equation` / `algorithm` 節（S268）、式（Pratt。優先順位・`if` 式・範囲・内包・呼び出し）・修飾（`ClassModification`）・注釈・方程式と文の中身（S269）と、式・クラス・宣言・`extends`・`import` の型付き AST（`ast`。S272 でクラスまで）。`redeclare` の引数と `enumeration(…)` の中は不透明。まだ `Frontend` にも CLI にもつなげない | rowan |
| `globe-mode-resolve` **（S272・S275・S341・S345・S351・S352・S354）** | Track B の B2 の最初の一切れ（[ADR-0039](adr/0039-native-cst-parser.md) の付記 S272）。クラスと部品の名前解決。`Library`（`within` で組むクラスの木。`package.mo` のディレクトリ構造・単一ファイル・`Modelica 4.1.0/` のような版つきのディレクトリを同じに扱う）が、型名（部品・short class・`extends`・`constrainedby`・`import`）と式の成分参照（S275 から `a.b.c` の続きまで。部品の型の中をたどる）を、Modelica 3.6 の 5.3 の探索（宣言 → 受け継いだ要素 → `import`〔修飾・別名・`*`・`{…}`〕を内側から外へ、`encapsulated` で止まり、最上位、組み込み。`class extends`・継承の輪の検出）で `Class` / `Component` / `Local` / `Builtin` / `Unresolved(Reason)` に解決する。`replaceable` の既定の型・`constrainedby`・`redeclare package M = X`（`extends`・部品・short class の修飾。1 段）はその型で解決し、成分参照の続きが既定の型で引けないときだけ、`extends B(redeclare T x)` の部品の再宣言と、参照のあるクラスから見直した型の名前（`class extends` で差し替えた `ThermodynamicState`）でも引く（S341。MSL の例題 566 本の未解決の参照 1330 → 0）。それでも引けない所は `Redeclare` の未解決として出す。まだ `Frontend` にはつなげない。**S279 から LSP の補完の `a.` が使う**（`Library::with_source`〔書きかけの文書を一時的に足す〕・`class_at`・`members_of`）。S345 から `members_of` も差し替えた後の型の要素を出し、読める文書の定義ジャンプも今の道で引けなかった成分参照だけ引き直す。S351 から、補完が差し替えた後の型を先にするのは、S341 の `step` と同じ門（続きの名前が引けず `Redeclare` になるとき）の内側だけで、差し替えていない同名の別の型の欄は出さない。S352 から `function_inputs`（関数の位置引数の名前。LSP の inlay hint が使う）。S354 から `Class.is_function`（LSP の call hierarchy が呼び先を関数に絞る） | globe-mode-syntax（rowan は syntax と同じ） |
| `globe-mode-dae` **（S290・S312・S325・S330・S334・S337・S351・S362・S364・S365・S367・S376）** | Track B の B4 の最初の一切れ（[ADR-0039](adr/0039-native-cst-parser.md) の付記 S290）。`globe-mode-flat` のフラットなモデルから、変数の役割（状態・代数・離散・既知）、`globe-mode-ir` の `DaeStructure`（連続の行と未知数）、釣り合いの数（`BalanceCount`）を作る。方程式の印字を `globe-mode-syntax` で読み直し、成分参照から incidence を取る。`if`・`when`・`algorithm` は枝の和集合を 1 行にする shortcut。Clock 型の変数と `initial algorithm` は数えない（Rumoca と同じ）。**S312** で、束縛の中の `der` を状態に数え、レコードの方程式（`y = Complex(a, b)`）は欄ごと、大きさ 0 の配列は未知数 0 と数える（Rumoca の釣り合いまで通った 201 本で判定・数・状態が 201/201）。**S325** で、クロックの区画（`sample`・`previous`・`when Clock()` を含む区画）の Real と方程式を離散に数え、`if` の枝の代入先ごと・レコードの離散の欄を分けて、構造の正則も 201/201。**S330** で、宣言より前の束縛の `plug.pin.v`（部品の配列を通した欄）を要素ごとに触れる行にして、構造の正則 253/253（Rumoca の釣り合いまで通った 253 本）。`f(x).T`（呼び出しのあとの欄）は `globe-mode-syntax` が読む。**S332** で、括弧の式への添字 `({…})[1]`（配列の部品の修飾の印字）も `globe-mode-syntax` が読み、MSL の例題で DAE にできたのが 471/471（Rumoca の釣り合いまで通ったのは 334 本。新しく比べられた MultiBody の 37 本は `Connections.isRoot` の根の決定が無く不一致）。**S334** で、関数に渡したレコードそのもの（`angularVelocity2(frame_a.R)`）は欄すべてに触れる行にして、構造の正則 334/334。**S337** で、初期方程式の `der(x) = 0` の `x` も状態に数え（Rumoca と同じ）、状態の数 334/334。**S351** で、要素ごとに展開したレコードの配列への方程式（`Complex aw[3]` の `aw = {…}`）も欄ごと（要素 × 欄のスカラー）に数える（Rumoca は同じ模型で釣り合いまで通らない）。**S362** で、レコードの配列の範囲への方程式（`statesFM[2 : n + 1] = mediums[1 : n].state`。始まりが整数のリテラルのとき）も要素 × 欄で数え、レコードの配列を関数に渡す参照（配列そのもの・`states[i + 1]`・範囲）は全要素の欄に触れる行にして、Rumoca の釣り合いまで通った 367 本で判定 367/367・構造の正則 367/367。**S364** で、左辺が離散の変数だけの配列の構築子 `{a[1], a[2]} = fill(…)`（`StateGraph` の `join.occupied = fill(…)`）を離散の方程式にして（連続の行にすると触れる未知数が無く構造特異になる）、S361 のあと 377 本で構造の正則 377/377。**S365** で、名前の表を整列した `BTreeMap` にして、変数でない参照（`time`・列挙値）のたびに全変数をなめない（部品 8000 個で 11 s → 1 s 未満）。まだ `Frontend`・LSP にはつなげない | globe-mode-flat・globe-mode-syntax・globe-mode-ir・globe-mode-analysis。dev: globe-mode-frontend（Rumoca の判定との突き合わせだけ） |
| `globe-mode-flat` **（S278・S284・S297・S312・S333・S334・S335・S336・S337・S339・S355・S361・S365・S367・S370・S374・S376・S377・S378）** | Track B の B3 の最初の一切れ（[ADR-0039](adr/0039-native-cst-parser.md) の付記 S278）。モデルをフラットな変数（名前・種類・型・大きさ・start・束縛・属性）と方程式（正規化した式の印字）の列にする。`Project`（`globe-mode-resolve` の `Library` と、クラスごとの CST を持つ）の `flatten(モデル名)`。部品の入れ子（`a.b[2].x`）、`extends`、修飾（外側が勝つ）、parameter の束縛、方程式の名前の付け替え、`connect`（potential は等式、flow は和が 0・つながない内側の flow と最上位のコネクタの flow は 0。`stream` は S355）、大きさが定数の配列と `for` の展開。`when` / 関数の呼び出し / 評価できない条件の `if` は式のまま残す。**S284** で、定数の条件の宣言（偽なら落とし、つながる `connect` も落とす）・定数の条件の `if` の方程式（選んだ枝だけ）・`inner` / `outer`（外側へたどって最初の同じ名前の `inner` へ付け替え）・レコードの束縛（欄ごとの修飾）・`[:]` と添字の大きさ（行列・範囲・`fill`・パッケージの定数・列挙の型）を足した。**S297** で `redeclare`（部品・`package`・`model`。`extends`・部品・short class の修飾。外側が勝つ）・`replaceable`（既定の型）・`class extends`・差し替えたパッケージの型と定数（`Medium.BaseProperties`・`Medium.nXi`。受け継いだクラスの中も差し替え後で引き直す）・型の配列（`type Axis = Real[3]`）を足した（MSL の例題 279 本）。**S312** で接続集合を葉の変数の単位にし、`protected` のコネクタの flow の 0・過剰決定コネクタ（`Connections.root`・`branch`・`potentialRoot`・`isRoot`。`flatten/graph.rs`）・行列とタプルの欄の大きさ・定数の `if` 式を畳む数え方を Rumoca の flat に合わせた（両方で通った 273 本で方程式の数 273/273）。**S333** で `Connections.isRoot`・`rooted` の根の決定（木の上の深さ・潜在的な根の優先度）を足し、これを条件に持つ `if` の方程式は選ばれた枝だけを残す（`Parts.Body`。MSL の例題で方程式の数 449/463）。**S334** で、配列を返すユーザー定義の関数の呼び出しの大きさと、木に選ばれなかった辺の `zeros(n) = equalityConstraint(a, b)`（`residue[n]`）を数えて 451/463（残りは Rumoca の数え方の誤り）。**S337** で、要素ごとに展開したレコードの配列（`Complex aw[3]`）への `aw = {…}` を要素の数だけ数えて 452/463。**S335** で、`[:]` の大きさを束縛の式から決める範囲を広げた（添字つきの参照・内包 `{e for i in 1:n}`・`vector`・要素ごとの組み込み関数・整数の引数で決まるユーザー定義の関数の戻り値・レコードの束縛 `r = other` の欄・宣言が後ろの部品の欄。`unsized-array` の 28 本が 1 本に）。**S336** で `Complex`・レコードの配列の束縛を要素ごとに（`{… for k in 1:n}`・N 次元・関数の戻り値・`fill`・部品の配列を通した欄の差）、左辺が式の内包の方程式を範囲の長さの本数と数え、`composite-binding` の 25 本をなくした（平坦化できた 477/566、Rumoca と通った 468 本で名前 468/468・方程式の数 457/468）。**S339** で、信頼できない入力に対する資源の上限（`Complex` の式 64 KiB、方程式 100 万本〔`too-large`〕、次元の積の溢れ）と計算量（部品の配列の `{…}` 修飾・`isRoot`・`connect(p, q)` を O(N²)・O(N³) から線形に）を直し、`initial equation` の `isRoot` の位置ずれと、名前だけが `Complex` のレコードの束縛落ちも直した。**S355** で `stream`（MLS 15）を展開した（`flatten/stream.rs`。接続集合の stream 変数ごとに、外側のコネクタの端の方程式 `x = <集合の混合>` を 1 本、式の中の `inStream`・`actualStream` を集合の混合の式〔端が 1 つなら相手の値、2 つ以上なら流量の重みの平均、つながないなら自分〕に置き換える。`Modelica.Fluid` の例題 20 本が平坦化でき、平坦化できた 518 → 538/566）。**S361** で、外側の階層で宣言した `inner` に `outer` 経由でつなぐ `connect`（`StateGraph` の `stateGraphRoot`。接続集合は階層をまたいで 1 つなので、`inner` が後ろで宣言されていて葉がまだ無くても、`inner` を宣言する階層の集合に入れる）・`inner outer`（実体を持ち、中の `outer` はそれにつながり、同じ階層の `connect` の端だけ外側の `inner` につながる）・`cardinality(c)` を条件に持つ `if` の方程式（全部の `connect` がそろってから枝を選ぶ）・差し替えた部品に掛かる元の宣言の `constrainedby C(x = …)` の修飾・内包の中の `inStream` の添字ごとの展開を足した（断る理由 `connect` の 10 本が 0 になり、平坦化できた 538 → 548/566）。**S365** で資源の上限を足した: `for` の方程式の反復の数（`MAX_ITERS`、100 万。方程式を作らない入れ子の `for` は `MAX_EQS` に数えられない）と、変数・方程式のスカラーの総数（`MAX_SCALARS`、200 万。配列は 1 つと数える `MAX_VARS`・`MAX_EQS` では `Real x[10000000]` を通し、DAE の構築が 4 GB を使った）を超えたら `too-large`（GM-U）で断り、次元・内包・`for` の積は溢れず頭打ちにする。レコードの配列の内包の束縛は範囲の i 番目を直接出す。**S367** で expandable connector（宣言済みの欄は変数に残し、端がすべて宣言済みの欄でどこからも読まれない接続集合は等式を作らず、等式を作った集合に入らない欄は `Var::unused_expandable`。DAE は未知数に数えない。MLS 9.1.3・Rumoca と同じ）と、レコードの配列の束縛（`r = other` の欄の配列・parameter の配列の要素 `k[i, 1]` と `anyTrue`・`isPowerOf2` で選ぶ `if`・配列への参照を要素ごとに分ける部品の配列への修飾）、2 次元の部品の配列の `connect`・範囲の切り出し `a[n:-1:1]` の `connect` を足した（断る 18 本が 5 本になり、平坦化できた 548 → 561/566）。**S370** で、`eval` に入力が定数に決まる Modelica の関数の `algorithm` を実行する評価器（`flatten/fneval.rs`。代入・`if`・`for`・`while`・`return`・`break`・`assert`、整数・実数・論理のスカラーと 1 次元の配列。`external`・`impure`・`print` は評価しない。仕事量〔呼び出し 1 回 64・文と反復 1・配列の確保と走査は要素の数〕の上限は 1 回の flat で `MAX_ITERS`〔S374 で呼び出しごとから変えた〕、同じ関数・同じスカラーの引数の結果は覚え〔S374〕、再帰は 16 段・文と式の入れ子は 32 段まで）を足し、`anyTrue`・`isPowerOf2`・`numberOfSymmetricBaseSystems` の決め打ちを MSL の本体の実行に置き換えて、`realFFTsamplePoints` で大きさが決まる FFT の 4 本を平坦化した（561 → 565/566）。**S378** で、package の定数・関数の値が、宣言した package と違う package（`extends P(n = 5)`・`redeclare package`・入れ子の package）を通って決まる経路を `route`（`Heir`・`Static`・`Relative`・`Ambiguous`）で 1 か所で決め、たどれたときだけ値を出し、たどれなければ断る（入れ子の package の定数、`P.Inner.c`、`redeclare package P = P` の受け渡し、`Lib5.X`、関数の戻り値の大きさ、静的な呼び出し `PP.f`・`Sub.f`。`(…)` つきの差し替えのメモの鍵、文字列の表の総量の上限）。評価できない条件の宣言・外部関数・欄を足す `expandable` の接続・長い形の `redeclare model` などは `Unsupported`（理由の分類つき）で断る。まだ `Frontend`・LSP にはつなげない | globe-mode-syntax・globe-mode-resolve（rowan は両方と同じ）。dev: globe-mode-frontend（Rumoca の flat との突き合わせだけ） |
| `globe-mode-solver` | `trait Integrator`（自前の driver 用。P5 と Track B）。S012 の自前の積分器は、Rumoca の数値積分のプラグイン `MeIntegratorBackend` に結びつくので exec に置き、Rumoca に依存しない係数と補間は sim の `integrators` に置いた（[ADR-0014](adr/0014-session-route-wasm.md)）。この crate はまだ作っていない | diffsol, sundials（feature） |
| `globe-mode-sim` **（S011）** | ソルバの名前の登録表（§3.3）、実行の設定の決定（指定 > experiment > 既定）、`ResultStore`（S011 は CSV。S012 で MAT v4 の `mat`（`write_mat4` / `read_mat4`、dsres の形）。Arrow IPC は持ち越し）、参照結果との比較（csv-compare の矩形の管を書き直したもの。S012 で比べる前のイベントの行の正規化 `normalize_events`）。S012 で固定刻みの係数と 3 次の Hermite 補間（`integrators`）、許容誤差の下限 1e-10（`GM-W10003`）、固定刻みの検査（`GM-I10004`・`GM-E10004`）。Rumoca にも実行系にも依存しない（wasm32 でビルドできる）。今後: ハイブリッドループの driver（FMU と Track B 用）。S386: `anim3d`（試作）は結果の列から MultiBody の `Visualizers.Advanced.Shape` を探し、各時刻の位置・姿勢・大きさ・色を出す（wasm・UI には未接続。[ADR-0043](adr/0043-sim-animation.md)） | core、ir S395: `anim3d`（MultiBody の `Shape` を結果の列の名前から探し、`shapeType` を束縛から引く。wasm の `anim3d`・LSP の `globe/anim3d` から呼ぶ。UI の 3D のタブが使う）。 |
| `globe-mode-fmi-import` | FMU の Import（S204 の Co-Simulation、S205 の Model Exchange。共有ライブラリの読み込みと、crate の中の RK4 / Dormand–Prince 5(4)。ネイティブのみで wasm32 には入れない）。S249 のマスター（Jacobi・固定刻み。S259 で Gauss–Seidel・`start`・Int32/Boolean の接続。`cosim.rs`）、S253 の `.ssp` の読み取り（`ssp.rs`。SSD の XML は `globe-mode-fmi` の `ssp.rs`）。SE は未 | globe-mode-fmi、libloading、zip、tempfile |
| `globe-mode-fmi` | FMU の `modelDescription.xml`、マスターアルゴリズム、パッケージング。S057 で `parse_model_description`。S094 で feature `export`（`export_me_sources`・`write_fmu`。FMI 2.0 のソースの FMU、zip、`cc` で linux64 の `.so`） | roxmltree（S057）、zip・frontend（S094、feature `export`） |
| `globe-mode-fmu` **（S095）** | 自前の FMI 2.0 Model Exchange のランタイム（P5b の 1 回目、rlib。共有ライブラリは S240 から `globe-mode-fmu-cdylib`）。`fmi2Instantiate`〜`fmi2GetDerivatives` の 35 関数を `extern "C"` で出す（FMUstate・方向微分・String は `fmi2Error` の stub）。S099 から、`fmi2Instantiate` が `resources/<完全修飾名>.mo` を compile して exec の `ModelInstance` で微分を求め、`modelDescription.xml` は `model_description` が同じ道で作る（[ADR-0032](adr/0032-p5b-own-runtime.md)）。S109 から事象（状態事象・`reinit`・`sample` の時刻事象）も回す（`fmi2GetEventIndicators`・`fmi2NewDiscreteStates`）。S112 から代数・離散の変数も値参照 `2n+p..` で読める（`fmi2GetReal`・`fmi2GetInteger`・`fmi2GetBoolean`）。S114 から入力（`causality="input"`）を `fmi2SetReal` で書ける（`ModelInstance::set_input`）。S137 から同じ cdylib で FMI 3.0 の ME（`fmi3*`、`model_description_3`）も出す。`tests/fmpy.rs` が FMU に詰めて FMPy で回す（Decay・HarmonicOscillator・BouncingBall・SampleCounter・NonlinearLoop・InputDecay）。FFI なので workspace の `unsafe_code = "forbid"` を外す | frontend、exec |
| `globe-mode-fmu-cdylib` **（S240）** | `globe-mode-fmu` の共有ライブラリ（cdylib だけ）。`pub use globe_mode_fmu::*;` の 1 行で `fmi2*`・`fmi3*` の入口を共有ライブラリから出す。`globe-mode-fmu` は rlib だけで、facade が依存しても入れ子の `cargo build` に書き換えられない（doctest が戻る） | fmu |
| `globe-mode-protocol` **（S035）** | facade の入出力の serde 型: `CheckResponse`（`globe check --json` の形）、`SimulateRequest` / `SimulateResponse`（wasm の `Request` / `Response` の形）、`ParametersResponse`、`StructureCounts`。core・ir・analysis の型を再公開する。応答は Serialize だけ。今後: JSON Schema（schemars。core・analysis の型に derive が要る）、TypeScript と Python の型の生成 | core, ir, analysis, serde |
| `globe-mode` **（S035）** | 公開する Rust API（facade）: `Workspace{new, with_libraries, with_library_sources, set_file, remove_file, load_dir, files, outline, check, deps, flat, graph, compile, tunable_parameters, simulate, simulate_with, db}` と `solvers()`。中身は db の `check_model` / `compiled_model_with_overrides` と exec の `run` を呼ぶだけ。`simulate_with` が「検査 → コンパイル → 実行」を 1 本にまとめ（S034 まで CLI と wasm が別々に持っていた）、時系列とコンパイル済みのモデルも返す（CLI が MAT を書くため）。db・exec・sim を `db` / `exec` / `sim` として再公開する（CLI の文字の表示と結果の書き出し用）。今後: `export_fmu` | core, ir, frontend, graph, db, exec, sim, protocol |
| `globe-mode-lsp` **（S038）** | `lsp-types` の型と自前の JSON-RPC（`Content-Length` の枠、1 本のスレッド）。`Server::handle` が facade の `Workspace` を呼ぶ: `didOpen` / `didChange`（Full）→ 最上位の model / block / class を `check` → `publishDiagnostics`、`documentSymbol`（アウトライン。入れ子のクラスとコンポーネントが子。S276 から、構文の誤りで Rumoca のアウトラインが引けないときは `globe-mode-syntax` の CST から作る。`tolerant.rs`）、`hover`（クラスの種類と extends）。S053 で `formatting`（`globe-mode-fmt`、文書全体を 1 つの TextEdit）、`completion`（予約語・`Outline` の名前・ライブラリの最上位クラス名、`.` の後ろは部品の型の部品名。`completion.rs`）、lint の診断（`GM-L0001`〜`GM-L0003`、warning）。S132 で `definition`・`references`、S161 で `rename`（`definition.rs` の `references_at` / `rename_at`。UI 向けの `globe/references`・`globe/rename` も同じ計算。wasm からも呼ぶ。**S368 から、この 2 つは開いている文書の全部〔UI は開いているタブの全部〕に届き、`[{uri, range}]` と `{changes}` を返す**。`references_in` / `rename_in` が `textDocument/*` と同じ規則で広げる。S372: `Doc::own` が偽の文書〔ライブラリのタブ〕は変えず、文書ごとに自分の定義へ解決し〔`at_home`〕、読めない自分の文書に名前があれば断る）。Transport は stdio（`globe lsp --library DIR`）。S049 から Desktop の sidecar が話す独自の要求 `globe/*`（S177 時点の一覧は `lib.rs` の `match`）: `check`・`tunableParameters`・`simulate`・`simulateColumns`・`graph`・`format`・`lint`・`solvers`・`exportFmu`・`models`・`definition`・`hover`・`completion`・`references`・`rename`・`libraryTree`・`librarySearch`・`librarySource`。ほかに `textDocument/prepareRename`（S166）、`workspace/didChangeConfiguration`（S143）、`$/progress`・`$/cancelRequest`（S136）。S279 から補完の `a.` は、今の道で出ないとき `globe-mode-resolve` で引く（`Server` が `Library` を 1 回だけ持つ）。S352 から `textDocument/inlayHint`（関数の呼び出しの位置引数の名前。`inlay.rs`。同じ `Library` で引く）。S354 から call hierarchy（`prepareCallHierarchy`・`incomingCalls`・`outgoingCalls`。関数だけ。`call_hierarchy.rs`。呼び元は `references` と同じ道、呼び先は inlay hint と同じ道）。今後: パッケージの中のモデルの検査 | globe-mode, globe-mode-fmt, globe-mode-resolve, lsp-types |
| `globe-mode-fmt` **（S053）** | Modelica の整形器と lint（[format-style.md](format-style.md)、[ADR-0024](adr/0024-own-formatter-and-lint.md)）。`lexer`（コメントもトークン、直前の改行数）→ `structure`（クラス・節・ブロックの段付けと空行）→ `layout`（括弧の木を 80 桁に配置。収まらなければ開きで改行、グループの境目で改行）→ `annotation`（図形プリミティブの引数の並べ替えと `origin` の補完）。`lint` は 3 規則。`tree`（S127）はファイルの見出し（`within` と最初のクラスの種類・名前・説明）だけを読む `LibraryTree`（直下の子とクラスのファイル。wasm の `library_tree` / `library_source`、LSP の `globe/libraryTree` / `globe/librarySource`、Svelte の `LibraryTree.svelte` が使う）。S244・S245 の `icon`・`diagram` は Icon・Diagram の注釈を形のデータにし、S386 の `dynamic` は `DynamicSelect` の動的な式を小さな式の木にする（評価は UI。[ADR-0043](adr/0043-sim-animation.md)）。出力を字句解析し直してトークン列を照合する。依存 0、wasm32 可。CLI `globe fmt` / `globe lint`（標準入力の `--json` がウェブアプリ群の契約、[web-apps.md](web-apps.md)）、LSP、wasm の `format` / `lint`、Svelte の「整形」から使う | —（依存なし） |
| `globe-mode-cli` **（S002）** | バイナリ `globe`（S035 から facade `globe-mode` 経由。S038 で `lsp` サブコマンド。S053 で `fmt`（`--check` / `--indent` / `--width` / `--no-insert-origin`、標準入力は `-` だけ（`--json` でも `fmt --json -`。S199・S209）と `lint`（`--disable`、`--json`）。`--json` は protocol の型で、形は `tests/snapshots/` で守る）（`outline` / `check` / `graph` / `flat`、`--json`、S003 で `--library`、S004 で `graph` とディレクトリの入力、S005 で `check` を db 経由にして S6・GM-U を表示し、`flat` を足した。S007 で `check` に S7・S8 の行と `--json` の `s7` / `s8` / `init`、`deps`（`check` に渡すファイルの閉包）を足した。S011 で `simulate`。S012 で `simulate` に `--param NAME=VALUE`・`--step`・`--list-parameters`・`--list-solvers`・`--format csv\|mat`。S024 で `--param` があれば、ライブラリだけの session を複製して上書きを組み込んでからコンパイルし直す（`Checker::compile_retaining_with_overrides`。wasm も同じ。[ADR-0022](adr/0022-structural-parameter-overrides.md)）。終了コード（S199 で整理。`globe --help` の末尾にも出る）: 0 成功 / 1 モデルの誤り・整形が要る・lint の指摘 / 2 使い方の誤り・入力を読めない・結果を書けない / 3 未対応（GM-U）だけで止まった（`check`・`simulate`）。`\| head` で読み手が先に閉じても終了コードは変わらない。`-o` は入力・ライブラリ・`.mo` を上書きしない） | clap |
| `globe-mode-c` **（S075）** | C ABI（cdylib + staticlib）。facade の `Workspace` を不透明な `GmWorkspace *` で包む: `gm_workspace_new(libraries_json)` / `gm_workspace_free` / `gm_set_file` / `gm_load_dir` / `gm_check` / `gm_graph` / `gm_simulate(ws, model, settings_json)` / `gm_solvers` / `gm_string_free`。結果は JSON の `char *`（誤りは `{"error": …}`、panic は `catch_unwind` で止める）。ヘッダ `include/globe_mode.h` は手書きで、`tests/header.rs` が `extern "C"` の署名と突き合わせる（cbindgen は入れない）。Zig・Julia から使う。FFI なので workspace の `unsafe_code = "forbid"` を外す | globe-mode |
| `globe-mode-nif` **（S082）** | Erlang の NIF（Rustler、cdylib）。Erlang モジュール `globe_mode_nif` に `new(libraries)` / `set_file` / `load_dir` / `check` / `graph` / `simulate(ws, model, settings_json)` / `solvers` を出す。ワークスペースは `ResourceArc<Mutex<Workspace>>`、結果は JSON の文字列（`{:ok, json}` / `{:error, 理由}`）。Mutex を取る NIF は S214 からすべて DirtyIo（`format`・`lint` だけ DirtyCpu）。Mutex が panic で poison されても使い続ける。Elixir（`src/Elixir/globe_mode`）から使う。`rustler::init!` が unsafe を作るので workspace の `unsafe_code = "forbid"` を外す | globe-mode、rustler |
| `globe-mode-py` **（S039）** | PyO3（abi3-py312）で facade の `Workspace` を包む `globe_mode._native`（`Workspace{new(libraries), set_file, load_dir, check, graph, simulate}` と `solvers()`。入出力は JSON の文字列）。maturin が Python パッケージ `globe_mode` に入れ、`__init__.py` が `dict` への変換と、結果の CSV を polars の表にする `table()` を受け持つ。`unsendable`（salsa のデータベースは Sync でない）。S085 で `simulate_columns`（列ごとの f64 の `bytes`。Arrow・numpy は入れない）、S111 で `format` / `lint`、S118 で `export_fmu`、S129 で `simulate` / `simulate_columns` の `on_progress`（進捗と中断） | globe-mode, pyo3 |
| `globe-mode-wasm` **（S012）** | wasm-bindgen（wasm32-unknown-unknown）。S035 から facade `globe-mode` の `Workspace::simulate_with` に JS の時計（`performance.now()`）と線形メモリの大きさを足すだけ（`Request` / `Response` は protocol の型）。`Workspace`（ライブラリを 1 回だけ読む、`set_file`・`remove_file`・`files`・`simulate`）と `simulate`・`solvers`・`version`・`memory_bytes`・`last_panic`。入出力は JSON の文字列。ネイティブの `globe simulate` と同じ道（db の `check_model` → `compiled_model` → exec の `run`）。S012 は Node で確かめた（[ADR-0014](adr/0014-session-route-wasm.md)）。S036 で `--target web` の糊と Web Worker（`web/worker.js`・`web/client.js` の `GlobeWorker`。panic の後は Worker を作り直し、ライブラリとファイルを再生する）。S037 からライブラリは分割読み込み（frontend の `Checker::with_library_sources_split`。MSL で読み込み後 62 MiB）。今後: Gleam の JS target、marimo の anywidget S347 から `Workspace.check_with(model, frontend)`（`rumoca`・`native`。feature `native` は既定で入る。大きさは +1.8%）。S138 から `Workspace.definition`（定義ジャンプ。`globe-mode-lsp` の `definition::definition_at` を呼ぶ。wasm が lsp に依存するのはこれだけ）。 | wasm-bindgen 0.2.129（`=` で固定）、db、exec、sim、lsp（S138。定義ジャンプだけ） |
| `globe-mode-testkit` | MSL コーパス、ファネル比較、omc との照合、Reference-FMUs（S003 の突き合わせと S005 のファネルは、ひとまず xtask に置いた） | — |
| `xtask` **（S003）** | `cargo xtask fetch-msl` / `fetch-rumoca` / `msl-compare` / `msl-funnel`（S005。S007 で S7・S8 の列）/ `omc-compare`（S008。omc を別プロセスで呼ぶ）/ `diff-frontend`（S300。自前の parse → resolve → flat → dae を Rumoca と一度に突き合わせ、報告 [frontend-diff.md](frontend-diff.md) と回帰を出す。S369 から `--library <dir> --package <根> [--examples-in <段>] [--shard i/n]` で MSL 以外の公開ライブラリの例題も）/ `bump-rumoca`。場所は `src/Rust/xtask` | sha2, zip, db, analysis |

### 2.3 ツールチェーン

[ADR-0003](adr/0003-toolchain.md) にまとめた。

- **言語の管理は mise・uv・cargo で分担する**。mise がツールの版（`mise.lock`）、uv が Python と依存（`uv.lock`）、cargo が Rust の依存（`Cargo.lock`）を受け持つ。
- Rust の版は `mise.toml` に一本化し、`rust-toolchain.toml` は置かない。mise が設定する `RUSTUP_TOOLCHAIN` が優先されるため。
- **既定は stable**。Rumoca の `rust-toolchain.toml`（nightly 固定）は Rumoca 自身のワークスペースでしか効かない。git 依存として取り込むと、GlobeMode 側のツールチェーンでビルドされる。
  - ただし、Rumoca のコードが nightly の機能を使っていれば stable では通らない。**P1 で確かめる**。
- スレッドを使う wasm だけは nightly でビルドする。`-Z build-std` と atomics が要るためで、コマンドは `xtask wasm --threads`。配信には COOP/COEP のヘッダか coi-serviceworker が要る。
- wasm と Android の target は mise の rust の `targets` で宣言する。Python 本体は uv が `.python-version` から取得する。手順は [mise-setup.html](mise-setup.html)。
- wasm の糊を作る `wasm-bindgen` の CLI も mise で入れる（`"github:wasm-bindgen/wasm-bindgen" = "0.2.129"`、S012）。Cargo.toml の `wasm-bindgen = "=0.2.129"` と同じ版でないと糊が作れないので、上げるときは両方を同じにする。getrandom 0.3 の wasm の backend は `.cargo/config.toml` の `[target.wasm32-unknown-unknown]` の rustflags（`getrandom_backend="wasm_js"`）と getrandom の feature `wasm_js`（`globe-mode-exec` が wasm32 のときだけ直接の依存にして有効にする）で与える（[ADR-0014](adr/0014-session-route-wasm.md)）。

### 2.4 版を書いている場所（S172）

GlobeMode の版は 0.2.0（前は Cargo と Tauri が 0.0.1、Python が 0.1.0、VS Code の拡張が 0.0.5 とばらばらだった）。上げるときは次の表を全部直す。lock は自分のパッケージの行だけが変わる（Rust は `cargo update -w`、Python は `uv lock`。依存の版を上げない）。版は 1 か所から配らない（スクリプトを作らない）。

| 場所 | 書き方 | 前の値 |
| --- | --- | --- |
| `Cargo.toml`（ルート） | `[workspace.package] version` と、`[workspace.dependencies]` の `globe-mode-*` の path 依存の `version`（14 行）。`src/Rust/mod/*` と `xtask` は `version.workspace = true` | 0.0.1 |
| `src/Rust/apps/desktop/Cargo.toml`、`tauri.conf.json` | Tauri の bundle と updater の版（`release.yml` は書き換えず、タグの版と違えば最初のジョブで止める。S195）。`tauri.android.conf.json` と `gen/android` は版を持たない | 0.0.1 |
| `src/Rust/apps/experimental/{leptos,dioxus}/Cargo.toml` | `version` と `globe-mode` の path 依存の `version` | 0.0.1 |
| `src/Rust/apps/web-{actix,axum,loco,rocket}/Cargo.toml`（と各 README の `globe-mode-fmt` の版） | `version` | 0.0.1 |
| `Cargo.lock`（ルート、desktop、leptos、dioxus、web-*） | 自分の crate の `version` の行だけ | 0.0.1 |
| `pyproject.toml`、`uv.lock` | wheel の版（`release.yml` は書き換えず、タグの版と違えば最初のジョブで止める。S195） | 0.1.0 |
| `src/Python/{fastapi_fmt,streamlit}/pyproject.toml`、各 `uv.lock` | 試験アプリの版 | 0.1.0 |
| `src/Svelte/package.json` | UI の版（`private`） | 0.0.1 |
| `src/VSCode/globe-mode/package.json` | 拡張の版。`pack_vsix.py` が VSIX の名前と manifest に使う | 0.0.5 |
| `src/Astro/fmt/package.json` | 試験アプリの版 | 0.1.0 |
| `src/Astro/review/package.json` | レビュー画面の版（`private`。S389） | 0.2.0 |
| `src/Elixir/globe_mode/mix.exs`、`src/Elixir/phoenix_fmt/mix.exs` | `version:` | 0.0.1、0.1.0 |
| `src/Gleam/globe_mode/gleam.toml`、`src/Gleam/wisp_fmt/gleam.toml` | `version =` | 0.1.0、1.0.0 |
| 版を持たないもの | `src/Julia`・`src/Zig`（`Project.toml`・`build.zig.zon` が無い）、`pnpm-lock.yaml`・`mix.lock`・Gleam の `manifest.toml`（自分の版を書かない） | — |
| 実行時に Cargo の版を読むもの | CLI の `--version`（clap の `version`）、LSP の `serverInfo.version` と wasm の版は `CARGO_PKG_VERSION` から取る（書き写していない）。C ABI と FMU の `generationTool`（`GlobeMode globe-mode-fmu`）は版を返さない | — |
| 版でない 0.0.1 | `src/Modelica/GlobeModeValidation/package.mo` の `version="0.0.1"`（Modelica ライブラリ自身の版。試験 `globe-mode-db/tests/switching.rs` が使う）。上げない | 0.0.1 |

タグを打つ前の手順（dry run、鍵、打ち直し）は [release.md](release.md)。

Rumoca の rev は GlobeMode の版ごとに固定する（[ADR-0002](adr/0002-rumoca-adapter.md) の付記）。

### 2.5 GitHub Actions の workflow（S177）

`.github/workflows/` の 12 本。push で回るのは `ci.yml` と、変更した場所だけで回る `android.yml`・`vscode.yml`。ほかは手動（`gh workflow run <名前>.yml`）か定期。

| workflow | きっかけ | 中身 |
| --- | --- | --- |
| `ci.yml` | main への push、`pull_request`（使わない決め）、毎週月曜 03:00 JST の全体、手動（入力 `full`。既定は全体） | 差分だけを検査する（[ADR-0006](adr/0006-incremental-ci.md)）。ジョブ `plan`・`rust-linux`・`rust-windows`・`rust-sundials`・`deny`・`wasm-node`・`ui`・`msl`・`python`・`lang`（Zig・Julia・Elixir・Gleam。S223 から Phoenix・Wisp の試験も）・`web`（S215。Rust のウェブアプリ 4 種の `cargo build` と試験。別の workspace なので、自分のディレクトリか `globe-mode-fmt` を変えたときだけ）・`astro`（S223。Astro のウェブアプリの試験）・`review`（S389。UI の見た目のレビュー画面 `src/Astro/review` の Node の試験・ビルド・Playwright。`globe` も Rust も要らず、`src/Astro/review/**` と `doc/design/variants/**` の変更で立つ。[ADR-0042](adr/0042-review-ui-astro-islands.md)）・`ui-exp`（S233。Leptos・Dioxus の試験版 UI が wasm32 でビルドでき試験が通るか。別の workspace なので、`src/Rust/apps/experimental/**` か facade `globe-mode`〔とその依存〕を変えたときだけ）・`desktop`（S255。Desktop のシェル〔別の workspace〕の `cargo test`。`tauri-backend.ts` の method 一覧・CSP の一致など。sidecar の試験は `GLOBE_BIN` が無いので省かれ、`desktop.yml` が回す。`src/Rust/apps/desktop/**`・`tauri-backend.ts`・`index.html` を変えたときだけ）・`docs`。`python` は S218 から FastAPI のウェブアプリの試験（#73）、S223 から marimo・Streamlit の試験も回し、`python`・`lang`・`astro` は CLI（`globe-mode-cli` とその依存）の影響でも立つ |
| `msl-sim.yml` | 手動 | MSL の全例題の `msl:funnel` と `msl:sim`、分割読み込みの全例題の一致（`split-all`）、14 ソルバの表（`solvers`・`solvers-report`、[msl-solvers.md](msl-solvers.md)） |
| `libraries.yml` | 手動、毎週月曜 06:00 JST | MSL 以外の公開ライブラリ 7 つの検査（`msl-funnel`・`msl-sim`・S369 から `diff-frontend --library`〔自前の parse → resolve → flat → dae を Rumoca と突き合わせる。flat の上限 `too-large` で断る例題も数える〕）と表（[libraries.md](libraries.md) の元。S058） |
| `resources.yml` | 手動 | 最大 RSS と wasm の線形メモリの測定（S051・S054） |
| `fmu-export.yml` | 手動 | Export した FMU を FMPy と fmusim で確かめる（FMI 2.0・3.0、複数の OS の同梱、各 OS の FMPy・fmusim、P5b のネイティブビルド。S098・S105・S234） |
| `fmu-import.yml` | 手動 | Import の試験を Linux・Windows・macOS で回す（Reference-FMUs の参照の CSV・解析解との突き合わせ、`globe fmu info` / `run`。S204・S205） |
| `desktop.yml` | 手動 | Tauri の Desktop の .deb・.msi・.dmg と smoke、UI の測定（S049・S160） |
| `android.yml` | 手動、main の `src/Rust/apps/desktop/**`・`src/Svelte/**` の変更 | debug・release の APK と API 34 のエミュレータの smoke（S092・S100・S106） |
| `web.yml` | 手動 | ブラウザ版の配布物 `globe-web`（S145。S380 から wasm・npm のライセンス表と SBOM も入る） |
| `ui-bench.yml` | 手動 | 3 UI のブラウザ版の測定（S156、[bench/ui.md](bench/ui.md)） |
| `vscode.yml` | 手動、main の `src/VSCode/**` の変更 | 本物の VS Code で拡張を確かめる（S165）。S233 から Linux・Windows・macOS の 3 OS（`fail-fast: false`。`xvfb-run` は Linux だけ） |
| `release.yml` | タグ `v*` の push、手動（dry-run。入力 `tag` でタグの経路も、Release は作らない） | `globe`・Python の wheel・Desktop の bundle・サードパーティの表（`THIRD-PARTY*.md`）・CycloneDX の SBOM（`sbom-*.cdx.json`）を作り Release に付ける（S044・S074・S135・S195・S380）。手順は [release.md](release.md) |

## 3. 中核の設計

### 3.1 フロントエンドと Rumoca アダプタ

[ADR-0002](adr/0002-rumoca-adapter.md) にまとめた。

#### 依存のしかた

- `rumoca-*` はすべて同じ git の `rev` から取り、`default-features = false` にする。
- **umbrella crate `rumoca` は使わない**。zenoh・gamepad・UDP を引き込むため。

#### 閉じ込め方

- cargo-deny の `bans` に `wrappers = ["globe-mode-frontend", "globe-mode-exec"]` を設定し、ほかの crate から Rumoca を直接使わせない。
  - 対象は `rumoca-compile`。S005 で足した `rumoca-ir-dae`・`rumoca-eval-dae`・`rumoca-core` は Rumoca の内部の crate からも使われるので、`wrappers` に書けない。frontend だけが直接依存することは、Cargo.toml のレビューで守る。
- Rumoca の型は中立 IR（`globe-mode-ir`）に変換してから外に出す。Rumoca の API が変わっても直すのはアダプタだけで済み、Track B（自前コア）に替えても下流は変わらない。

#### 更新

- 月に1回 `xtask bump-rumoca` で `rev` を上げる。
- MSL コーパスのファネルの差分を作業記録に残す。

### 3.2 遅延評価とシミュレーション前のアサーション

[ADR-0005](adr/0005-lazy-query-db.md) にまとめた。

**salsa のクエリ**は次のとおり（`globe-mode-db`。S004〜S010 で作ったものと、予定のもの）。

```text
SourceFile ─┬─▶ outline ─▶ outline_shape ─┬─▶ class_index ─▶ connect_graph           （S004）
            │              防火壁 1       └─▶ defined_classes ─▶ class_files ─┐
            │                                                                 ▼
            └─▶ shape ─┬─▶ source_shape ─┬─▶ identifiers ──────────────▶ deps_closure（S007）
                       │   防火壁 0      │                                    │ 閉包のファイルだけ
                       └─▶ shape_map     └─────────────────────────────────▶ check（S0〜S5）
                                                                              ├─▶ flat_summary
                                                                              ├─▶ dae_shape ─┬─▶ structural（S6）
                                                                              │   防火壁 2   └─▶ index_report（S7）
                                                                              │                         │ dynamic_states
                                                                              └─▶ init_shape ───────────┴─▶ init_report（S8）
```

| クエリ | 入力 | 比較 | 役割 | 状態 |
| --- | --- | --- | --- | --- |
| `SourceFile` / `Workspace` | （入力） | — | ファイルのパスと本文 / 開いているファイルの集まり。MSL などのライブラリは salsa に入れず、`Checker` が一度だけ読む | S004 |
| `outline(file)` | SourceFile | Eq | アウトライン（位置あり）。IDE の機能（アウトライン、位置）に使う。構文の誤りは S0 | S004 |
| `outline_shape(file)` | outline | **Eq** | **防火壁 1**。位置を 0 にした写し。索引とグラフは、空白やコメントだけの編集では再計算しない | S004 |
| `class_index(workspace)` | outline_shape | Eq | 完全修飾名の索引（`within` を反映）。字句的な名前解決と、extends を含むインターフェース（`interface`） | S004 |
| `connect_graph(workspace, request)` | class_index | Eq | **flatten しなくても描ける**。`GraphRequest`（モデル、depth） | S004 |
| `library_graph(workspace, library, request)` | class_index、入力 `Library` | Eq | ライブラリがあるときの `connect_graph`。ワークスペースの索引をライブラリの索引（入力 `Library`。`Checker::library_outlines` の世代が変わったときだけ差し替える）に重ねる（[ADR-0005](adr/0005-lazy-query-db.md)） | S122 |
| `shape(file)` | SourceFile | Eq | 正規化した本文と位置の対応表（`globe_mode_core::normalize`） | S005 |
| `source_shape(file)` | shape | **Eq** | **防火壁 0**。コメントを除き、空白を 1 個に畳んだ本文。空白やコメントだけの編集では、Rumoca のコンパイルが走らない | S005 |
| `shape_map(file)` | shape | Eq | 正規化後の位置 → 元の本文の位置。診断の位置を戻すのに使い、`check` の依存には入れない | S005 |
| `identifiers(file)` | source_shape | Eq | 本文に現れる識別子（キーワードを含む。文字列の中は除く）。`deps_closure` が、参照しているかもしれないクラスの名前として使う | S007 |
| `defined_classes(file)` | outline_shape | Eq | ファイルが定義する**トップレベル**のクラスの単純名。入れ子のクラスは入れない（ありふれた同名の入れ子で、無関係のファイルが入るため） | S007 |
| `class_files(workspace)` | defined_classes | Eq | 単純名 → 定義するファイルの表と、構文の誤りのあるファイルの一覧 | S007 |
| `deps_closure(workspace, request)` | class_index、class_files、identifiers | Eq | `check` に渡すファイル（広めに見積もる）。モデルのファイルから始め、識別子と同じ名前のクラスを定義するファイルを固定点まで足す。構文の誤りのあるファイルはいつも入れる。モデルがワークスペースに無ければ空。`globe deps` で見られる | S007 |
| `check(workspace, request)` | 閉包のファイルの `source_shape` と `Checker` | Eq | Rumoca の resolve・flatten・ToDae。`CheckReport`（S0〜S5 の診断、位置付きの `DaeStructure`、`FlatSummary`、初期化系の構造）。`CheckRequest` はモデル名。使わないファイルの編集では再実行されない（S007） | S005 |
| `flat_summary(workspace, request)` | check | Eq | flat モデルの要約（`globe flat`）。S5 で数が合わないときの、部品ごとの方程式数 | S005 |
| `dae_shape(workspace, request)` | check | **Eq** | **防火壁 2**。位置を落とした `DaeStructure` | S005 |
| `structural(workspace, request)` | dae_shape | Eq | S6（`globe-mode-analysis` の `StructuralReport`） | S005 |
| `index_report(workspace, request)` | dae_shape | Eq | S7（Pantelides 法の `IndexReport`。[ADR-0009](adr/0009-structural-index-and-init.md)） | S007 |
| `init_shape(workspace, request)` | check | **Eq** | 位置を落とした初期化系の構造（`InitStructure::without_ranges`）。防火壁 | S007 |
| `init_report(workspace, request)` | init_shape、dae_shape、index_report | Eq | S8（`InitReport`）。要る初期条件の数に、S7 の動的な状態の数を使う。S009 から、初期方程式の参照と S7 の微分の回数から初期化系をマッチングする（`InitReport::matching`） | S007、S009 |
| `loop_report(workspace, request)` | dae_shape、index_report、init_shape | Eq | S9（`LoopReport`。[ADR-0012](adr/0012-loops-and-preflight.md)）。S7 で微分が要らなければ der の形、要れば Pantelides 法の最高階の系を BLT に分ける。反復変数の start 値の有無に `init_shape` を読む | S010 |
| `preflight_shape(workspace, request)` | check | **Eq** | 位置を落としたプリフライトの入力（`PreflightStructure::without_ranges`）。防火壁 | S010 |
| `preflight_report(workspace, request)` | preflight_shape | Eq | S10 の静的な部分（`PreflightReport`。パラメータと start 値の評価、experiment annotation） | S010 |
| `simulatability(model)` | structural など | Eq | 下表の S0〜S10 をまとめた `SimulatabilityReport` | 予定 |
| `executable(model, backend)` | dae_shape | LRU | 実行形式 | 予定。S011 は salsa の外の `GlobeDb::compiled_model(model)`（`check` と同じ文書で Rumoca の `Arc<Dae>` を返す）を `globe-mode-exec` に渡す（[ADR-0013](adr/0013-exec-backend.md)） |

- **`Checker`**（`globe-mode-frontend`）は salsa の外の値。MSL などのライブラリを読んだ Rumoca の `Session` を `Arc<Mutex<_>>` で持ち、`GlobeDb::with_libraries(paths)` で作る（[ADR-0005](adr/0005-lazy-query-db.md) の結果）。
  - 文書は、本文が変わったものだけ差し替え、無くなったものは取り除く。文書を変えると Rumoca は解決済みの状態を捨てるが、parse の結果とモデルごとのキャッシュは残る。
  - panic で Mutex が毒されたら、ライブラリを読んだ直後の写しに戻す。`reset()` でモデルごとのキャッシュを捨てられる。
- `GlobeDb::check_model(model)` は、`check`（S0〜S5）、`structural`（S6）、`index_report`（S7）、`init_report`（S8）、`loop_report`（S9）、`preflight_report`（S10）をまとめ、診断の位置を `shape_map` で元の本文に戻す。S6 は S0〜S5 を通ったときだけ、S7 は S6 が構造特異でない（regular）ときだけ、S8 は S0〜S7 に Error が無いときだけ、S9 は S0〜S8 に Error が無く S7 の結果があるときだけ、S10 は S0〜S9 に Error が無いときだけ行う。
- `GlobeDb::stages(model)`（S280、`globe stages`、facade `Workspace::stages`）は `check` の flat・DAE の数と `dae_shape`・`index_report`・`blt`・`loop_report` を `analyze_stages`（`globe-mode-analysis::stages`）で段ごとの要約 `StagesReport` にまとめる。新しい解析・salsa クエリは足していない。
- `GlobeDb::blt(model)`（S256、`globe blt`）は `dae_shape` と `index_report` から `analyze_blt` で全ブロック（大きさ 1 も含む）を名前つきで返す。マッチングと強連結成分は S9（`analyze_loops`）と同じ `solve` を共有し、新しい salsa クエリは足していない。
- `deps_closure` で絞ると、閉包の違うモデルへ初めて切り替えたときに Rumoca が MSL ごと解決し直す（約 1.5〜1.8 s）。使わないファイルの編集の再検査は 0.2 ms になる。S010 から `Checker` は文書の和集合を持つ（渡されなかった文書も Session に残し、本文が変わった・消えた・名前のぶつかる文書だけを取り除く）ので、一度検査したモデルへ編集なしで戻るときは約 2.1 s から約 49 ms になった。計測とトレードオフは [ADR-0005](adr/0005-lazy-query-db.md) の結果にある。
- Rumoca の AST は salsa に載せない。`outline` が、そのファイルを毎回 parse する。

シミュレーションの実行は salsa の外のジョブにする。結果は (executable, settings) のハッシュでキャッシュする。

**`assert_simulatable`** は simulate と export の前に必ず走る。

- 段階の順に検査し、Error が出た段階で止める。その段階の指摘は全件出す。
- `--force` を付けない限り、Error があれば実行を拒否する。

| 段階 | 検査 | 主なコード |
| --- | --- | --- |
| S0 | 構文 | GM-E0xx |
| S1 | 名前解決、`uses` の版の不一致 | GM-E1xx / W1xx |
| S2 | 型と次元。単位の不一致は警告 | GM-E2xx / W2xx |
| S3 | instantiate: partial なトップクラス、redeclare されていない replaceable | GM-E3xx |
| S4 | connector のバランス（MLS 9.3）、非互換な接続、未接続（警告）、トップレベルの input（情報。FMU の入力になる） | GM-E4xx / W4xx / I4xx |
| S5 | 方程式数と変数数。コンポーネントごとのローカルバランス（MLS 4.7）で、どのコンポーネントが原因かを示す | GM-E5xx |
| S6 | 構造特異: `x` と `der(x)` を 1 つの列にまとめた二部グラフ（方程式 × 未知数）に完全マッチングがあるか。Pantelides 法が失敗するのと同じ条件。無ければ粗い Dulmage–Mendelsohn 分解で、過剰な方程式と不足している未知数を span 付きで示す（S005） | GM-E6001 |
| S7 | インデックス: Pantelides 法で、構造インデックスの見込み（方程式の微分の最大回数 + 1）、微分する方程式と回数、状態選択の候補、動的な状態の数を出す。情報にとどめ、実行は止めない（S007、[ADR-0009](adr/0009-structural-index-and-init.md)）。S6 が構造特異でないときだけ | GM-I7001（インデックス 2 以上）/ GM-I7002（状態選択が要る）/ GM-E7001（打ち切り） |
| S8 | 初期化: 初期条件の数と属性で判定する。要る数 = 動的な状態（S7）+ 離散変数 + `fixed = false` で束縛の無いパラメータ、与えた数 = 初期方程式 + `fixed = true` の状態・離散・代数変数（S007、[ADR-0009](adr/0009-structural-index-and-init.md)）。S009 から、初期化系（DAE とその微分 + 初期方程式 + `fixed = true`）をマッチングして、冗長な初期条件（過剰な部分）と初期条件の無い未知数（不足している部分）を名指しする（[ADR-0011](adr/0011-init-system-matching.md)。数だけの判定は不足 − 冗長の差しか分からない） | GM-E8001（過剰。冗長な初期条件が拘束と重ならず、離散変数も含まないときだけ）/ GM-W8001（不足）/ GM-W8002（start の無い状態）/ GM-W8003（値の無いパラメータ）/ GM-W8004（過剰の見込み。冗長な初期条件が拘束と重なる（整合する値なら冗長なだけ）か、離散変数を含むため確定できない） |
| S9 | 代数ループ: BLT に分けたときの大きさ 2 以上のブロック。非線形のループの反復変数（貪欲な tearing で選ぶ。start 値のある代数・出力を優先）に start 値が無いと警告。インデックス 2 以上は Pantelides 法の最高階の系で数える見込み。線形・非線形は `DaeStructure::nonlinear`（フロントエンドが式木から広めに判定）。Error は出さない（S010、[ADR-0012](adr/0012-loops-and-preflight.md)） | GM-I9001（ループがある）/ GM-W9001（start 値の無い反復変数） |
| S10 | プリフライト: S010 は静的な部分（パラメータと start 値を Rumoca の評価器で評価、experiment annotation の生の値。[ADR-0012](adr/0012-loops-and-preflight.md)）。S011 で数値の部分を実行の直前に足した: start 値で評価して t0 で代数変数と導関数が有限か（初期化で変わりうるので警告）、ソルバの名前（[ADR-0013](adr/0013-exec-backend.md)）。初期化のヤコビ行列の階数は、Rumoca に公開の API が無いので後回し | GM-E10001（パラメータが有限にならない）/ GM-E10002（assert）/ GM-E10003（start 値が有限にならない）/ GM-E10004（experiment が妥当でない）/ GM-W10001（experiment が疑わしい）/ GM-I10001（experiment が無い）/ GM-I10002（静的に評価できないパラメータ）/ GM-W10002（t0 で有限にならない、S011）/ GM-E10005（ソルバが使えない、S011）/ GM-I10003（ソルバの別名、S011）/ GM-E10006（パラメータの上書きが使えない、S012）/ GM-W10003（許容誤差を下限 1e-10 に上げた、S012）/ GM-I10004（固定刻みは許容誤差を使わない、S012）/ GM-W10004（初期化系をもう一度解くと値が変わる、S018。[ADR-0020](adr/0020-init-resettle-check.md)） |
| 実行 | S0〜S10 の後のシミュレーション（`Stage::Run`、S011）。検査段階ではないが、失敗を同じ診断の形で返す（[ADR-0013](adr/0013-exec-backend.md)） | GM-E11001（初期化）/ GM-E11002（積分）/ GM-E11003（イベントの反復）/ GM-E11004（assert）/ GM-E11005（時間切れ）/ GM-E11006（結果に NaN・inf）/ GM-I11001（terminate）/ GM-W11001（実行が止まらない警告。warning レベルの assert）/ GM-I11002（`auto` で BDF が失敗したので dopri45 で回し直した、S012）/ GM-I11004（呼び手が `CancelToken` で止めた、S123）/ GM-U0004（実行系が未対応）/ GM-U0005（実行系の内部エラー）/ GM-U0006（自前のフロントエンド `native` が未対応、S305） |

- **「コンパイラが未対応」は GM-Uxxx として分ける**。対象は stream / expandable / overconstrained connector、state machine、operator record など。「モデルの誤り」と混同させないため。
  - 振り分けは [ADR-0007](adr/0007-unsupported-classification.md)。Rumoca のコードで決まるもの（`GM-U0001` 未対応、`GM-U0002` 内部エラー）と、既知の制約の一覧（`src/Modelica/msl-known-unsupported.txt`）に当たったもの（`GM-U0003`）。
  - severity は Error のまま（`--force` 無しでは実行しない）。CLI は `unsupported[GM-U…]` と表示する。
- 結果は `SimulatabilityReport{verdict, stages[], stats}` として返す。出力先は LSP の診断、CLI（ariadne 風）、protocol の JSON、グラフのハイライト。
- S5 の正しさは `omc checkModel()` の方程式数・変数数と照合して確かめる。S008 で omc 1.27.1 と照合し、判定のある MSL の例題 382 本すべてで「合う / 合わない」が一致した（[ADR-0010](adr/0010-omc-comparison.md)、[omc-compare.md](omc-compare.md)）。S6 と S8 の過剰も `translateModel` の文言と 99.7% 一致。omc は照合にだけ使い、検査の判定には使わない。

### 3.3 ソルバ

```rust
trait HybridSystem {
    fn dims(&self) -> Dims;                                      // n_x, n_roots, 形式: Ode | MassMatrix | ImplicitDae
    fn rhs(&mut self, t: f64, x: &[f64], dx: &mut [f64]) -> Eval;
    fn residual(&mut self, t: f64, x: &[f64], dx: &[f64], r: &mut [f64]) -> Eval; // 任意
    fn jacobian(&mut self, t: f64, x: &[f64], j: &mut dyn JacSink) -> Eval;      // 任意。無ければ着色差分
    fn roots(&mut self, t: f64, x: &[f64], g: &mut [f64]) -> Eval;
    fn next_time_event(&self) -> Option<f64>;
    fn event_update(&mut self, t: f64, x: &mut [f64]) -> EventOutcome;
}

trait Integrator {
    fn caps(&self) -> Caps;  // implicit, adaptive, dae, native_roots, dense, wasm
    fn init(&mut self, s: &mut dyn HybridSystem, t0: f64, x0: &[f64], o: &SolverOptions) -> Result<()>;
    fn step(&mut self, s: &mut dyn HybridSystem, t_stop: f64) -> Result<Step>; // Advanced | Root | Reached
    fn dense(&self, t: f64, x: &mut [f64]) -> Result<()>;
    fn reset(&mut self, t: f64, x: &[f64]) -> Result<()>;
}
```

- ハイブリッドループは `globe-mode-sim` の driver が持つ。担当は時間イベント、根探索（ソルバ自身の機能か、密出力と Illinois 法）、イベント反復、リセット。
- **Modelica のモデルと FMI-ME の FMU は同じ driver を使う**（目標）。ただし Phase A（S011〜）の Modelica のモデルは、Rumoca の実行系の driver で回す。Rumoca のモデルを外の driver から回す公開の API が無いため（[ADR-0013](adr/0013-exec-backend.md)）。上の trait と自前の driver は FMU の Import（P5）と Track B で作り、Modelica のモデルをどう載せるかは P5 の前に決める。
- S011 で使えるソルバは `bdf`（diffsol の BDF。Rumoca が数値の修正を当てた 0.13.2）と `dopri45`（Rumoca の Dormand–Prince 5(4)）と `auto`。名前の登録表は `globe-mode-sim::solvers`。
- S012 で 6 つを足し、使えるソルバは 9 つになった（`esdirk34`・`trbdf2`・`tsit45`・`euler`・`heun`・`rk4`）。自前の積分器は Rumoca の FMI ME 風の host に差す数値積分のプラグイン（`MeIntegratorBackend`）で、ハイブリッドの driver は Rumoca の host のまま（[ADR-0014](adr/0014-session-route-wasm.md)）。ネイティブの `bdf`・`dopri45`・`auto` は S011 の型付きの道、wasm32 はすべて session の道で回す。
- `auto` は BDF が積分に失敗した（`GM-E11002`）、サンプラが食い違った、歩が丸めの幅より進まないときに、まず esdirk34（`GM-I11003`、S064）、それも時間切れ以外で止まれば dopri45 で回し直す（`GM-I11002`、S012。[ADR-0028](adr/0028-auto-esdirk34-fallback.md)。回し直しには予算の残りだけを渡し、残りが無ければ時間切れで返す。S344、[ADR-0041](adr/0041-auto-remaining-budget.md)）。方向微分が作れない失敗（`GM-U0004`）では、組み立て・初期化でも積分の途中でも切り替えない（S013。RK に切り替えると誤った結果になる例があった。[ADR-0015](adr/0015-auto-and-reference-tolerance.md)）。
- SDIRK（`esdirk34`・`trbdf2`）は diffsol の Newton 法の失敗の上限（既定 50。積分全体で累積して数える。BDF は 1 歩の中で数える）を外して回す（S021）。切り替えの多い回路で 50 回をすぐ使い切って止まったため。刻みの下限が暴走を止める。SDIRK のヤコビ行列は、diffsol が渡す点（段の未知数の位置に状態を渡すので `phi + c·y`、状態の約 1.4 倍の点）ではなく、刻みの始めの受理した状態で取る（S022。ツェナーのような指数の式では遠い点のヤコビ行列で Newton 法と誤差の見積もりが潰れ、誤った軌道を黙って受理したため）。RK の最初の刻み（始めと各イベントの後の再開）は diffsol の見積もりが刻みの下限の 10 倍を下回れば 10 倍に持ち上げる（S023。状態がほぼ 0 で導関数が大きい再開で見積もりが 2e-16 になり、1 歩も試さずに止まったため）。陽的 RK（`tsit45`・`dopri45`）は硬い回路（サイリスタ・ダイオード）では最初の刻みで状態が発散し、Rumoca の host が代数の射影の発散を復帰不能の失敗として止める（S021。[research/msl-sim-failures.md](research/msl-sim-failures.md) の「S021 で直したもの」）。
- S027 で `esdirk23`・`esdirk45`・`sdirk34hw` を足した（使えるソルバは 14 になった）。diffsol の `Tableau::new` に自前の係数表を渡して SDIRK の方法に差す（`globe-mode-sim::sdirk`、プラグインは `esdirk34`・`trbdf2` と同じ）。diffsol の SDIRK は係数表に、下三角・対角が同じ γ・最後の行が `b`（stiffly accurate）・最後の `c` が 1 を厳密な等号で求めるので、`b` は `a` の最後の行から取る。刻みの間の補間は、係数（beta）が無ければ 3 次の Hermite 補間になり、最初の段が `f(t0, y0)` の ESDIRK（`esdirk23`・`esdirk45`）だけで正しい。最初の段が陰的な `sdirk34hw` では最初の端の傾きが違うので Hermite を使えず（`BouncingBall` の h(2) が 0.157 と誤った）、Hairer–Wanner の 3 次の補間の係数を渡す。係数は次数の条件を木ごとに数値で確かめるテストで検査する（主解、埋め込み、補間）。`esdirk45` の補間は Hermite のままなので、出力の点の精度は 3 次（刻みの端は 5 次）。出典（確認日 2026-10-29）: `esdirk23` は Jørgensen・Kristensen・Thomsen, "A family of ESDIRK integration methods" §3.2（<https://arxiv.org/abs/1803.01613>）。`esdirk45` は OrdinaryDiffEq.jl の `ESDIRK547L2SA2Tableau`（<https://github.com/SciML/OrdinaryDiffEq.jl/blob/master/lib/OrdinaryDiffEqSDIRK/src/sdirk_tableaus.jl>、MIT）の有理数で、元の論文は Kennedy・Carpenter, Applied Numerical Mathematics 146 (2019) 221–244【論文本体は未確認】。同ファイルの `c4 = 49//453` は第 4 行の和（49/353）と合わないので 49/353 とした。NASA/TM-2016-219173（<https://ntrs.nasa.gov/citations/20160005923>）の Table 25 は別の版（c6 = 26/25 > 1）で使わない。`sdirk34hw` は Hairer–Wanner II の SDIRK4（γ = 1/4。係数は同ファイルの `Hairer4Tableau` で照合した。【書籍の表は未確認】）。
- S028 で `dopri853` を足した（使えるソルバは 15 になった）。DOP853（Hairer・Nørsett・Wanner、8 次の主解と 5 次の埋め込み）の係数表を diffsol の `explicit_rk_solver` に渡す（`globe-mode-sim::sdirk` の `explicit_tableau`、プラグインは `tsit45` と同じ）。diffsol の陽的 RK は係数表に、厳密な下三角・最後の行が `b`（FSAL）・最初の `c` が 0・最後の `c` が 1 を求める。DOP853 の 12 段では最後の行が `b` でないので、`dop853.f` が補間と FSAL に使う 13 段目（`c = 1`、行 = `b`、`b13 = 0`）を足した 13 段とし、`f(t0 + h, y1)` は次の刻みの最初の段に使われるので刻みあたりの `f` は 12 回のまま。**刻み幅の制御は `dop853.f` と違う**: diffsol の誤差は `Σ d_i h k_i` の 1 本なので、`d` には 5 次の埋め込みの見積もり（`er1..er12`）だけを使い、Hairer が混ぜる 3 次の見積もり（`err5² / sqrt(err5² + 0.01 err3²)`）は使えない。そのため刻みは 5 次の埋め込みで決まり（diffsol の次数は 5）、主解は 8 次なので実際の誤差は許容誤差よりかなり小さく、結果は `dop853.f` と一致しない（Decay の終点の誤差は `tsit45` 7e-10 に対し 1.5e-12）。刻みの間の補間は Hairer の 7 次の連続の拡張（追加の 3 段）が diffsol の `beta` で表せないので付けず、3 次の Hermite 補間（端の傾きは最初の段と FSAL の最後の段で正しい）。出力の点の精度は 3 次になる。係数は次数の条件を根つき木 1+1+2+4+9+20+48+115 本（8 次まで）で数値的に確かめるテストで検査する（主解は 8 次ちょうど、埋め込みは 5 次ちょうど）。出典（確認日 2026-10-29）: SciPy の `scipy/integrate/_ivp/dop853_coefficients.py`（BSD-3-Clause。Hairer の `dop853.f` <http://www.unige.ch/~hairer/software.html> から起こしたもの。<https://raw.githubusercontent.com/scipy/scipy/main/scipy/integrate/_ivp/dop853_coefficients.py>）の `C`・`A`・`E5` を桁を変えずに写した。【`dop853.f` 本体は未確認】。
- S029 で `cerk23`・`cerk34`・`cerk45` を足した（使えるソルバは 18 になった）。Owren・Zennaro の連続の陽的 RK 3(2)・4(3)・5(4)（4・6・8 段、どれも FSAL）の係数表を、`dopri853` と同じく diffsol の `explicit_rk_solver` に渡す。連続の拡張（刻みの間の補間の多項式）は diffsol の `beta`（`beta[段][θ¹..θᵖ]`、S027 の `sdirk34hw` と同じ並び）に渡すので、刻みの間も主解と同じ 3・4・5 次になる（Hermite ではない）。diffsol の `order` は埋め込みの次数（2・3・4。diffsol は低い方の次数で刻みを決める）。係数は主解・埋め込み・補間（θ のべきごと）の次数条件を根つき木で確かめるテストで検査する。出典（確認日 2026-10-29）: OrdinaryDiffEq.jl の `OwrenZen3`・`OwrenZen4`・`OwrenZen5`（MIT。<https://github.com/SciML/OrdinaryDiffEq.jl/blob/45ff46afe9919acf32e9af8058705073e0995503/lib/OrdinaryDiffEqLowOrderRK/src/low_order_rk_tableaus.jl> と同じディレクトリの `interpolants.jl`）の有理数の版をスクリプトで写した。元の論文は Owren・Zennaro, SIAM J. Sci. Stat. Comput. 13 (1992) 1488–1501【論文本体は未確認】。
- S030 で `radau5` を足した（使えるソルバは 19 になった）。Radau IIA（3 段、5 次、stiffly accurate）を自前で書いた（`globe-mode-sim::radau` が Rumoca に依存しない数値部、`globe-mode-exec` の `plugins/radau.rs` が `MeIntegratorBackend` に包む。イベント・時刻の上限・終点の導関数の使い回しは `plugins/fixed.rs` と同じ）。係数は `c = ((4−√6)/10, (4+√6)/10, 1)` と配置法の閉じた式で、条件 B(5)・C(3)・D(1) を試験で確かめる。段の方程式は簡略 Newton 法で解く（ヤコビ行列は歩の始めに方向微分から密に 1 回作り、3n×3n の行列を 1 回 LU 分解して反復で使い回す）。誤差は 3 次の埋め込み `ŷ₁ = y₀ + h(γ₀f₀ + Σb̂ᵢfᵢ)`（`γ₀` は `A` の実の固有値 0.2749）との差を `(I − hγ₀J)⁻¹` で均したもので、係数 `dd = (−(13+7√6)/3, (−13+7√6)/3, −1/3)` は自分で導き、y' = t^m（m ≤ 2）で見積もりが 0 になることを試験で確かめる。刻み幅は `h·0.9·err^(−1/4)`（[0.2, 8] に制限）。**Hairer の `radau5.f` とは違う**: 複素変換による分解（実 1 本と複素 1 本の n×n）、歩をまたいだヤコビ行列と LU の使い回し、最初の歩と棄却の直後の見積もりの直し（`f(y₀ + err)`）を省いた（`shortcut:` に書いた。状態の数が多いと遅い）。刻みの間は 3 次の Hermite 補間。出典は E. Hairer, G. Wanner『Solving Ordinary Differential Equations II』2nd ed.（Springer, 1996）の §IV.5・§IV.8 の考え方【書籍の本文は未確認】。`radau5.f` は読んでいない。
- S031 で `qss` を足した（使えるソルバは 20 になった）。量子化状態法 QSS2 を自前で書いた（`globe-mode-sim::qss` が Rumoca に依存しない数値部、`plugins/qss.rs` が `MeIntegratorBackend` に包む）。状態の軌道は 2 次、量子化した状態は 1 次の多項式で、`|x_i − q_i|` が量子 `ΔQ_i = max(atol_i, rtol·|x_i|)` に達した時刻に状態 `i` を再量子化する。1 回の `advance` が 1 つの事象で、刻みの間は多項式そのもの（補間の誤差が無い）。2 次の項は `q` の軌道に沿った `f` の前進差分（事象 1 回につき `f` 2 回）。誤差は `ΔQ` に比例し、事象の数は `ΔQ^(−1/2)` で増える（試験で 1.00・−0.50）。**本来の QSS と違う**: 状態ごとの依存を持たないので事象のたびに `f` 全体を呼び全状態を更新する（状態が多いと遅い）。硬い系に弱く（LIQSS は入れていない）、歩の数の上限は持たずに壁時計の上限（`GM-E11005`）で止まる。出典は E. Kofman, S. Junco（Trans. SCS 18(3), 2001）と F. Cellier, E. Kofman『Continuous System Simulation』（Springer, 2006）の手法の説明【本文は未確認】。qss-solver・PowerDEVS・OpenModelica のコードは読んでいない。
- S032 で `cvode` を足した（feature `sundials` を立てたビルドだけ。使えるソルバは 21 になる）。SUNDIALS 7.1.1 の CVODE を `sundials-sys` 0.6.2（同梱のソースを cmake で静的にビルド。feature は `cvode`・`build_libraries`・`static_libraries` だけ）で呼び、`plugins/cvode.rs` が `MeIntegratorBackend` に包む。1 回の `advance` が CVODE の内部の 1 歩（`CV_ONE_STEP`）で、ホストの上限は `CVodeSetStopTime` で渡す。刻みの間は `CVodeGetDky` の密な出力（歩の次数 q の多項式）。導関数がホストに断られた試行は右辺の関数が正の値を返して CVODE に刻みを縮めさせる（`has_failed` は負の値）。事象・リセットの後は `CVodeReInit` で次数 1 から始め直す。**制限**: 線形ソルバは密な行列だけ（ヤコビ行列は CVODE の差分商。部品の方向微分も疎な構造も使わない）。CVODE の根探索は使わない。`unsafe_code` は workspace が `forbid` だが、`globe-mode-exec` だけ `deny` にして `cvode.rs` で許す。feature を立てないビルド（既定・wasm・CI）は cmake も C も要らず、`--solver cvode` は従来どおり `GM-E10005`。`ida` は未実装のまま。
- S034 で `ida` を同じ feature `sundials` に足した（そのビルドで使えるソルバは 22 になる。sundials-sys の feature に `ida` を加えた）。ホストが渡すのは ODE x' = f(t, x) なので、IDA には陰的な残差 F(t, y, y') = y' − f(t, y) として渡す（全成分が微分変数）。`IDACalcIC` は呼ばず、y'0 = f(t0, y0) を導関数 1 回で求める（始め直すたびも同じ）。1 回の `advance` が `IDASolve` の 1 歩（`IDA_ONE_STEP`、上限は `IDASetStopTime`）、刻みの間は `IDAGetDky`。事象・リセットの後は `IDAReInit`。`plugins/ida.rs` は `cvode.rs` と同じ作りで、unsafe はこの 2 ファイルだけ。**制限**: cvode と同じ（密な線形ソルバ、差分商のヤコビ行列、根探索なし）に加え、IDA の本領の陰的な DAE（代数変数）は使わない。
- 固定刻み（`euler`・`heun`・`rk4`、S026 から陰的な `impeuler`・`trapezoid`）の刻み幅は `--step`（既定は出力の間隔）。格子は t0 + k·h で、イベントの後も同じ格子に戻る。許容誤差は使わない（`GM-I10004`）。
- 代数ループは faer の LU を使った減衰 Newton 法で解く。feature `sundials` を有効にしたときは KINSOL を使う。

| GlobeMode ID | OpenModelica | Dymola | 実装 | ライセンス | wasm |
| --- | --- | --- | --- | --- | --- |
| `bdf`（既定。S011。別名 `dassl`・`lsodar`） | dassl† | Dassl†、Lsodar† | diffsol BDF（Rumoca の実行系経由。wasm32 は Rumoca の BDF のプラグイン、S012） | MIT | ○（S012 に Node で確認） |
| `cvode`（S032。feature `sundials`） | cvode | Cvode | SUNDIALS 7.1.1 の CVODE（BDF、可変次数 1〜5・可変刻み）を `sundials-sys` 経由で `MeIntegratorBackend` に包む（`plugins/cvode.rs`。unsafe の FFI はこの 1 ファイルだけ）。密な線形ソルバと CVODE の差分商のヤコビ行列。根探索は使わず、事象はホストが受け持つ。feature を立てないビルドでは未実装（`GM-E10005`） | BSD-3 | × |
| `ida`（S034。feature `sundials`） | ida | — | SUNDIALS 7.1.1 の IDA（可変係数の BDF、可変次数 1〜5・可変刻み）に残差 y' − f(t, y) を渡して `MeIntegratorBackend` に包む（`plugins/ida.rs`）。密な線形ソルバと差分商のヤコビ行列。`IDACalcIC` と根探索は使わない。feature を立てないビルドでは未実装（`GM-E10005`） | BSD-3 | × |
| `esdirk34`、`trbdf2`（S012） | gbode（esdirk） | Esdirk34a | diffsol SDIRK（自前のプラグイン。Rumoca の `me_integrator.rs` を写して改変） | MIT（diffsol）/ Apache-2.0（写したプラグイン） | ○ |
| `esdirk23`、`esdirk45`、`sdirk34hw`（S027） | gbode | Esdirk23a/45a、Sdirk34hw | diffsol SDIRK に自前の係数表（`globe-mode-sim::sdirk`）を差す。`esdirk23` は 3 段 2(3) 次（Jørgensen ら 2018）で、TR-BDF2 と同じ方法（刻みの端の値は `trbdf2` と一致し、補間だけが違う）、`esdirk45` は 7 段 5(4) 次（Kennedy–Carpenter 2019 の ESDIRK5(4)7L[2]SA2）、`sdirk34hw` は 5 段 4(3) 次（Hairer–Wanner の SDIRK4、補間は 3 次）。出典は下の注 | MIT（diffsol）/ 自前（係数表） | ○ |
| `tsit45`（S012） | — | — | diffsol の Tsitouras 5(4)（自前のプラグイン） | MIT / Apache-2.0 | ○ |
| `dopri45`（S011。別名 `rk45`・`dopri5`） | gbode（dopri45） | Dopri45 | Phase A は Rumoca の Dormand–Prince 5(4)（`rumoca-solver-rk45`） | Apache-2.0 | ○ |
| `dopri853`（S028） | — | Dopri853 | diffsol の陽的 RK に自前の係数表（`globe-mode-sim::sdirk`）を差す。13 段（FSAL）8 次、埋め込みは 5 次だけで刻み幅の制御は `dop853.f` と違う、補間は Hermite。出典は上の注（S028） | MIT（diffsol）/ 自前（係数表） | ○（未確認。wasm:compare で確かめる） |
| `auto`（S011。S012 から BDF が失敗したら dopri45 で回し直す。S064 から esdirk34 を先に試す） | — | — | BDF で始め、積分の失敗とサンプラの食い違い・歩が進まない失敗で esdirk34、それも止まれば dopri45（S013 から方向微分が作れないときは切り替えない。Rumoca の選び方とはここがずれる。[ADR-0015](adr/0015-auto-and-reference-tolerance.md)） | Apache-2.0 | ○ |
| `euler`、`heun`、`rk4`（S012） | 同名、rungekutta | Euler、Rkfix2/3/4 | 自前の固定刻み（係数と Hermite 補間は `globe-mode-sim::integrators`） | 自前 | ○ |
| `impeuler`、`trapezoid`（S026） | 同名 | — | 自前の固定刻みの θ 法（1 歩ごとに Newton 法。ヤコビ行列は部品の方向微分から密に作る。`globe-mode-sim::integrators`、`plugins/fixed.rs`） | 自前 | ○ |
| `radau5`（S030） | gbode（radau） | Radau IIa | 自前の Radau IIA 3 段 5 次（`globe-mode-sim::radau`、`plugins/radau.rs`）。簡略 Newton 法で 3n×3n の密な LU、誤差は 3 次の埋め込み、補間は Hermite。russell_ode は GPL の UMFPACK をリンクするので**使わない** | 自前 | ○ |
| `cerk23`、`cerk34`、`cerk45`（S029） | — | Cerk23/34/45 | diffsol の陽的 RK に自前の係数表（`globe-mode-sim::sdirk`）を差す。Owren–Zennaro の 3(2)・4(3)・5(4)（FSAL）、補間は主解と同じ次数の多項式（`beta`）。出典は上の注（S029） | MIT（diffsol）/ 自前（係数表） | ○ |
| `qss`（S031） | qss | — | 自前の QSS2（`globe-mode-sim::qss`、`plugins/qss.rs`）。事象ごとに `f` 全体を呼ぶ（依存の構造を持たない）。硬い系に弱い（LIQSS なし） | 自前 | ○ |

† は別名。指定すると「dassl → bdf（同等の手法で、結果は一致しない）」と表示する（`GM-I10003`）。OpenModelica の `ida` は GlobeMode でも `ida`（SUNDIALS の行）で、feature `sundials` を入れるまでは「まだ実装していない」（`GM-E10005`、代わりに `bdf`）になる（S011）。「未実装」と書いた行は、登録表に名前だけあって `GM-E10005` になる（S012 の時点）。

KLU（LGPL）は同梱しない。

### 3.4 FMI 2.0 / 3.0

#### Import（S204: 自前の C ABI（`libloading`）と `roxmltree` の上に作る。`fmi` 0.8 は入れず自前で作る（S206 の決定）。[ADR-0026](adr/0026-fmi-import-placement.md)）

| 種類 | 実装 |
| --- | --- |
| ME（2.0 / 3.0） | S205: `FmuMe`（trait）と `run_me`。積分器は `globe-mode-fmi-import` の中の RK4 / Dormand–Prince 5(4) で、Rumoca を引く `globe-mode-sim` には依存しない。`HybridSystem` へのアダプタ（全ソルバを使う）は別の薄い層で後から（[ADR-0026](adr/0026-fmi-import-placement.md) の (l)） |
| CS（2.0 / 3.0） | `CoSimUnit{do_step, get/set, get/set_state, early_return}` |
| SE（3.0） | `ScheduledUnit{activate_model_partition}` と、優先度付きのクロックスケジューラ |

マスターアルゴリズムは次の順で作る。

1. 固定刻みの Jacobi / Gauss–Seidel から始める（**S249: Jacobi・Real だけの最小版**。[ADR-0026](adr/0026-fmi-import-placement.md) の (q)。**S259: Gauss–Seidel〔結線の順〕・`start`・Int32/Boolean の接続**、(s)）。実行順は `ModelStructure` の direct feedthrough から決め、代数ループは不動点反復で解く。
2. 次に可変刻みに進む。`canGetAndSetFMUState` があるときはロールバックする。FMI 3 のイベントモード、early return、SE にも対応する。
3. 系の構成は SSP か `.gmsys`（JSON）で与える。

ブラウザでの制約: ネイティブの FMU バイナリはデスクトップと Android でしか読めない。ブラウザでは `modelDescription.xml` の閲覧と、wasm バイナリ付きの FMU の実行に限る。

#### Export

| 段階 | 方法 | 対応 |
| --- | --- | --- |
| P5a（早い経路。**S094 で着手**、[ADR-0031](adr/0031-fmi-export-p5a-first.md)） | Rumoca の `fmi2` / `fmi3` テンプレートでソース FMU を作り、`cc` か `zig cc` で各 target 向けにビルドする。S094: frontend の `fmi_export` が Rumoca の `fmi2` を描き、`globe-mode-fmi` の feature `export` が FMU にする（`globe fmu export`、`--build` は linux64 だけ） | FMI 2.0 の ME / CS（事象・外部関数・表・入力の種は無し）。生成物は Rumoca のテンプレート（Apache-2.0）の文面を含む。表示の要否は【未確認】 |
| P5b（自前のランタイム） | `globe-mode-fmu`（S095 は Decay を固定した FMI 2.0 ME、S099 から resources の Modelica を compile して exec の `ModelInstance` で回す。[ADR-0032](adr/0032-p5b-own-runtime.md)。BSD-2 の FMI ヘッダの上に作る）。IR を埋め込んで解釈実行するか、Rumoca の `rust-ode` テンプレートでコンパイルする | FMI 2 の ME / CS、FMI 3 の ME / CS / SE。解釈実行ならコンパイラが要らないので、ブラウザや Android からも出力できる。S251: SE は周期 Clock 1 つ・パーティション 1 つ（`--kind se`、`fmi3ActivateModelPartition` が CS の `do_step` を回す） |

- `ModelStructure` は BLT の incidence から作る。
- CS の FMU は自前のソルバで刻む。
- `fmi-export` は FMI 3 だけを Export できる代替手段として扱う。FMI 2 の Export は自前で作る。

#### FMI の検証

- Reference-FMUs（BSD-2）を FMI 2 と 3 の両方で動かし、参照 CSV と照合する。モデルは BouncingBall、Dahlquist、VanDerPol、Stair、Feedthrough、Resource、Clocks。
- Export した FMU は、次をすべて通す。
  - `fmpy.validate_fmu`
  - FMPy と fmusim でのシミュレーション
  - FMU Compliance Checker（FMI 2 のみ）
- 往復（Export → Import）の結果が、直接シミュレーションした結果のファネルに収まることを確かめる。
- OMSimulator は別プロセスでのみ使う。

### 3.5 connect のネットワークグラフ

S004 で最初の版を作った（`globe-mode-graph`、`globe graph`）。辺の種類は、コネクタのクラスから次のように決める。

| 種類 | 判定 | 例（`src/Modelica/GlobeModeValidation`） |
| --- | --- | --- |
| `flow` | コネクタに flow の変数がある（potential と flow） | 電気のピン（Real の v と flow Real の i） |
| `stream` | コネクタに stream の変数がある | Medium を持つ流体ポート |
| `real` / `integer` / `boolean` / `string` | コネクタが組み込みの型を継承している（`connector RealInput = input Real`） | Real・Boolean の信号 |
| `other` / `unresolved` | potential だけ / 索引に無い型 | — |

- **データ**: `connect_graph(path, depth)` が graphology 形式の JSON（nodes / edges / attributes）と、編集ごとの差分を返す。
  - ノードはコンポーネントとコネクタ。エッジは connect 文と、継承や包含の関係。
  - ノードの色は connector の種類（電気、並進、熱、信号など）で決め、大きさは次数で決める。
- **描画**: sigma.js（WebGL）と ForceAtlas2 で描く。ForceAtlas2 は Worker で回し、反復回数に上限を設ける。
  - 1万ノードを超えたら cosmos.gl に切り替える。
  - CLI では Rust の ForceAtlas2 で SVG を出力する。
- **操作**: 階層の展開と折り畳み（depth）、検索、近傍のハイライト。
  - 検査で見つかった問題（S4〜S6）をグラフ上に色で示す。

## 4. ターゲットごとの実行方法

| ターゲット | 計算 | UI | 配布物 |
| --- | --- | --- | --- |
| Desktop（Debian 系 / Windows 11 / macOS） | `globe` の CLI を Tauri の sidecar にし、stdio の JSON-RPC（`globe lsp` の枠）で話す。UI のプロセスでは計算しない（[ADR-0023](adr/0023-desktop-and-web-process-layout.md)）。MSL は同梱せず、初回に app data dir へ取得して `--library` で渡す（[ADR-0030](adr/0030-desktop-msl-placement.md)） | Svelte 5（TauriBackend） | .deb、.msi、.dmg（macOS は署名・公証なし、S160）。.AppImage は作っていない |
| Android（7 以降。検証は API 34） | sidecar は使えないので、ブラウザと同じく Web Worker の wasm で計算する（S092、[ADR-0023](adr/0023-desktop-and-web-process-layout.md) の「S092」。Rust を mobile の lib に直接 link するのは P6 の持ち越し）。cranelift は無効 | Svelte 5（WorkerBackend） | .apk（`android.yml`、署名なしの debug） |
| ブラウザ | **閲覧者の端末の Web Worker で wasm を実行**。サーバーでは計算しない。既定はシングルスレッドの stable ビルド | Svelte 5（WorkerBackend） | 静的サイト（CSP は `connect-src 'self'`） |
| CLI | ネイティブ | — | `globe` |
| marimo | anywidget で wasm を読む。代替は PyO3 の wheel | ノートブック | wheel と ESM |
| Streamlit | PyO3 の wheel | ダッシュボード | wheel |

Svelte の UI は `Backend` インターフェースだけに依存する。実装は TauriBackend と WorkerBackend の2つ。

## 5. 言語 API

| 言語 | 経路 | 置き場所 |
| --- | --- | --- |
| Rust | facade crate `globe-mode` | `src/Rust/mod/globe-mode` |
| Python | `globe-mode-py`（PyO3）→ パッケージ `globe_mode` | `src/Python/mod` |
| Julia | `globe-mode-c` を ccall で呼ぶ（S075 は `globe_mode.jl` 1 本）。今後 BinaryBuilder の JLL で配る | `src/Julia` |
| Zig | `globe-mode-c` の手書きのヘッダを `addTranslateC` で読む（S075） | `src/Zig` |
| Elixir | `globe-mode-nif`（Rustler）を `:erlang.load_nif` で読む（S082 は `GlobeMode` 1 本、JSON は Elixir 1.18 の標準 `JSON`）。今後 rustler_precompiled で配る | `src/Elixir` |
| Gleam | Erlang target は `@external` で `globe_mode_nif` を呼ぶ（S087 の `src/Gleam/globe_mode`。`.so` は `src/globe_mode_nif.erl` が `GLOBE_MODE_NIF` から `erlang:load_nif`、結果は JSON の文字列のまま）。今後 JS target は `globe-mode-wasm` を呼ぶ | `src/Gleam` |

**進捗と中断**: facade の `SimulateHandle`（進捗のコールバックと `CancelToken`）を各口に写す。進捗は段と積分の時刻 t（100 ms に 1 回まで）、止めたら途中の列と `GM-I11004`（[ADR-0033](adr/0033-progress-and-cancel.md)、Accepted。S121 で設計、S123〜S136 で各口。LSP は `$/progress` と `$/cancelRequest`）。

**共通の参照シナリオ**: 全言語で同じ手順を通す。open → check → graph → simulate（bdf）→ 結果を取得 → FMU を出力。P7 の完了条件はこれが6言語で通ること。

## 6. UI の比較実験（P7）

- 本線は Tauri 2 と Svelte 5。
- Leptos 版と Dioxus 版は `src/Rust/apps/experimental/` に、機能を絞って作る（エディタ、検査パネル、グラフ）。Leptos 版（S153）は別の workspace で、facade `globe-mode` を同じ wasm にリンクする（UI と計算が 1 つの wasm。メインスレッドが止まるのは試験版だけの例外。[ADR-0035](adr/0035-experimental-ui-leptos.md)）。Dioxus 版（S155）は同じ作りで、`dx` を使わず `cargo build` → `wasm-bindgen`（[ADR-0036](adr/0036-experimental-ui-dioxus.md)）。
- 同じ測定ハーネスで比べ、結果を `doc/bench/ui.md` に書く。
  - 測定項目: 起動時間、RSS / PSS、CPU、フレーム時間、バンドルサイズ
  - 環境: Linux、Windows、macOS、Android。ブラウザ版の 3 UI は Linux・Windows・macOS を手動の `ui-bench.yml` で、Desktop は `desktop.yml`（Linux・Windows・macOS。macOS は署名なし、S160）で測る
  - 測り方は [ADR-0034](adr/0034-ui-bench-method.md)（Accepted。S125。S156・S160 で 3 OS に広げた）。最初は起動から操作可能まで・Decay・MSL と ChuaCircuit・RSS・バンドルの 5 つを、`GM-SMOKE` の行の時刻で測る。CPU・フレーム時間・PSS は持ち越し

## 7. 検証の基盤

| 対象 | 方法 |
| --- | --- |
| フロントエンド | MSL 4.1.0 の例題でファネルを数え、Rumoca の値と比べる（Track B では native と rumoca の差分）。例題 20 本で Rumoca の CLI と突き合わせる（`cargo xtask msl-compare`、S003） |
| MSL の全例題 | `cargo xtask msl-funnel`（`mise run msl:funnel`、S005。報告は [msl-funnel.md](msl-funnel.md)、S007 から置き場を固定）。Rumoca と同じ名前の規則で選んだ 566 本に S0〜S8 / OK / GM-U の判定を出し、Rumoca の基準値と並べる。S7 の構造インデックスの分布と、S8 の合う・過剰・不足の本数も数える（S007）。検査器は 1 つ（MSL を一度だけ読む）で、モデルごとに `catch_unwind` で囲み panic を数える。時間がかかるので CI には入れない |
| 検査 | S5 を `omc checkModel()` と、S6・S8 を `omc translateModel()` の文言と照合する（別プロセス。`cargo xtask omc-compare`、S008、[ADR-0010](adr/0010-omc-comparison.md)。報告は [omc-compare.md](omc-compare.md)） |
| シミュレーション | `cargo xtask msl-sim`（`mise run msl:sim`、S011）: `msl:funnel` で OK の例題を別プロセスのワーカーで実行し、MSL 4.1.0 の参照結果（MAP-LIB、ブランチ v4.1.0、`cargo xtask fetch-msl-ref` で `data/msl-ref/` に取得）と矩形の管（csv-compare の既定、許容差 0.002）で比べる。報告は [msl-sim.md](msl-sim.md)（[ADR-0013](adr/0013-exec-backend.md)）。S012 から既定のソルバは `auto`、時間切れ（`GM-E11005`）だけ予算 180 s で回し直し（S015 から外から止めたものも。lowering の段は別の上限 150 s、[ADR-0017](adr/0017-lowering-limit-and-hard-timeout-retry.md)）、前回の `target/msl-sim.json` との差と、既知の外れの一覧（`src/Modelica/msl-sim-known-deviations.txt`）を報告に書く。時間がかかるので CI には入れない |
| wasm | `mise run wasm:build`（release の wasm32-unknown-unknown を、lto・opt-level s などの環境変数でビルドし、`wasm-bindgen --target nodejs` と、S036 から `--target web` で糊を作る）、`mise run wasm:web`（S036。Web Worker で Decay を回し、panic の後の作り直しと再生を Node の `worker_threads` と Playwright の Chromium で確かめる）、`mise run wasm:node`（Node で `Simulation.Decay` を bdf・dopri45・auto で回す。`data/msl` があれば MSL の `ChuaCircuit` も、panic の文言も確かめる）、`mise run wasm:compare`（`Simulation.*` を実装のある 9 つのソルバで wasm とネイティブの `globe simulate` の両方で回し、診断のコードと結果の CSV を突き合わせる）。S012、[ADR-0014](adr/0014-session-route-wasm.md) |
| FMI | Reference-FMUs、FMPy、fmusim、fmuCheck、往復 |
| ライセンス | cargo-deny、`pnpm licenses`、cargo-about、CycloneDX SBOM |
| CI | 差分だけを検査し、依存・ツール・CI の定義の変更や大きな変更のときだけ全体を検査する（[ADR-0006](adr/0006-incremental-ci.md)）。S012 からジョブ `wasm-node`（exec・sim・db・frontend・wasm とその依存を変えたとき。`mise run wasm:build` のあと Node で Decay を回し、wasm の大きさを Step Summary に書く）。wasm32 の `cargo check` に exec と wasm を足した |
| コードレビュー | Claude Code が主。副次的に、Windows 側の LM Studio のローカルモデルにも差分を読ませる（スキル `/local-review`、[ADR-0008](adr/0008-local-llm-reviewer.md)）。指摘は Claude が確かめて採否を決める |
| 性能 | P2: 空白だけの編集の再検査が 50 ms 未満（S005: S0〜S6 の再検査で中央値 0.01 ms。S007: MSL を使うモデルで、使わないファイルを編集した後の再検査が中央値 0.19 ms）。P4: 5k ノードのグラフが 30 fps 以上 |
