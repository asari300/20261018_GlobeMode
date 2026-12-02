//! GlobeMode の LSP サーバ（S038）。stdio の JSON-RPC を自前で回し、型だけ `lsp-types` を使う。
//!
//! 機能: 診断（`publishDiagnostics`、検査 S0〜S10 と lint）、`documentSymbol`（アウトライン）、
//! `hover`（クラスの種類）、`formatting`（S053、`globe-mode-fmt`）、`completion`（S053、[`completion`]）。
//! `definition`・`references`（S132、[`definition`]）、`foldingRange`（S220、[`folding`]）、`inlayHint`（S352、[`inlay`]。関数の呼び出しの位置引数の名前）、
//! `prepareCallHierarchy`・`callHierarchy/incomingCalls`・`callHierarchy/outgoingCalls`（S354、[`call_hierarchy`]。`function` だけ）。同期は Full で、要求は 1 本のスレッドで順に処理する
//! （S136: 入力の読みは別のスレッド。`$/cancelRequest` で `globe/simulate`・`globe/simulateColumns` を止め、
//! params に `workDoneToken` があれば `$/progress` で進捗を出す。ADR-0033）。
//!
//! 独自の要求（S049、ADR-0023。Desktop の UI が sidecar の `globe lsp` に同じ接続で頼む）:
//!
//! | 要求 | params | result |
//! | --- | --- | --- |
//! | `globe/check` | `{model, frontend?}`（S349: `"rumoca"` か `"native"`。無ければ `globe-mode.toml` の `[check] frontend`、それも無ければ Rumoca。知らない名前は -32602） | `CheckResponse` の JSON |
//! | `globe/simulate` | `{request}`（`SimulateRequest` の JSON。S214: `max_wall_seconds` が無ければ 180 s の予算を置く） | `SimulateResponse` の JSON |
//! | `globe/simulateColumns` | `{request}` | `{response, layout, columns}`（S076。wasm の `simulate_columns` と同じ形。`response` に CSV は無く、`layout` は `ColumnsLayout`（`names`・`points`・既定で描く `defaults`。S190）、`columns[i]` は列 `i` の数の配列で、有限でない値は null） |
//! | `globe/simulateMany` | `{request}`（`SimulateManyRequest` の JSON。S322: 複数のソルバで回し、`compare` があれば比べる。進捗の report に `solver`・`index`・`count` が付く。`$/cancelRequest` は全部に効く） | `{response, columns}`（`response` は `SimulateManyResponse`。`columns[i]` は `response.runs[i]` の `{layout, columns}` で、回せなかった実行は null） |
//! | `globe/graph` | `{model, depth}` | graphology の JSON（`ConnectGraph::to_graphology`） |
//! | `globe/format` | `{text, indent?, insertOrigin?, blankAroundSections?, formatHtml?}` | 整形後の本文（S053。壊れていれば -32000。S214: `globe-mode.toml` があれば indent は設定が勝つ。無いときだけ params の indent） |
//! | `globe/lint` | `{text}` | `[{rule, line, column, message}]`（S053） |
//! | `globe/libraryTree` | `{prefix}`（空ならトップレベル） | `[{name, path, kind, description, file, hasChildren}]`（S127。直下の子だけ。wasm の `library_tree` と同じ形） |
//! | `globe/definition` | `{file, line, character}`（開いている文書。行は 0 始まり、列は UTF-16） | `{file, text, range}` か null（S138。`textDocument/definition` と同じ解決で、定義のあるファイルの本文も返す。wasm の `definition` と同じ形） |
//! | `globe/hover` | `{file, line, character}`（`globe/definition` と同じ） | `{contents, range}` か null（S149。名前の宣言の 1 行（クラスは見出し、部品は `;` まで。説明文字列を含む）と、カーソルの名前の Range。wasm の `hover` と同じ形） |
//! | `globe/references` | `{file, line, character}`（`globe/definition` と同じ） | LSP の `Location`（`{uri, range}`）の配列（S161。カーソルの名前と字句が同じ位置。S166: クラス名の上なら、定義ジャンプと同じ解決で同じクラスに行き着く識別子（宣言・`end`・型・`extends`・`import`）。**S368: 開いている文書（`didOpen` した名前）の全部に届く**。部品は継承した先と `b.x` も（S235）。クラス名は、ライブラリ（`-L`）で同じクラスに行き着く識別子も `library: true` で足す〔見るだけ〕。import の別名はその文書の中だけ。wasm の `references` と同じ形） |
//! | `globe/models` | `{file}` | 文字列の配列（S170。文書の model・block・class の修飾名。partial は除く。package の中まで入り、`within` は頭に付く。構文が壊れていれば空。wasm の `models` と同じ形） |
//! | `globe/rename` | `{file, line, character, newName}` | LSP の `WorkspaceEdit`（`{changes: {uri: [{range, newText}]}}`。S368 から。それまでは 1 文書の TextEdit の配列）（S161。部品と、S166 からこの文書で定義したクラス。**S368: 開いている文書の全部に届く**〔クラスは同じクラスに行き着くほかの文書の識別子、部品は継承した先と `b.x`。S235〕。ライブラリのファイル・開いていない `.mo` は変えない。部品でもクラスでもない・別のファイルのクラス・ライブラリで宣言した部品・識別子でない・予約語・同じ階層に既にある名前は -32803 に理由。`textDocument/rename` は同じ計算の WorkspaceEdit（S198: クラスのリネームは、最上位のクラスがファイル名 `M.mo`・`package.mo` に対応しているときも断る。`prepareRename` も同じ。S230: `textDocument/references` は開いていない `.mo`（根の下。隠しフォルダは除く）とライブラリ（`-L`）にも届き、`textDocument/rename` は開いているほかの文書と根の下の開いていない `.mo` を `changes` に入れる〔ライブラリは変えず `window/showMessage` で「ライブラリの N 箇所は変えない」。識別子はあるのに同じクラスと解決できなかった根の下のファイルがあれば、そのファイルを挙げて断る〕。UI の `globe/references`・`globe/rename` は開いている文書（メモリ上）とライブラリの参照の表示だけで、ディスクの根の下は見ない。開いていない文書への `globe/rename`・`textDocument/rename` は -32803、`globe/references` は空の配列）、`textDocument/prepareRename` はカーソルの識別子の Range か同じ理由） |
//! | `globe/solvers` | なし | ソルバの登録表（`[{name, status, description, instead?}]`。S142。wasm の `solvers` と同じ） |
//! | `globe/readResults` | `{path}`（`.mat` は MAT v4、それ以外は CSV） | `{layout, columns, parameters}`（S222。`globe/simulateColumns` の `layout`・`columns` と同じ形。`parameters` は MAT の `data_1` の `[{name, value, unit?, description?}]`で、CSV は空。S236。`defaults` は先頭の 3 本。読めなければ -32000） |
//! | `globe/fmuInfo` | `{path}`（`.fmu`） | `FmuInfo` の JSON に `warning`（実行の前に見せる警告。S229。`globe fmu info` と同じ情報。ネイティブコードは実行しない。読めなければ -32000。feature `fmu-import`） |
//! | `globe/fmuRun` | `{path, request?, workDoneToken?}`（`request` は `FmuRunRequest`: `kind`（`"cs"`/`"me"`）・`start_time`・`stop_time`・`step`・`outputs`・`set`・`timeout`・`memory_limit_mib`） | `{layout, columns, me}`（S229。`globe/readResults` と同じ `layout`・`columns` に、ME だけ事象の要約 `me`。**FMU のネイティブコードを別プロセス（自分と同じ実行ファイルの `fmu __worker`）で実行する**。`$/progress` は `{kind: "report", stage: "integration", time}`、`$/cancelRequest` でワーカーを kill して -32800。失敗は -32000。feature `fmu-import`） |
//! | `globe/cosim` | `{path, stopTime?, step?, workDoneToken?}`（`.ssp` か spec の `.json`。`stopTime`・`step` は SSP の既定と JSON の値を上書きする） | `{layout, columns}`（S277。`globe fmu cosim` と同じ。列は `<FMU の名前>.<変数名>`。FMU のネイティブコードを別プロセスで実行する。進捗・中断は `globe/fmuRun` と同じ。読めない・回せないなら -32000。feature `fmu-import`） |
//! | `globe/exportFmu` | `{model, fmiVersion?, outDir, runtime?, runtimeLib?}`（既定は FMI 2・`runtime` は `"p5a"`。`build` はしない） | `{path}`（S144。`outDir/<名前>.fmu` と展開した `outDir/<名前>/` を書く。S239 から `runtime: "p5b"` は自前の実行時の共有ライブラリ入りの `<名前>-p5b-fmi<版>.fmu`〔`runtimeLib` か cargo。この版に P5b が無い wasm では -32000〕。`runtime` が p5a・p5b 以外なら -32602。DAE まで変換できなければ -32000） |
//! | `globe/tunableParameters` | `{model}` | `ParametersResponse` の JSON（S150。上書きできるパラメータの一覧。wasm の `tunable_parameters` と同じ。DAE まで変換できなければ -32000） |
//! | `globe/linearize` | `{model, time?, parameters?}`（`parameters` は名前 → 数の上書き） | `globe linearize --json` と同じ JSON `{model, time, x, u, y, x0, u0, y0, A, B, C, D}`（S260。状態・入力・出力の名前と行列。DAE まで変換できない・線形化できなければ -32000） |
//! | `globe/parameters` | `{model}` | `ModelParametersResponse` の JSON `{model, parameters: [{name, type, dims?, default?, value?, literals?, enum_type?, unit?, description?, min?, max?, fixed?}]}`（S248。パラメータ宣言の一覧。名前は `comp.k` の形で、既定値は宣言の修飾を反映する。`value` は数の既定値〔Boolean は 0/1、Enumeration は 1 始まりの ordinal〕。wasm の `parameters` と同じ。DAE まで変換できなければ -32000） |
//! | `globe/anim3d` | `{model, names}`（`names` は結果の列の名前。`time` を含む） | `{model, bodies, skipped}`（S395。MultiBody の `Visualizers.Advanced.Shape` の一覧。`bodies[i]` は `name`・`shapeType`〔束縛から引く。引けなければ空〕と、`names` の位置で表した列の番号 `r`・`rShape`・`lengthDirection`・`widthDirection`・`color`〔各 3 つ〕・`size`〔長さ・幅・高さ〕・`t`〔3×3〕。上限 256、超えた数は `skipped`。DAE まで変換できなければ -32000。wasm の `anim3d` と同じ） |
//! | `globe/blt` | `{model}` | `BltReport` の JSON `{reduced, blocks: [{size, algebraic_loop, nonlinear, variables, equations}], skipped?}`（S262。方程式の BLT 分解を解く順のブロックで。`globe blt --json` と同じ。検査が通らなければ -32000。wasm の `blt` と同じ） |
//! | `globe/stages` | `{model}` | `StagesReport` の JSON `{flat?, dae?, index, blt, tearing}`（S282。変換の段ごとの要約。`globe stages --json` と同じ。検査が通らなければ -32000。wasm の `stages` と同じ） |
//! | `globe/completion` | `{file, line, character}`（`globe/definition` と同じ） | LSP の `CompletionList` `{isIncomplete, items}`（S171。`textDocument/completion` と同じ計算。予約語、文書の名前、点つきの名前の途中はクラスの子か部品の型の部品名。最大 200 件で、200 件に達したら `isIncomplete: true`（S198。打ちかけの語で絞ってから切る）。文字列・コメントの中は空。wasm の `completion` は `items` と同じ配列だけを返す） |
//! | `globe/librarySearch` | `{query}`（名前の部分一致。大文字小文字を区別しない。`.` を含めると完全修飾名） | 同じ形の項目の配列（S167。最大 50 件、近い順。ファイルの中の入れ子のクラスも出る） |
//! | `globe/librarySource` | `{path}`（完全修飾名） | `{file, text, range}`（S127。そのクラスを定義するライブラリのファイル。S186 から `range` はそのクラスの宣言の範囲（LSP の Range。引けなければ無い）。無ければ -32000） |
//! | `globe/documentation` | `{class?, file?, line?, character?}`（`class` は完全修飾名。空なら開いている文書 `file` の行・列にあるいちばん内側のクラス） | `{class, info, revisions}` か null（S232。クラスの `annotation(Documentation(…))` の生の HTML。エスケープは戻してある。文書のクラスを先に、無ければライブラリのクラスから。クラスが引けなければ null。wasm の `documentation` と同じ形） |
//! | `globe/icon` | `globe/documentation` と同じ | `{class, extent: [x1, y1, x2, y2], shapes: […]}` か null（S244。クラスの `annotation(Icon(…))` を形のデータにしたもの。`extends` の基底クラスのアイコンを 1 段だけ先に重ねる。図形は `kind`（rect・ellipse・line・polygon・text・bitmap）、`origin`・`rotation`・`extent`・`points`・`line`・`fill`（`[r,g,b]` か null）・`thickness`・`dash`・`radius`・`text`・`fontSize`・`align`・`arrows`・`arrowSize`。座標は Modelica のまま〔y は上向き〕。描くのは UI。wasm の `icon` と同じ形） |
//! | `globe/movePart` | `{file, class, part, dx, dy}` | LSP の TextEdit の配列 `[{range, newText}]` か null（S250。図の部品 `part` を Diagram の座標で (dx, dy) だけ動かす編集。`Placement(transformation(origin = {x, y}))` の `{x, y}` を書き換え、`origin` が無ければ `transformation(` の直後に足す。`file` は開いている文書、`class` は完全修飾名。Placement が無い・`origin` が数でないなど動かせなければ null。ファイルは書き換えない〔UI がエディタに適用する〕。wasm の `move_part` と同じ） |
//! | `globe/addConnect` | `{file, class, from, to, points}` | LSP の TextEdit の配列 `[{range, newText}]` か null（S261。図で引いた結線を足す編集。クラスの最後の `equation` 節の末尾（クラスの `annotation` の前）に `connect(from, to) annotation(Line(points = {{x, y}, …}, color = {0, 0, 255}));` を足し、`equation` が無ければクラスの `annotation`（無ければ `end`）の前に節ごと足す。`from`・`to` は `part.connector`、`points` は図の座標〔空なら線の `annotation` を付けない〕。端が不正・クラスが無ければ null。型の互換は見ない〔検査が後で誤りを出す〕。ファイルは書き換えない。wasm の `add_connect` と同じ） |
//! | `globe/moveWaypoint` | `{file, class, from, to, index, dx, dy}` | LSP の TextEdit の配列か null（S299。`connect(from, to)`〔逆の並びも同じ〕の `Line(points = {…})` の途中の点 `index`〔0 始まり。最初と最後は部品のコネクタに付くので動かせず null〕を Diagram の座標で (dx, dy) だけ動かす。`points` が無い・結線が無い・座標が不正〔有限で 1e6 以下でない〕なら null。wasm の `move_waypoint` と同じ） |
//! | `globe/addWaypoint` | `{file, class, from, to, index, x, y, ends}` | LSP の TextEdit の配列か null（S299。`connect(from, to)` の線に途中の点 `{x, y}` を足す。`points` があれば `index`〔1 以上、点の数未満〕の点の前に挿す。無ければ `ends`〔`[[x1, y1], [x2, y2]]`。UI はコネクタの位置〕と `{x, y}` の 3 点で `Line(points = …)` を作る〔`Line(` の直後・`annotation(` の直後・末尾の `annotation(Line(…, color = {0, 0, 255}))` のどれか〕。`ends` が無ければ null。wasm の `add_waypoint` と同じ） |
//! | `globe/addPart` | `{file, class, type, x, y}` | LSP の TextEdit の配列 `[{range, newText}]` か null（S265。ライブラリの木から図へドロップした部品を足す編集。クラスの最後の public の宣言の後〔無ければ最初の節の前〕に `<type> <名前> annotation(Placement(transformation(origin = {x, y}, extent = {{-10, -10}, {10, 10}})));` を足す。名前は型の最後の部分の頭を小文字にし、重なれば `1`・`2`… を付ける。`x`・`y` は図の座標で 2 単位に吸着。`type` が package・function・record・type と分かる〔ライブラリで引けて種類が読める〕・名前でない・クラスが無ければ null。ファイルは書き換えない。wasm の `add_part` と同じ） |
//! | `globe/deletePart` | `{file, class, part}` | LSP の TextEdit の配列 `[{range, newText}]` か null（S281。図の部品 `part` の宣言と、その部品につながる `connect(...)` の方程式〔端の最初の名前が `part`。`if` の中は数えない〕をまとめて消す編集。複数で重ならない。ほかの文が無い行は字下げと改行ごと消し、あれば要素だけを消す。宣言が `A a, b;` のように複数の名前を持つ・Placement が無い・クラスや部品が無ければ null。ファイルは書き換えない。wasm の `delete_part` と同じ） |
//! | `globe/deleteConnect` | `{file, class, from, to}` | LSP の TextEdit の配列か null（S281。`connect(from, to)`〔`globe/diagram` の `connections` の `from`・`to`。逆の並びも同じ。添字を含めて比べ、`b[1].p` と `b[2].p` は別の結線〔S283〕〕の方程式を、同じ行の後ろのコメントごと消す編集。同じ端のものが複数あれば全部。無ければ null。wasm の `delete_connect` と同じ） |
//! | `globe/setModifier` | `{file, class, modifiers: [{part, name, value}]}` | LSP の TextEdit の配列 `[{range, newText}]`（S294。図の部品 `part` の宣言の修飾 `(name = value)` を足す・書き換える。`value` が空なら外す。複数を順に当てて 1 つの編集〔最初と最後の本文の差〕にする。何も変わらなければ空の配列。ファイルは書かない）。断る理由〔クラス・部品が無い、入れ子の名前 `a.b`、`each`・`final` つきの引数、壊れた式〕は -32803 に理由 |
//! | `globe/diagram` | `globe/documentation` と同じ | `{class, extent, parts, connections, shapes}` か null（S245。クラスの部品〔`Placement(transformation)` のある宣言〕と `connect`、`Diagram(graphics)` を形のデータにしたもの。部品は `name`・`class`〔書いてある型〕・`line`〔宣言の行、0 始まり〕・`transform`〔アイコンの座標から Diagram の座標への `[a,b,c,d,e,f]`〕・`bbox`・`shapes`〔部品のクラスの Icon の図形。引けなければ空〕・`connectors`〔S261。`[{name, pos}]`、部品のクラスと `extends` の 2 段までの、`Placement` を持つ宣言〔型が connector でないと分かるものは除く〕の位置。図の座標〕、`connections` は `from`・`to`・`line`〔`Line(points)` か中心どうしを結ぶ図形〕。`globe/icon` と同じ図形の形。wasm の `diagram` と同じ） |
//!
//! 設定ファイル（S130。S313 で `[check] frontend = "native"` を足した。診断を自前の段で出す）: `initialize` の `rootUri`（無ければ `rootPath`）から上へたどって最初の `globe-mode.toml` を
//! 読み、lint の診断と `textDocument/formatting` に使う（`workspace/didChangeConfiguration` と `workspace/didChangeWatchedFiles`〔VS Code の拡張が `globe-mode.toml` の変更で送る〕で読み直す）。
//! `globe/format`・`globe/lint` も設定ファイルを土台にする（S143）。`globe/format` の params は設定に重ねる（indent は
//! 設定ファイルがあれば設定が勝ち、無いときだけ params。S214）。設定ファイルが無ければ wasm と同じく params と既定で決まる。
//!
//! params が読めなければ -32602、モデルが無いなど計算の失敗は -32000（`message` に理由）。
//! facade（`globe-mode`）の `Workspace` だけを呼び、新しい計算は入れない。

pub mod call_hierarchy;
pub mod completion;
pub mod definition;
pub mod diagram;
pub mod documentation;
pub mod folding;
pub mod icon;
pub mod inlay;
pub mod tolerant;

use std::collections::{HashMap, VecDeque};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::thread;

use globe_mode::db::normalize_path;
use globe_mode::{
    CancelToken, Diagnostic, ManyHandle, Progress, SimulateHandle, SimulateManyRequest,
    SimulateRequest, Simulated, Workspace,
};
use globe_mode_core::{Severity, TextRange};
use globe_mode_ir::{ClassKind, ClassOutline};
use lsp_types::{
    DiagnosticSeverity, DocumentSymbol, Hover, HoverContents, MarkupContent, MarkupKind,
    NumberOrString, Position, Range, SymbolKind, Uri,
};
use serde_json::{Value, json};

/// `globe/simulate` の既定の時間の予算（秒。S214）。`msl-sim` の予算と同じ。要求の `max_wall_seconds` が優先する。
const DEFAULT_MAX_WALL_SECONDS: f64 = 180.0;

/// 1 つのクライアントとの会話の状態。
#[derive(Debug)]
pub struct Server {
    ws: Workspace,
    /// 開いているファイルの本文（キーは URI の文字列）。位置の換算に使う
    texts: HashMap<String, String>,
    libraries: Vec<PathBuf>,
    /// `libraries` の絶対パス（#173。根の下かの判定と、ディスクを読む参照・リネームが使う。木と `Workspace` は渡された名前のまま）
    abs_libraries: Vec<PathBuf>,
    /// ライブラリの木（S127。最初の `globe/libraryTree` で全ファイルの見出しを読んで作る）
    tree: Option<globe_mode_fmt::LibraryTree>,
    /// ライブラリの名前解決の木（S279。補完の `a.` が書きかけの文書で引くとき、最初に 1 回だけ作る。`tree` と同じく起動後のライブラリのディスクでの更新は見ない。開いているファイルの編集・閉じでは捨てる。#107）
    lib: Option<globe_mode_resolve::Library>,
    /// 編集で `lib` を捨てさせたライブラリのファイル（そのファイルの inlayHint は `lib` を作り直さない。打鍵のたびに読み直さないため）
    lib_dropped: Option<String>,
    /// ワークスペースの根（`initialize` の `rootUri`）
    root: Option<PathBuf>,
    /// 根の `globe-mode.toml`（S130）。無ければ None
    config: Option<globe_mode_fmt::LintOptions>,
    /// 定義ジャンプで読んだライブラリのファイルのアウトラインだけを持つ（S132。検査には使わない）
    scratch: Workspace,
    /// `scratch` に読んだライブラリのファイルの更新時刻（S198。ディスクで変わったら次の要求で読み直す）
    scratch_mtime: HashMap<String, Option<std::time::SystemTime>>,
    /// 最後に出した診断（URI → 診断）。ほかの文書の編集で診断が変わったものだけを出し直すための比べる相手（#64）
    published: HashMap<String, Vec<lsp_types::Diagnostic>>,
}

impl Server {
    /// `libraries` を一度だけ読む（読めなければ S1 の診断）。
    pub fn new(libraries: &[PathBuf]) -> Result<Self, Vec<Diagnostic>> {
        Ok(Server {
            ws: Workspace::with_libraries(libraries)?,
            texts: HashMap::new(),
            libraries: libraries.to_vec(),
            abs_libraries: libraries
                .iter()
                .map(|l| std::path::absolute(l).unwrap_or_else(|_| l.clone()))
                .collect(),
            tree: None,
            lib: None,
            lib_dropped: None,
            root: None,
            config: None,
            scratch: Workspace::new(),
            scratch_mtime: HashMap::new(),
            published: HashMap::new(),
        })
    }

    /// 整形の indent。設定ファイルがあればその値（`base`）、無いときだけ要求の値（S214）。
    fn indent(&self, requested: Option<u64>, base: usize) -> usize {
        match (&self.config, requested) {
            (None, Some(n)) => n as usize,
            _ => base,
        }
    }

    fn tree(&mut self) -> &globe_mode_fmt::LibraryTree {
        self.tree.get_or_insert_with(|| {
            let mut files = Vec::new();
            for lib in &self.libraries {
                collect_mo(lib, &mut files);
            }
            // 名前は Workspace::with_libraries がライブラリのファイルに付けるのと同じ（display）。開くと同じ文書を差し替える
            let texts: Vec<(String, String)> = files
                .iter()
                .filter_map(|p| Some((p.display().to_string(), std::fs::read_to_string(p).ok()?)))
                .collect();
            globe_mode_fmt::LibraryTree::new(texts.iter().map(|(f, t)| (f.as_str(), t.as_str())))
        })
    }

    /// `uri` 以外の開いている文書（S166。クラス名の参照を、ほかの文書にも探す）。
    fn others(&self, uri: &str) -> Vec<(String, String)> {
        self.texts
            .iter()
            .filter(|(u, _)| u.as_str() != uri)
            .map(|(u, t)| (u.clone(), t.clone()))
            .collect()
    }

    /// ライブラリの木と開いている文書で名前を引く道具を作って `f` を回す（S166。参照・リネームが使う）。
    fn with_resolver<T>(&mut self, f: impl FnOnce(&mut definition::Resolver) -> T) -> T {
        let mtime = |p: &str| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        // ディスクで更新時刻が変わったライブラリのファイルは scratch から除く（読み直される）
        let stale: Vec<String> = self
            .scratch
            .files()
            .filter(|p| self.scratch_mtime.get(*p).is_some_and(|t| *t != mtime(p)))
            .map(str::to_string)
            .collect();
        for p in &stale {
            self.scratch.remove_file(p);
            self.scratch_mtime.remove(p);
        }
        self.tree();
        let tree = self.tree.as_ref().expect("tree() で作った");
        let open = &self.texts;
        let out = f(&mut definition::Resolver {
            ws: &self.ws,
            tree,
            scratch: &mut self.scratch,
            overlay: None,
            lib: Some(&mut self.lib),
            read: &|p| {
                let key = same_path_key(p);
                open.iter()
                    .find(|(u, _)| same_path_key(&uri_path(u)) == key)
                    .map(|(_, t)| t.clone())
                    .or_else(|| std::fs::read_to_string(p).ok())
            },
        });
        for p in self.scratch.files() {
            self.scratch_mtime
                .entry(p.to_string())
                .or_insert_with(|| mtime(p));
        }
        out
    }

    /// 根から上へたどって `globe-mode.toml` を読み直す（S130）。誤りは `window/showMessage` で知らせ、既定で続ける。
    fn load_config(&mut self) -> Vec<Value> {
        let found = self
            .root
            .as_deref()
            .map(globe_mode_fmt::LintOptions::find)
            .transpose()
            .map(Option::flatten);
        match found {
            Ok(c) => {
                self.config = c;
                vec![]
            }
            Err(e) => {
                self.config = None;
                vec![json!({"jsonrpc": "2.0", "method": "window/showMessage",
                    "params": {"type": 1, "message": format!("globe-mode.toml: {e}")}})]
            }
        }
    }

    /// 受けたメッセージ 1 つに対して、送り返すメッセージ（応答と通知）を返す。
    pub fn handle(&mut self, msg: Value) -> Vec<Value> {
        let mut notes = Vec::new();
        let replies = self.handle_with(msg, None, &mut |m| notes.push(m));
        notes.extend(replies);
        notes
    }

    /// [`Server::handle`] と同じだが、実行の要求は `cancel` で止められ、進捗（`$/progress`）は返り値を待たずに
    /// `notify` へ渡す（S136、ADR-0033）。
    pub fn handle_with(
        &mut self,
        msg: Value,
        cancel: Option<CancelToken>,
        notify: &mut dyn FnMut(Value),
    ) -> Vec<Value> {
        let id = msg.get("id").cloned();
        let params = &msg["params"];
        let uri = params["textDocument"]["uri"]
            .as_str()
            .unwrap_or("")
            .to_string();
        match msg["method"].as_str().unwrap_or("") {
            "initialize" => {
                self.root = params["rootUri"]
                    .as_str()
                    .map(uri_path)
                    .or_else(|| params["rootPath"].as_str().map(str::to_string))
                    .map(PathBuf::from);
                let mut out = reply(
                    id,
                    json!({
                        // 1 = Full
                        "capabilities": {"textDocumentSync": 1, "documentSymbolProvider": true, "hoverProvider": true,
                            "documentFormattingProvider": true, "completionProvider": {"triggerCharacters": ["."]},
                            "definitionProvider": true, "referencesProvider": true, "foldingRangeProvider": true, "inlayHintProvider": true, "callHierarchyProvider": true,
                            "renameProvider": {"prepareProvider": true}},
                        "serverInfo": {"name": "globe-mode", "version": env!("CARGO_PKG_VERSION")},
                    }),
                );
                out.extend(self.load_config());
                out
            }
            // S130: 設定ファイルを読み直し、開いている文書の診断を出し直す
            // VS Code の拡張は globe-mode.toml の変更を didChangeWatchedFiles で送る
            "workspace/didChangeConfiguration" | "workspace/didChangeWatchedFiles" => {
                let mut out = self.load_config();
                let open: Vec<_> = self.texts.clone().into_iter().collect();
                for (uri, text) in open {
                    out.extend(self.update(uri, text));
                }
                out
            }
            "shutdown" => reply(id, Value::Null),
            "textDocument/didOpen" => {
                let text = params["textDocument"]["text"].as_str().unwrap_or("");
                let mut out = self.update(uri.clone(), text.to_string());
                out.extend(self.republish_others(&uri));
                out
            }
            "textDocument/didChange" => {
                // Full 同期: 最後の変更が本文全体。`text` の無い通知は無視する（文書を空にしない。S384）
                let Some(text) = params["contentChanges"]
                    .as_array()
                    .and_then(|a| a.last())
                    .and_then(|c| c["text"].as_str())
                else {
                    return vec![];
                };
                let mut out = self.update(uri.clone(), text.to_string());
                out.extend(self.republish_others(&uri));
                out
            }
            "textDocument/didClose" => {
                self.texts.remove(&uri);
                self.published.remove(&uri);
                self.drop_lib_for(&uri_path(&uri));
                self.ws.remove_file(&uri_path(&uri));
                let mut out = vec![publish(&uri, &[])];
                out.extend(self.republish_others(&uri));
                out
            }
            // S276: 構文が壊れてアウトラインが引けなければ、寛容な CST（globe-mode-syntax）のアウトラインで代える
            "textDocument/documentSymbol" => {
                let symbols = self.texts.get(&uri).map(|text| {
                    let classes = self.outline_or_tolerant(&uri, text);
                    classes.iter().map(|c| symbol(c, text)).collect::<Vec<_>>()
                });
                reply(id, json!(symbols))
            }
            // S220: 範囲は行だけ。S276: アウトラインが引けなくても、クラスと節は CST から出す
            "textDocument/foldingRange" => {
                let ranges = self.texts.get(&uri).map(|text| {
                    folding::folding_ranges(text, Some(&self.outline_or_tolerant(&uri, text)))
                });
                reply(id, json!(ranges))
            }
            // S352: 関数の呼び出しの位置引数の名前。範囲の内側だけ（自前の構文と名前解決。書きかけの文書でも出る）
            // 編集中のライブラリのファイルでは、捨てた `lib` を作り直さず空（ヒントは飾りで、打鍵のたびの全体の読み直しに見合わない。ほかの文書の要求は作り直す）
            "textDocument/inlayHint"
                if self.lib.is_none()
                    && self.lib_dropped.as_deref() == Some(same_path_key(&uri_path(&uri)).as_str()) =>
            {
                reply(id, json!([]))
            }
            "textDocument/inlayHint" => {
                let hints = self.texts.get(&uri).cloned().map(|text| {
                    let at = |k: &str| offset(&text, lsp_position(&params["range"][k]));
                    let (from, to, path) = (at("start"), at("end"), uri_path(&uri));
                    self.with_resolver(|r| inlay::inlay_hints(r, &path, &text, from, to))
                });
                reply(id, json!(hints))
            }
            // S354: call hierarchy（`function` だけ）。`item` の `selectionRange`（関数の名前）から引き直すので状態は持たない。
            // 呼び元は開いた文書・根の下の `.mo`・ライブラリ（`references` と同じ範囲）、呼び先は自前の名前解決
            m @ ("textDocument/prepareCallHierarchy" | "callHierarchy/incomingCalls" | "callHierarchy/outgoingCalls") => {
                let (uri, pos) = if m.starts_with("textDocument/") {
                    (uri.clone(), &params["position"])
                } else {
                    (params["item"]["uri"].as_str().unwrap_or("").to_string(), &params["item"]["selectionRange"]["start"])
                };
                let (path, pos) = (uri_path(&uri), lsp_position(pos));
                let (root, libs) = (self.root.clone(), self.abs_libraries.clone());
                let docs: Vec<(String, String)> = self.texts.iter().map(|(u, b)| (u.clone(), b.clone())).collect();
                let found = self.with_resolver(|r| {
                    let text = (r.read)(&path)?;
                    let at = offset(&text, pos);
                    match m {
                        "textDocument/prepareCallHierarchy" => call_hierarchy::prepare(r, &uri, &path, &text, at).map(|i| json!([i])),
                        "callHierarchy/incomingCalls" => call_hierarchy::incoming(r, root.as_deref(), &libs, &docs, &path, &text, at),
                        _ => call_hierarchy::outgoing(r, &uri, &path, &text, at),
                    }
                });
                reply(id, found.unwrap_or(Value::Null))
            }
            "textDocument/hover" => {
                let pos = &params["position"];
                let pos = Position::new(
                    pos["line"].as_u64().unwrap_or(0) as u32,
                    pos["character"].as_u64().unwrap_or(0) as u32,
                );
                let hover = match (self.ws.outline(&uri_path(&uri)), self.texts.get(&uri)) {
                    (Some(Ok(o)), Some(text)) => {
                        innermost(&o.classes, offset(text, pos) as u32).map(hover)
                    }
                    _ => None,
                };
                let mut hover = json!(hover);
                // S296: 文書が読めない（構文の誤り・`end` の前で切れている）ときは、カーソルの名前の宣言を自前の構文と名前解決で出す
                if hover.is_null()
                    && !matches!(self.ws.outline(&uri_path(&uri)), Some(Ok(_)))
                    && let Some(text) = self.texts.get(&uri).cloned()
                {
                    let path = uri_path(&uri);
                    let found = self.with_resolver(|r| {
                        definition::hover_at(r, &path, &text, pos.line, pos.character)
                    });
                    if let Some(h) = found {
                        hover = json!({"contents": {"kind": "markdown", "value": format!("**{}**", h["contents"].as_str().unwrap_or(""))}, "range": h["range"]});
                    }
                }
                reply(id, hover)
            }
            "textDocument/formatting" => {
                // 文書全体を 1 つの TextEdit で置き換える。整形できない（文法が壊れている）ときは null
                // FormattingOptions の追加のキー: insertOrigin・blankAroundSections（S061。VS Code の拡張が設定から渡す）
                // S130: globe-mode.toml があればそれを土台にし、indent は tabSize より設定ファイルを採る（ruff と同じ）
                let opts = &params["options"];
                let base = self.config.clone().unwrap_or_default().format;
                let indent = self.indent(opts["tabSize"].as_u64(), base.indent);
                let options = globe_mode_fmt::Options {
                    indent,
                    insert_origin: opts["insertOrigin"].as_bool().unwrap_or(base.insert_origin),
                    blank_around_sections: opts["blankAroundSections"]
                        .as_bool()
                        .unwrap_or(base.blank_around_sections),
                    format_html: opts["formatHtml"].as_bool().unwrap_or(base.format_html),
                    ..base
                };
                let edit = self.texts.get(&uri).and_then(|text| {
                    let out = globe_mode_fmt::format(text, &options).ok()?;
                    (out != *text).then(|| {
                        json!([{"range": range(text, globe_mode_core::TextRange { start: 0, end: text.len() as u32 }), "newText": out}])
                    })
                });
                reply(id, edit.unwrap_or(Value::Null))
            }
            // S171: UI 向けの `globe/completion` は `file`・`line`・`character`（`globe/definition` と同じ）。計算は同じ
            "textDocument/completion" | "globe/completion" => {
                let (key, pos) = if msg["method"] == "globe/completion" {
                    (params["file"].as_str().unwrap_or("").to_string(), lsp_position(params))
                } else {
                    (uri.clone(), lsp_position(&params["position"]))
                };
                let list = match self.texts.get(&key).cloned() {
                    Some(text) => {
                        let (path, at) = (uri_path(&key), offset(&text, pos));
                        self.with_resolver(|r| completion::complete_list(r, &path, &text, at))
                    }
                    None => json!({"isIncomplete": false, "items": []}),
                };
                reply(id, list)
            }
            "textDocument/definition" => {
                let Some(text) = self.texts.get(&uri).cloned() else {
                    return reply(id, Value::Null);
                };
                let at = offset(&text, lsp_position(&params["position"]));
                let path = uri_path(&uri);
                let target = self.with_resolver(|r| r.definition(&path, &text, at));
                let location = target.and_then(|t| {
                    // 開いている文書ならその本文と URI、無ければディスクから読む
                    let key = same_path_key(&t.path);
                    let open = self
                        .texts
                        .iter()
                        .find(|(u, _)| same_path_key(&uri_path(u)) == key);
                    let (u, body) = match open {
                        Some((u, body)) => (u.clone(), body.clone()),
                        None => (file_uri(&t.path), std::fs::read_to_string(&t.path).ok()?),
                    };
                    Some(json!({"uri": u, "range": range(&body, t.range)}))
                });
                reply(id, location.unwrap_or(Value::Null))
            }
            // UI 向け（S138）: 開いている文書 `file` の行・列の定義を `{file, text, range}` で返す（無ければ null）
            "globe/definition" | "globe/hover" => {
                let Some(file) = params["file"].as_str() else {
                    return error(id, -32602, "params.file が文字列でない");
                };
                let Some(text) = self.texts.get(file).cloned() else {
                    return reply(id, Value::Null);
                };
                // globe/hover（S149）は同じ解決で、宣言の 1 行を `{contents, range}` で返す
                let hover = msg["method"] == "globe/hover";
                let (line, character) = (
                    params["line"].as_u64().unwrap_or(0) as u32,
                    params["character"].as_u64().unwrap_or(0) as u32,
                );
                let path = uri_path(file);
                let found = self.with_resolver(|r| {
                    let f = if hover { definition::hover_at } else { definition::definition_at };
                    f(r, &path, &text, line, character)
                });
                reply(id, found.unwrap_or(Value::Null))
            }
            // S166: クラス名の上なら、開いているほかの文書の同じクラスへの参照も含める（部品の参照は同じ文書の中だけ）
            "textDocument/references" => {
                let Some(text) = self.texts.get(&uri).cloned() else {
                    return reply(id, json!([]));
                };
                let at = offset(&text, lsp_position(&params["position"]));
                let others = self.others(&uri);
                let path = uri_path(&uri);
                let (root, libs) = (self.root.clone(), self.abs_libraries.clone());
                let open: Vec<String> = self.texts.keys().map(|u| normalize_path(&uri_path(u))).collect();
                let docs: Vec<(String, String)> = self.texts.iter().map(|(u, b)| (u.clone(), b.clone())).collect();
                let refs = self.with_resolver(|r| {
                    // S235: 部品は継承した先と `b.x` も（開いている文書とディスクの両方）
                    if let Some((rg, t)) = definition::component_name_at(r, &path, &text, at) {
                        let name = text[rg.start as usize..rg.end as usize].to_string();
                        return component_files(r, root.as_deref(), &libs, &docs, &name, &t)
                            .into_iter()
                            .flat_map(|(u, body, ranges, _)| {
                                ranges.into_iter().map(move |x| json!({"uri": u, "range": range(&body, x)}))
                            })
                            .collect();
                    }
                    let mut refs: Vec<Value> = definition::references(r, &path, &text, at)
                        .into_iter()
                        .map(|x| json!({"uri": uri, "range": range(&text, x)}))
                        .collect();
                    if let Some((name, t)) = definition::class_name_at(r, &path, &text, at) {
                        for (u, body) in &others {
                            for x in definition::class_hits(r, &uri_path(u), body, &name, &t) {
                                refs.push(json!({"uri": u, "range": range(body, x)}));
                            }
                        }
                        // S230: 開いていない `.mo`（根の下）とライブラリのファイル
                        for h in disk_class_hits(r, root.as_deref(), &libs, &open, &name, &t).0 {
                            for x in h.ranges {
                                refs.push(json!({"uri": file_uri(&h.path), "range": range(&h.text, x)}));
                            }
                        }
                    }
                    refs
                });
                reply(id, json!(refs))
            }
            // S368: UI 向けの参照とリネーム。`file`・`line`・`character`（rename は `newName` も）。開いている文書（`texts`）の全部に広げ、
            // 規則は `textDocument/*` と同じ（`definition::references_at` / `rename_at`。wasm と同じ）。参照は `[{uri, range}]`（`uri` は didOpen の名前）、
            // リネームは `{changes: {uri: [TextEdit]}}`。ライブラリ（`-L`）のクラスの参照は `library: true` で足すが、リネームは開いている文書だけ
            // （ライブラリ・根の下の開いていない `.mo` は変えない）。開いていない `file`: 参照は空の配列、リネームは -32803
            "globe/references" | "globe/rename" => {
                let file = params["file"].as_str().unwrap_or("");
                let mut docs: Vec<definition::Doc> = self
                    .texts
                    .iter()
                    .map(|(u, text)| {
                        let path = uri_path(u);
                        // S372: ライブラリのファイルを開いたタブ（`globe/librarySource` の `file`）は自分の文書でない
                        let own = !in_library(&path, self.root.as_deref(), &self.abs_libraries);
                        definition::Doc { key: u.clone(), path, text: text.clone(), own }
                    })
                    .collect();
                docs.sort_by(|a, b| a.key.cmp(&b.key)); // 応答の順を決める
                let Some(cur) = docs.iter().position(|d| d.key == file) else {
                    return match msg["method"].as_str() {
                        Some("globe/references") => reply(id, json!([])),
                        _ => error(id, -32803, "文書が開かれていない"),
                    };
                };
                let (line, character) = (
                    params["line"].as_u64().unwrap_or(0) as u32,
                    params["character"].as_u64().unwrap_or(0) as u32,
                );
                let libs = self.abs_libraries.clone();
                let open: Vec<String> = docs.iter().map(|d| normalize_path(&d.path)).collect();
                let result = self.with_resolver(|r| {
                    if msg["method"] == "globe/rename" {
                        let new_name = params["newName"].as_str().unwrap_or("");
                        return definition::rename_at(r, &docs, cur, line, character, new_name);
                    }
                    let mut refs = definition::references_at(r, &docs, cur, line, character);
                    let d = &docs[cur];
                    let at = offset(&d.text, Position::new(line, character));
                    if let Some((name, t)) = definition::class_name_at(r, &d.path, &d.text, at) {
                        for h in disk_class_hits(r, None, &libs, &open, &name, &t).0 {
                            for x in h.ranges {
                                refs.as_array_mut().expect("配列").push(
                                    json!({"uri": file_uri(&h.path), "range": range(&h.text, x), "library": true}),
                                );
                            }
                        }
                    }
                    Ok(refs)
                });
                match result {
                    Ok(v) => reply(id, v),
                    Err(why) => error(id, -32803, &why), // RequestFailed
                }
            }
            // S161: `textDocument/rename` は VS Code 向け（`definition::rename_at` と同じ計算に、S230・S235 の開いていない `.mo`・ライブラリ・継承した部品を足す）。
            // S166: クラス名も同じ口。`textDocument/prepareRename` は断る理由（`rename` と同じ）かカーソルの識別子の範囲
            "textDocument/rename" | "textDocument/prepareRename" => {
                let method = msg["method"].as_str().unwrap_or("");
                let (key, pos) = (uri.clone(), lsp_position(&params["position"]));
                // 開いていない文書: リネームは断る（S198。`textDocument/references` と同じ形）
                let Some(text) = self.texts.get(&key).cloned() else {
                    return error(id, -32803, "文書が開かれていない");
                };
                let (path, others) = (uri_path(&key), self.others(&key));
                let new_name = params["newName"].as_str().unwrap_or("");
                // ディスクの上のほかのファイル（S230）
                let open: Vec<String> = self.texts.keys().map(|u| normalize_path(&uri_path(u))).collect();
                let disk = (self.root.clone(), self.abs_libraries.clone(), open);
                let result: Result<(Value, usize), String> = self.with_resolver(|r| {
                    let at = offset(&text, pos);
                    match method {
                        "textDocument/prepareRename" => {
                            if let Some((rg, t)) = definition::component_name_at(r, &path, &text, at) {
                                let name = &text[rg.start as usize..rg.end as usize];
                                component_rename_blocked(&t, Some(&disk))?;
                                definition::check_component_name(r, &t, name, name)?;
                                return Ok((json!(range(&text, rg)), 0));
                            }
                            let x = definition::prepare_rename(r, &path, &text, at)?;
                            class_rename_blocked(r, &path, &text, at).map_or_else(|| Ok((json!(range(&text, x)), 0)), Err)
                        }
                        _ => {
                            // S235: 部品は定義元に寄せて、継承した先と `b.x` も（開いている文書とディスク）
                            let (root, libs, open) = &disk;
                            if let Some((rg, t)) = definition::component_name_at(r, &path, &text, at) {
                                let name = text[rg.start as usize..rg.end as usize].to_string();
                                component_rename_blocked(&t, Some(&disk))?;
                                definition::check_component_name(r, &t, &name, new_name)?;
                                let docs: Vec<(String, String)> =
                                    others.iter().cloned().chain([(key.clone(), text.clone())]).collect();
                                let (mut changes, mut library) = (serde_json::Map::new(), 0);
                                for (u, body, ranges, lib) in component_files(r, root.as_deref(), libs, &docs, &name, &t) {
                                    if lib {
                                        library += ranges.len();
                                    } else {
                                        changes.insert(u, text_edits(&body, &ranges, new_name));
                                    }
                                }
                                if changes.is_empty() {
                                    return Err("カーソルが識別子の上にない（コメント・文字列の中、または字句に分けられない本文）".into());
                                }
                                return Ok((json!({"changes": changes}), library));
                            }
                            let edits = definition::rename(r, &path, &text, at, new_name)?;
                            let mut changes = serde_json::Map::new();
                            changes.insert(key.clone(), text_edits(&text, &edits, new_name));
                            let Some((name, t)) = definition::class_name_at(r, &path, &text, at) else {
                                return Ok((json!({"changes": changes}), 0));
                            };
                            if let Some(why) = class_rename_blocked(r, &path, &text, at) {
                                return Err(why);
                            }
                            // S230: 開いているほかの文書と、根の下の開いていない `.mo` は `changes` に入れる。ライブラリのファイルは数えるだけ
                            for (u, body) in &others {
                                let hits = definition::class_hits(r, &uri_path(u), body, &name, &t);
                                if !hits.is_empty() {
                                    changes.insert(u.clone(), text_edits(body, &hits, new_name));
                                }
                            }
                            let mut library = 0;
                            let (disk_hits, unresolved) = disk_class_hits(r, root.as_deref(), libs, open, &name, &t);
                            if let Some(f) = unresolved.first() {
                                return Err(format!(
                                    "開いていないファイル {f} にも {name} があるが、同じクラスか解決できない（import を通る参照など。リネームしない）"
                                ));
                            }
                            for h in disk_hits {
                                if h.library {
                                    library += h.ranges.len();
                                } else {
                                    changes.insert(file_uri(&h.path), text_edits(&h.text, &h.ranges, new_name));
                                }
                            }
                            Ok((json!({"changes": changes}), library))
                        }
                    }
                });
                match result {
                    Ok((v, library)) => {
                        let mut out = reply(id, v);
                        if library > 0 {
                            out.push(json!({"jsonrpc": "2.0", "method": "window/showMessage",
                                "params": {"type": 3, "message": format!("ライブラリの {library} 箇所は変えない")}}));
                        }
                        out
                    }
                    Err(why) => error(id, -32803, &why), // RequestFailed
                }
            }
            // S170: 文書の中の実行できるクラスの修飾名（UI のモデル名の候補。wasm の `models` と同じ形）
            "globe/models" => {
                let file = params["file"].as_str().unwrap_or("");
                let o = self.ws.outline(&uri_path(file)).and_then(|r| r.as_ref().ok());
                reply(id, definition::models(o))
            }
            "globe/check" => match params["model"].as_str() {
                Some(model) => match self.check_frontend(&params["frontend"]) {
                    Ok(f) => reply(id, json!(self.ws.check_with(model, f))),
                    Err(why) => error(id, -32602, &why),
                },
                None => error(id, -32602, "params.model が文字列でない"),
            },
            "globe/tunableParameters" => match params["model"].as_str() {
                Some(model) => match self.ws.tunable_parameters(model) {
                    Ok(r) => reply(id, json!(r)),
                    Err(ds) => {
                        let m: Vec<&str> = ds.iter().map(|d| d.message.as_str()).collect();
                        error(id, -32000, &m.join("; "))
                    }
                },
                None => error(id, -32602, "params.model が文字列でない"),
            },
            "globe/parameters" => match params["model"].as_str() {
                Some(model) => match self.ws.parameters(model) {
                    Ok(r) => reply(id, json!(r)),
                    Err(ds) => {
                        let m: Vec<&str> = ds.iter().map(|d| d.message.as_str()).collect();
                        error(id, -32000, &m.join("; "))
                    }
                },
                None => error(id, -32602, "params.model が文字列でない"),
            },
            "globe/blt" => match params["model"].as_str() {
                Some(model) => match self.ws.blt(model) {
                    Ok(r) => reply(id, json!(r)),
                    Err(ds) => {
                        let m: Vec<&str> = ds.iter().map(|d| d.message.as_str()).collect();
                        error(id, -32000, &m.join("; "))
                    }
                },
                None => error(id, -32602, "params.model が文字列でない"),
            },
            // S395: MultiBody の Shape の一覧（3D のアニメーション。wasm の `anim3d` と同じ）
            "globe/anim3d" => match (
                params["model"].as_str(),
                serde_json::from_value::<Vec<String>>(params["names"].clone()),
            ) {
                (Some(model), Ok(names)) => match self.ws.anim3d(model, &names) {
                    Ok(r) => reply(id, json!(r)),
                    Err(ds) => {
                        let m: Vec<&str> = ds.iter().map(|d| d.message.as_str()).collect();
                        error(id, -32000, &m.join("; "))
                    }
                },
                (None, _) => error(id, -32602, "params.model が文字列でない"),
                (_, Err(e)) => error(id, -32602, &format!("params.names が読めない: {e}")),
            },
            // S260: 線形化（`globe linearize --json` と同じ JSON）。parameters は名前 → 数の上書き
            "globe/linearize" => match params["model"].as_str() {
                Some(model) => {
                    // 型の違う parameters・time は黙って捨てず断る（wasm・Python・C と同じ。S288）
                    let ov = match &params["parameters"] {
                        Value::Null => Ok(Default::default()),
                        v => serde_json::from_value::<std::collections::BTreeMap<String, f64>>(v.clone()),
                    };
                    match (ov, &params["time"]) {
                        (Err(e), _) => error(id, -32602, &format!("params.parameters が読めない: {e}")),
                        (_, t) if !t.is_null() && !t.is_number() => error(id, -32602, "params.time が数でない"),
                        (Ok(ov), t) => match self.ws.linearize(model, &ov, t.as_f64()) {
                            Ok(l) => reply(id, globe_mode::linearization_json(model, &l)),
                            Err(ds) => {
                                let m: Vec<&str> = ds.iter().map(|d| d.message.as_str()).collect();
                                error(id, -32000, &m.join("; "))
                            }
                        },
                    }
                }
                None => error(id, -32602, "params.model が文字列でない"),
            },
            "globe/stages" => match params["model"].as_str() {
                Some(model) => match self.ws.stages(model) {
                    Ok(r) => reply(id, json!(r)),
                    Err(ds) => {
                        let m: Vec<&str> = ds.iter().map(|d| d.message.as_str()).collect();
                        error(id, -32000, &m.join("; "))
                    }
                },
                None => error(id, -32602, "params.model が文字列でない"),
            },
            "globe/simulate" => {
                match serde_json::from_value::<SimulateRequest>(params["request"].clone()) {
                    Ok(mut request) => {
                        let s = self.simulate(&mut request, params.get("workDoneToken"), cancel, notify);
                        reply(id, json!(s.response))
                    }
                    Err(e) => error(id, -32602, &format!("params.request: {e}")),
                }
            }
            "globe/simulateColumns" => {
                match serde_json::from_value::<SimulateRequest>(params["request"].clone()) {
                    Ok(mut request) => {
                        request.no_csv = true;
                        let s = self.simulate(&mut request, params.get("workDoneToken"), cancel, notify);
                        let (layout, columns) = s.columns();
                        // serde_json は NaN / Inf を null にする（UI の欠損と同じ）
                        reply(id, json!({"response": s.response, "layout": layout, "columns": columns}))
                    }
                    Err(e) => error(id, -32602, &format!("params.request: {e}")),
                }
            }
            "globe/simulateMany" => {
                match serde_json::from_value::<SimulateManyRequest>(params["request"].clone()) {
                    Ok(mut request) => {
                        let out = self.simulate_many(
                            &mut request,
                            params.get("workDoneToken"),
                            cancel,
                            notify,
                        );
                        let columns: Vec<Value> = out
                            .runs
                            .iter()
                            .map(|d| match &d.run {
                                Some(_) => {
                                    let (layout, columns) = d.columns();
                                    json!({"layout": layout, "columns": columns})
                                }
                                None => Value::Null,
                            })
                            .collect();
                        reply(id, json!({"response": out.response, "columns": columns}))
                    }
                    Err(e) => error(id, -32602, &format!("params.request: {e}")),
                }
            }
            // S222: 結果のファイル（.mat か .csv）を開く。UI の dialog で選んだパスをここで読む（Desktop には wasm が無い）
            "globe/readResults" => match params["path"].as_str() {
                Some(path) => match std::fs::read(path)
                    .map_err(|e| format!("{path}: {e}"))
                    .and_then(|b| globe_mode::open_results(path, &b))
                {
                    Ok(r) => {
                        let (layout, columns) = r.columns();
                        reply(
                            id,
                            json!({"layout": layout, "columns": columns, "parameters": r.parameters()}),
                        )
                    }
                    Err(e) => error(id, -32000, &e),
                },
                None => error(id, -32602, "params.path が文字列でない"),
            },
            // S229: FMI Import（feature fmu-import。wasm には付けない）
            #[cfg(feature = "fmu-import")]
            "globe/fmuInfo" => match params["path"].as_str() {
                Some(path) => match globe_mode::import_fmu_info(std::path::Path::new(path)) {
                    // warning は UI が実行の前の確認に出す
                    Ok(info) => {
                        let mut v = json!(info);
                        v["warning"] = json!(globe_mode::FMU_TRUST_WARNING);
                        reply(id, v)
                    }
                    Err(e) => error(id, -32000, &e),
                },
                None => error(id, -32602, "params.path が文字列でない"),
            },
            #[cfg(feature = "fmu-import")]
            "globe/fmuRun" => fmu_run(id, params, cancel, notify),
            #[cfg(feature = "fmu-import")]
            "globe/cosim" => cosim_run(id, params, cancel, notify),
            "globe/graph" => match params["model"].as_str() {
                Some(model) => {
                    let depth = params["depth"].as_u64().unwrap_or(1) as u32;
                    match self.ws.graph(model, depth) {
                        Ok(g) => reply(id, g.to_graphology()),
                        Err(e) => error(id, -32000, &e.to_string()),
                    }
                }
                None => error(id, -32602, "params.model が文字列でない"),
            },
            // 文書に依らない整形と lint（S053。Desktop の UI が wasm と同じ口で頼む）
            // S143: 設定ファイル（globe-mode.toml）があればそれを土台にする。S214: indent は textDocument/formatting と同じく
            // 設定ファイルが勝つ（VS Code は常に tabSize を送るので、勝たせると保存時の整形が CI の `fmt --check` と食い違う）。
            // 設定ファイルが無いとき（ブラウザ版の UI）だけ params の indent を採る
            "globe/format" => match params["text"].as_str() {
                Some(text) => {
                    let base = self.config.clone().unwrap_or_default().format;
                    let options = globe_mode_fmt::Options {
                        indent: self.indent(params["indent"].as_u64(), base.indent),
                        insert_origin: params["insertOrigin"].as_bool().unwrap_or(base.insert_origin),
                        blank_around_sections: params["blankAroundSections"]
                            .as_bool()
                            .unwrap_or(base.blank_around_sections),
                        format_html: params["formatHtml"].as_bool().unwrap_or(base.format_html),
                        ..base
                    };
                    match globe_mode_fmt::format(text, &options) {
                        Ok(out) => reply(id, json!(out)),
                        Err(e) => error(id, -32000, &e.message),
                    }
                }
                None => error(id, -32602, "params.text が文字列でない"),
            },
            // ソルバの登録表（S142。wasm の `solvers` と同じ JSON の配列）
            "globe/solvers" => reply(id, json!(globe_mode::solvers())),
            // ソースの FMU の書き出し（S144。build 無し。`outDir/<名前>-fmi<版>.fmu` と展開した `outDir/<名前>/` を書く）
            "globe/exportFmu" => match (params["model"].as_str(), params["outDir"].as_str()) {
                (Some(model), Some(out_dir)) => {
                    let runtime = match params["runtime"].as_str() {
                        None | Some("p5a") => Some(globe_mode::FmuRuntime::P5a),
                        Some("p5b") => Some(globe_mode::FmuRuntime::P5b),
                        Some(_) => None,
                    };
                    match runtime {
                        // S239: runtime（p5a か p5b）と runtimeLib（p5b の共有ライブラリ。省略すると cargo で作る）
                        Some(runtime) => {
                            let options = globe_mode::FmuOptions {
                                fmi_version: params["fmiVersion"].as_u64().unwrap_or(2) as u8,
                                runtime,
                                runtime_lib: params["runtimeLib"].as_str().map(Into::into),
                                ..Default::default()
                            };
                            match self.ws.export_fmu(model, std::path::Path::new(out_dir), &options) {
                                Ok(path) => reply(id, json!({"path": path.to_string_lossy()})),
                                Err(e) => error(id, -32000, &e),
                            }
                        }
                        None => error(id, -32602, "params.runtime は \"p5a\" か \"p5b\""),
                    }
                }
                _ => error(id, -32602, "params.model と params.outDir が文字列でない"),
            },
            "globe/lint" => match params["text"].as_str() {
                Some(text) => reply(
                    id,
                    json!(globe_mode_fmt::lint(text, &self.config.clone().unwrap_or_default())
                        .iter()
                        .map(|m| json!({"rule": m.rule, "line": m.line, "column": m.column, "message": m.message}))
                        .collect::<Vec<_>>()),
                ),
                None => error(id, -32602, "params.text が文字列でない"),
            },
            "globe/libraryTree" => {
                let prefix = params["prefix"].as_str().unwrap_or("");
                reply(id, json!(tree_entries_json(&self.tree().children(prefix))))
            }
            "globe/librarySearch" => match params["query"].as_str() {
                Some(q) => reply(id, json!(tree_entries_json(&self.tree().search(q, 50)))),
                None => error(id, -32602, "params.query が文字列でない"),
            },
            // S232: クラスの Documentation の生の HTML（UI の説明パネル。洗うのは UI）
            "globe/documentation" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let (line, character) = (
                    params["line"].as_u64().unwrap_or(0) as u32,
                    params["character"].as_u64().unwrap_or(0) as u32,
                );
                let at = text.as_deref().map(|t| (t, line, character));
                let tree = self.tree();
                reply(
                    id,
                    documentation::documentation(params["class"].as_str().unwrap_or(""), at, |c| {
                        std::fs::read_to_string(tree.file(c)?).ok()
                    }),
                )
            }
            // S244: クラスの Icon（形のデータ。UI が SVG にする）
            "globe/icon" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let (line, character) = (
                    params["line"].as_u64().unwrap_or(0) as u32,
                    params["character"].as_u64().unwrap_or(0) as u32,
                );
                let at = text.as_deref().map(|t| (t, line, character));
                let tree = self.tree();
                reply(
                    id,
                    icon::icon(params["class"].as_str().unwrap_or(""), at, &|c| {
                        std::fs::read_to_string(tree.file(c)?).ok()
                    }),
                )
            }
            // S245: クラスの Diagram（部品の配置と connect。形のデータ）
            "globe/diagram" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let (line, character) = (
                    params["line"].as_u64().unwrap_or(0) as u32,
                    params["character"].as_u64().unwrap_or(0) as u32,
                );
                let at = text.as_deref().map(|t| (t, line, character));
                let tree = self.tree();
                reply(
                    id,
                    diagram::diagram(params["class"].as_str().unwrap_or(""), at, &|c| {
                        std::fs::read_to_string(tree.file(c)?).ok()
                    }),
                )
            }
            // S250: 図の部品を (dx, dy) だけ動かす編集（TextEdit の配列。ファイルは書かない）
            "globe/movePart" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                reply(
                    id,
                    diagram::move_part(
                        params["class"].as_str().unwrap_or(""),
                        at,
                        params["part"].as_str().unwrap_or(""),
                        params["dx"].as_f64().unwrap_or(0.0),
                        params["dy"].as_f64().unwrap_or(0.0),
                    ),
                )
            }
            // S261: 図の結線を足す編集（TextEdit の配列。ファイルは書かない）
            "globe/addConnect" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                reply(
                    id,
                    diagram::add_connect(
                        params["class"].as_str().unwrap_or(""),
                        at,
                        params["from"].as_str().unwrap_or(""),
                        params["to"].as_str().unwrap_or(""),
                        &diagram::points(&params["points"]),
                    ),
                )
            }
            // S265: ライブラリの木から図へドロップした部品の宣言を足す編集（TextEdit の配列。ファイルは書かない）
            "globe/addPart" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                let tree = self.tree();
                reply(
                    id,
                    diagram::add_part(
                        params["class"].as_str().unwrap_or(""),
                        at,
                        params["type"].as_str().unwrap_or(""),
                        [params["x"].as_f64().unwrap_or(0.0), params["y"].as_f64().unwrap_or(0.0)],
                        &|c| std::fs::read_to_string(tree.file(c)?).ok(),
                    ),
                )
            }
            // S294: 部品の修飾（`(k = 2)`）を書く編集（TextEdit の配列。ファイルは書かない）。断る理由は -32803
            "globe/setModifier" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                match diagram::set_modifiers(params["class"].as_str().unwrap_or(""), at, &params["modifiers"]) {
                    Ok(v) => reply(id, v),
                    Err(m) => error(id, -32803, &m),
                }
            }
            // S281: 図の部品（とそれにつながる結線）・結線を消す編集（TextEdit の配列。ファイルは書かない）
            "globe/deletePart" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                reply(
                    id,
                    diagram::delete_part(
                        params["class"].as_str().unwrap_or(""),
                        at,
                        params["part"].as_str().unwrap_or(""),
                    ),
                )
            }
            "globe/deleteConnect" => {
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                reply(
                    id,
                    diagram::delete_connect(
                        params["class"].as_str().unwrap_or(""),
                        at,
                        params["from"].as_str().unwrap_or(""),
                        params["to"].as_str().unwrap_or(""),
                    ),
                )
            }
            // S299: 結線の途中の点を動かす・足す編集（TextEdit の配列。ファイルは書かない）
            "globe/moveWaypoint" | "globe/addWaypoint" => {
                let method = msg["method"].as_str().unwrap_or("");
                let text = params["file"].as_str().and_then(|f| self.texts.get(f).cloned());
                let at = text.as_deref().map(|t| (t, 0, 0));
                let class = params["class"].as_str().unwrap_or("");
                let ends = (
                    params["from"].as_str().unwrap_or(""),
                    params["to"].as_str().unwrap_or(""),
                );
                let index = params["index"].as_u64().unwrap_or(0) as usize;
                let n = |k: &str| params[k].as_f64().unwrap_or(0.0);
                reply(
                    id,
                    if method == "globe/moveWaypoint" {
                        diagram::move_waypoint(class, at, ends, index, (n("dx"), n("dy")))
                    } else {
                        diagram::add_waypoint(class, at, ends, index, [n("x"), n("y")], &diagram::points(&params["ends"]))
                    },
                )
            }
            "globe/librarySource" => match params["path"].as_str() {
                Some(path) => match self.tree().file(path).map(|f| (f.to_string(), std::fs::read_to_string(f))) {
                    Some((file, Ok(text))) => {
                        let v = self.with_resolver(|r| definition::library_source(r, path, &file, &text));
                        reply(id, v)
                    }
                    Some((file, Err(e))) => error(id, -32000, &format!("{file}: {e}")),
                    None => error(id, -32000, &format!("ライブラリに {path} が無い")),
                },
                None => error(id, -32602, "params.path が文字列でない"),
            },
            // 要求（id あり）は断る。知らない通知は無視する
            _ => match id {
                Some(id) => vec![
                    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}),
                ],
                None => vec![],
            },
        }
    }

    /// 本文を差し替えて、診断を出し直す。
    /// 実行（ADR-0033）。`token`（params の `workDoneToken`）があれば `$/progress` の begin・report・end を出す。
    /// report の value には LSP の `message`（段）と `percentage`（t のあるときだけ）に、facade の `Progress` の
    /// `stage`・`time`・`start_time`・`stop_time` を添える（Desktop の UI がそのまま使う）。
    fn simulate(
        &mut self,
        request: &mut SimulateRequest,
        token: Option<&Value>,
        cancel: Option<CancelToken>,
        notify: &mut dyn FnMut(Value),
    ) -> Simulated {
        // 要求に無ければ既定の予算を置く（S214。既定のネイティブの道は段の間でしか中断を見ないので、硬いモデルが他の要求を塞ぐ）
        with_default_budget(request);
        let mut progress = |value: Value| {
            if let Some(token) = token {
                notify(json!({"jsonrpc": "2.0", "method": "$/progress",
                    "params": {"token": token, "value": value}}));
            }
        };
        progress(
            json!({"kind": "begin", "title": format!("simulate {}", request.model), "cancellable": true}),
        );
        let mut on_progress = |p: &Progress| {
            let stage = p.stage.as_str();
            let mut v = json!({"kind": "report", "message": stage, "stage": stage,
                "start_time": p.start_time, "stop_time": p.stop_time});
            if let Some(t) = p.time {
                let pct = (t - p.start_time) / (p.stop_time - p.start_time) * 100.0;
                v["time"] = json!(t);
                // 幅が 0 なら NaN で、`as` は 0 にする
                v["percentage"] = json!(pct.clamp(0.0, 100.0) as u32);
            }
            progress(v);
        };
        let handle = SimulateHandle {
            on_progress: Some(&mut on_progress),
            cancel,
        };
        let s = self
            .ws
            .simulate_observed(request, &globe_mode::now_ms, handle);
        progress(json!({"kind": "end"}));
        s
    }

    /// 複数ソルバの実行（S322）。`globe/simulate` と同じ予算（実行ごと）・同じ進捗の形で、report に `solver`・`index`・`count` を足す。
    /// 進捗の `percentage` は実行ごと。並列のときはソルバごとの report が交互に来る。
    fn simulate_many(
        &mut self,
        request: &mut SimulateManyRequest,
        token: Option<&Value>,
        cancel: Option<CancelToken>,
        notify: &mut dyn FnMut(Value),
    ) -> globe_mode::ManyResult {
        request
            .settings
            .max_wall_seconds
            .get_or_insert(DEFAULT_MAX_WALL_SECONDS);
        let mut progress = |value: Value| {
            if let Some(token) = token {
                notify(json!({"jsonrpc": "2.0", "method": "$/progress",
                    "params": {"token": token, "value": value}}));
            }
        };
        progress(
            json!({"kind": "begin", "title": format!("simulate {} ({} solvers)", request.model, request.solvers.len()), "cancellable": true}),
        );
        let count = request.solvers.len();
        let mut on_progress = |index: usize, solver: &str, p: &Progress| {
            let stage = p.stage.as_str();
            let mut v = json!({"kind": "report", "message": format!("{solver}: {stage}"), "stage": stage,
                "solver": solver, "index": index, "count": count,
                "start_time": p.start_time, "stop_time": p.stop_time});
            if let Some(t) = p.time {
                let pct = (t - p.start_time) / (p.stop_time - p.start_time) * 100.0;
                v["time"] = json!(t);
                v["percentage"] = json!(pct.clamp(0.0, 100.0) as u32);
            }
            progress(v);
        };
        let out = self.ws.simulate_many(
            request,
            &globe_mode::now_ms,
            ManyHandle {
                on_progress: Some(&mut on_progress),
                cancel,
            },
        );
        progress(json!({"kind": "end"}));
        out
    }

    /// Rumoca のアウトライン。構文の誤りで引けなければ `globe-mode-syntax` の CST から作ったもの（S276）
    fn outline_or_tolerant(&self, uri: &str, text: &str) -> Vec<ClassOutline> {
        match self.ws.outline(&uri_path(uri)) {
            Some(Ok(o)) => o.classes.clone(),
            _ => tolerant::outline(text),
        }
    }

    fn update(&mut self, uri: String, text: String) -> Vec<Value> {
        let path = uri_path(&uri);
        self.drop_lib_for(&path);
        self.ws.set_file(&path, text.clone());
        // 検査が panic しても本文は最新にしておく（S214。古い本文から整形やリネームの編集を作らない）
        self.texts.insert(uri.clone(), text.clone());
        let diags = self.diagnostics(&path, &text);
        let out = vec![publish(&uri, &diags)];
        self.published.insert(uri, diags);
        out
    }

    /// ライブラリのファイルの本文が変わるときは、自前の名前解決の木（`lib`）を捨てて次に要るとき作り直す（#107。MSL 全体で 0.6 s。
    /// 残すと定義・ホバーが古いバイト位置を返す）。`tree` が無ければ `lib` も無い。
    fn drop_lib_for(&mut self, path: &str) {
        // 木のファイル名は `--library` の文字列のまま（相対・`\` 区切りがありうる）なので、絶対にして `/` と小文字のドライブにそろえて比べる（#115）
        let path = same_path_key(path);
        if let Some(tree) = self.tree.as_ref().filter(|_| self.lib.is_some())
            && tree
                .classes()
                .any(|(n, _)| tree.file(n).is_some_and(|f| same_path_key(f) == path))
        {
            self.lib = None;
            self.lib_dropped = Some(path);
        }
    }

    /// `globe/check` の frontend（S349）。`params.frontend` があればそれ（知らない名前は誤り）、無ければ設定の `[check] frontend`、それも無ければ Rumoca。
    fn check_frontend(&self, requested: &Value) -> Result<globe_mode::CheckFrontend, String> {
        match requested {
            Value::Null => Ok(self
                .config
                .as_ref()
                .and_then(|c| c.frontend.as_deref())
                .and_then(|f| f.parse().ok())
                .unwrap_or_default()),
            Value::String(s) => s.parse(),
            _ => Err("params.frontend が文字列でない".to_string()),
        }
    }

    /// 文書 `except` の編集・閉じ・開きのあと、ほかの開いている文書の診断を取り直し、変わったものだけ出し直す（#64。
    /// 依存先の変更で、波線が出ない・消えないのを避ける）。
    /// shortcut: 開いている全文書を検査し直す（salsa が変わっていない分は使い回す）。多すぎて重いなら `ws.deps` で絞る。
    fn republish_others(&mut self, except: &str) -> Vec<Value> {
        let others: Vec<(String, String)> = self
            .texts
            .iter()
            .filter(|(u, _)| u.as_str() != except)
            .map(|(u, t)| (u.clone(), t.clone()))
            .collect();
        let mut out = Vec::new();
        for (uri, text) in others {
            let diags = self.diagnostics(&uri_path(&uri), &text);
            if self.published.get(&uri) != Some(&diags) {
                out.push(publish(&uri, &diags));
                self.published.insert(uri, diags);
            }
        }
        out
    }

    /// 構文の誤り（S0）はそのまま、通れば最上位の model / block / class を 1 つずつ検査する。
    /// shortcut: パッケージの中のモデルは検査しない。必要になったら再帰する。
    fn diagnostics(&mut self, path: &str, text: &str) -> Vec<lsp_types::Diagnostic> {
        let models: Vec<String> = match self.ws.outline(path) {
            Some(Err(diags)) => return diags.iter().map(|d| lsp_diagnostic(d, text)).collect(),
            Some(Ok(o)) => o
                .classes
                .iter()
                .filter(|c| {
                    matches!(
                        c.kind,
                        ClassKind::Model | ClassKind::Block | ClassKind::Class
                    )
                })
                .map(|c| match &o.within {
                    Some(w) => format!("{w}.{}", c.name),
                    None => c.name.clone(),
                })
                .collect(),
            None => return vec![],
        };
        let key = normalize_path(path);
        let lint = self.config.clone().unwrap_or_default();
        let mut out: Vec<lsp_types::Diagnostic> = lint_diagnostics(text, &lint);
        // S062: 型の食い違う connect は、ワークスペースの型で解決できたものだけ warning にする
        let mismatches = if lint.disabled.iter().any(|d| d == "connect-type-mismatch") {
            vec![]
        } else {
            self.ws.connect_mismatches(path)
        };
        for m in mismatches {
            out.push(lsp_types::Diagnostic {
                range: range(text, m.connect.range),
                severity: Some(DiagnosticSeverity::WARNING),
                code: Some(NumberOrString::String("GM-L0005".to_string())),
                source: Some("globe-mode".to_string()),
                message: format!(
                    "{} は {}、{} は {} で、型が合わない (connect-type-mismatch)",
                    m.connect.lhs, m.lhs_type, m.connect.rhs, m.rhs_type
                ),
                ..Default::default()
            });
        }
        // S313: `[check] frontend = "native"` なら自前の段で診断を出す（読む側 `from_toml` が値を rumoca か native に絞ってある）
        let frontend = lint
            .frontend
            .as_deref()
            .and_then(|f| f.parse().ok())
            .unwrap_or_default();
        for model in models {
            for d in self.ws.check_with(&model, frontend).diagnostics {
                if d.file.as_deref().is_none_or(|f| f == key) {
                    let d = lsp_diagnostic(&d, text);
                    if !out.contains(&d) {
                        out.push(d);
                    }
                }
            }
        }
        out
    }
}

/// lint（S053）を LSP の診断（warning、GM-L0001〜）にする。
fn lint_diagnostics(
    text: &str,
    options: &globe_mode_fmt::LintOptions,
) -> Vec<lsp_types::Diagnostic> {
    globe_mode_fmt::lint(text, options)
        .into_iter()
        .map(|m| {
            let (code, severity) = match m.rule {
                "line-too-long" => ("GM-L0001", DiagnosticSeverity::WARNING),
                "class-name-pascal-case" => ("GM-L0002", DiagnosticSeverity::WARNING),
                "missing-description" => ("GM-L0003", DiagnosticSeverity::WARNING),
                // S061: 整形で直る並びの指摘は通知の重さ
                _ => ("GM-L0004", DiagnosticSeverity::INFORMATION),
            };
            let start = Position::new(
                m.line.saturating_sub(1) as u32,
                m.column.saturating_sub(1) as u32,
            );
            lsp_types::Diagnostic {
                range: Range::new(start, start),
                severity: Some(severity),
                code: Some(NumberOrString::String(code.to_string())),
                source: Some("globe-mode".to_string()),
                message: format!("{} ({})", m.message, m.rule),
                ..Default::default()
            }
        })
        .collect()
}

/// 標準入出力で LSP を回す。`exit` か入力の終わりで返る。
pub fn run_stdio(libraries: &[PathBuf]) -> io::Result<()> {
    let server = Server::new(libraries).map_err(|ds| {
        let msgs: Vec<_> = ds.iter().map(|d| d.message.as_str()).collect();
        io::Error::other(msgs.join("; "))
    })?;
    serve(server, io::BufReader::new(io::stdin()), io::stdout().lock())
}

/// 実行の要求（`$/cancelRequest` で止められるもの。ADR-0033）。
fn cancellable(method: &str) -> bool {
    matches!(
        method,
        "globe/simulate"
            | "globe/simulateColumns"
            | "globe/simulateMany"
            | "globe/fmuRun"
            | "globe/cosim"
    )
}

/// `globe/cosim`（S277）。`.ssp` は `Ssp::open`、それ以外は `globe fmu cosim` と同じ spec の JSON（FMU のパスは JSON からの相対）。
/// `stopTime`・`step` は SSP の既定と JSON の値を上書きする。回し方・進捗・中断は `globe/fmuRun` と同じ。
#[cfg(feature = "fmu-import")]
fn cosim_run(
    id: Option<Value>,
    params: &Value,
    cancel: Option<CancelToken>,
    notify: &mut dyn FnMut(Value),
) -> Vec<Value> {
    let Some(path) = params["path"].as_str().map(std::path::Path::new) else {
        return error(id, -32602, "params.path が文字列でない");
    };
    let (stop, step) = (params["stopTime"].as_f64(), params["step"].as_f64());
    let ssp; // 展開先（drop で消える）を回し終わるまで持つ
    let loaded = if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ssp"))
    {
        match globe_mode::Ssp::open(path, stop, step) {
            Ok(s) => {
                ssp = s;
                Ok(ssp.spec.clone())
            }
            Err(e) => Err(e.to_string()),
        }
    } else {
        std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| {
                serde_json::from_str::<globe_mode::CosimSpec>(&t).map_err(|e| e.to_string())
            })
            .map(|mut spec| {
                let dir = path.parent().unwrap_or(std::path::Path::new("."));
                for p in spec.fmus.values_mut() {
                    *p = dir.join(&*p);
                }
                spec.stop_time = stop.unwrap_or(spec.stop_time);
                spec.step = step.unwrap_or(spec.step);
                spec
            })
    };
    let spec = match loaded {
        Ok(s) => s,
        Err(e) => return error(id, -32000, &format!("{}: {e}", path.display())),
    };
    let worker = match std::env::current_exe() {
        Ok(w) => w,
        Err(e) => {
            return error(
                id,
                -32000,
                &format!("ワーカーの実行ファイルが分からない: {e}"),
            );
        }
    };
    let token = params.get("workDoneToken");
    let mut progress = |value: Value| {
        if let Some(token) = token {
            notify(json!({"jsonrpc": "2.0", "method": "$/progress",
                "params": {"token": token, "value": value}}));
        }
    };
    progress(
        json!({"kind": "begin", "title": format!("cosim {}", path.display()), "cancellable": true}),
    );
    let run = globe_mode::run_cosim(
        &worker,
        &spec,
        &mut |t| {
            progress(
                json!({"kind": "report", "message": "integration", "stage": "integration", "time": t}),
            )
        },
        cancel.as_ref(),
    );
    progress(json!({"kind": "end"}));
    match run {
        Ok(r) => {
            let (layout, columns) = r.results.columns();
            reply(id, json!({"layout": layout, "columns": columns}))
        }
        Err(e) if cancel.is_some_and(|c| c.is_cancelled()) => error(id, -32800, &e),
        Err(e) => error(id, -32000, &e),
    }
}

/// `globe/fmuRun`（S229）。ワーカーは自分と同じ実行ファイル（`globe lsp` の `globe`）の `fmu __worker`。
#[cfg(feature = "fmu-import")]
fn fmu_run(
    id: Option<Value>,
    params: &Value,
    cancel: Option<CancelToken>,
    notify: &mut dyn FnMut(Value),
) -> Vec<Value> {
    let Some(path) = params["path"].as_str() else {
        return error(id, -32602, "params.path が文字列でない");
    };
    let request = match serde_json::from_value(params.get("request").cloned().unwrap_or(json!({})))
    {
        Ok(r) => r,
        Err(e) => return error(id, -32602, &format!("params.request が読めない: {e}")),
    };
    let worker = match std::env::current_exe() {
        Ok(w) => w,
        Err(e) => {
            return error(
                id,
                -32000,
                &format!("ワーカーの実行ファイルが分からない: {e}"),
            );
        }
    };
    let token = params.get("workDoneToken");
    let mut progress = |value: Value| {
        if let Some(token) = token {
            notify(json!({"jsonrpc": "2.0", "method": "$/progress",
                "params": {"token": token, "value": value}}));
        }
    };
    progress(json!({"kind": "begin", "title": format!("fmu {path}"), "cancellable": true}));
    let run = globe_mode::run_fmu(
        &worker,
        std::path::Path::new(path),
        &request,
        &mut |t| {
            progress(
                json!({"kind": "report", "message": "integration", "stage": "integration", "time": t}),
            )
        },
        cancel.as_ref(),
    );
    progress(json!({"kind": "end"}));
    match run {
        Ok(r) => {
            let (layout, columns) = r.results.columns();
            reply(
                id,
                json!({"layout": layout, "columns": columns, "me": r.me}),
            )
        }
        Err(e) if cancel.is_some_and(|c| c.is_cancelled()) => error(id, -32800, &e),
        Err(e) => error(id, -32000, &e),
    }
}

/// 読みと計算を分けて回す（S136、ADR-0033）。読みのスレッドは枠を読んでキューに積み、実行の要求には
/// トークンを作って表に置く。`$/cancelRequest` はキューに積まず、表のトークンを立てる（待っている要求にも効く）。
/// 計算はこのスレッドで 1 度に 1 つ。書くのもこのスレッドだけ。
fn serve(
    mut server: Server,
    mut input: impl BufRead + Send + 'static,
    mut out: impl Write,
) -> io::Result<()> {
    let tokens: Arc<Mutex<HashMap<String, CancelToken>>> = Arc::default();
    let (tx, rx) = mpsc::channel::<io::Result<(Value, Option<CancelToken>)>>();
    let table = tokens.clone();
    // S384: 入力の終わりか `exit` の後は、走っている実行を止め、積まれた実行の要求は回さない（Desktop を閉じた後も sidecar が計算を続けないように）
    let closed = Arc::new(AtomicBool::new(false));
    let closing = closed.clone();
    let reader = thread::spawn(move || {
        loop {
            let msg = match read_message(&mut input) {
                Ok(Some(m)) => m,
                Ok(None) => break,
                Err(e) => {
                    let _ = tx.send(Err(e));
                    break;
                }
            };
            let method = msg["method"].as_str().unwrap_or("");
            if method == "exit" {
                break;
            }
            if method == "$/cancelRequest" {
                if let Some(t) = lock(&table).get(&msg["params"]["id"].to_string()) {
                    t.cancel();
                }
                continue;
            }
            let token = (cancellable(method) && msg.get("id").is_some()).then(|| {
                let t = CancelToken::new();
                lock(&table).insert(msg["id"].to_string(), t.clone());
                t
            });
            if tx.send(Ok((msg, token))).is_err() {
                break;
            }
        }
        closing.store(true, Ordering::SeqCst);
        for t in lock(&table).values() {
            t.cancel();
        }
    });
    let mut write = |m: Value| -> io::Result<()> {
        let body = m.to_string();
        write!(out, "Content-Length: {}\r\n\r\n{body}", body.len())?;
        out.flush()
    };
    // S214: 積まれた編集をまとめる。読み切ったあと、次も同じ文書の didChange なら今のは古い版なので検査せずに捨てる（全文の同期）
    let mut queue = VecDeque::new();
    loop {
        if queue.is_empty() {
            match rx.recv() {
                Ok(got) => queue.push_back(got),
                Err(_) => break,
            }
        }
        queue.extend(rx.try_iter());
        let Some(got) = queue.pop_front() else {
            continue;
        };
        let (msg, token) = got?;
        if let (Some(uri), Some(Ok((next, _)))) = (change_uri(&msg), queue.front())
            && change_uri(next) == Some(uri)
        {
            continue;
        }
        let id = msg["id"].to_string();
        if token.is_some() && closed.load(Ordering::SeqCst) {
            lock(&tokens).remove(&id);
            continue;
        }
        let (mut failed, rid) = (Ok(()), msg.get("id").cloned());
        // 1 つの要求の panic（解析の想定外）でプロセスごと落とさない（S198）。panic の内容は標準エラーに出る（既定のフック）。
        let replies = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            server.handle_with(msg, token, &mut |m| {
                if failed.is_ok() {
                    failed = write(m);
                }
            })
        }))
        .unwrap_or_else(|_| error(rid, -32603, "内部エラー（panic）。標準エラーを見る"));
        lock(&tokens).remove(&id);
        failed?;
        for m in replies {
            write(m)?;
        }
    }
    // 読みのスレッドは入力の終わりか `exit` で抜けている（キューが閉じたので）
    let _ = reader.join();
    Ok(())
}

/// 要求に `max_wall_seconds` が無ければ既定の予算を置く（S214）。
fn with_default_budget(request: &mut SimulateRequest) {
    request
        .settings
        .max_wall_seconds
        .get_or_insert(DEFAULT_MAX_WALL_SECONDS);
}

/// didChange の文書の URI。
fn change_uri(msg: &Value) -> Option<&str> {
    (msg["method"] == "textDocument/didChange")
        .then(|| msg["params"]["textDocument"]["uri"].as_str())
        .flatten()
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `Content-Length` の枠 1 つを読む。入力が終わっていれば None。
fn read_message(input: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut len = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':')
            && k.eq_ignore_ascii_case("content-length")
        {
            len = v.trim().parse::<usize>().ok();
        }
    }
    let len =
        len.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Content-Length が無い"))?;
    let mut buf = vec![0; len];
    input.read_exact(&mut buf)?;
    serde_json::from_slice(&buf)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// 要求（id あり）への応答。通知なら何も返さない。
fn reply(id: Option<Value>, result: Value) -> Vec<Value> {
    id.map(|id| json!({"jsonrpc": "2.0", "id": id, "result": result}))
        .into_iter()
        .collect()
}

/// 要求（id あり）へのエラー応答。通知なら何も返さない。
fn error(id: Option<Value>, code: i32, message: &str) -> Vec<Value> {
    id.map(|id| json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}))
        .into_iter()
        .collect()
}

fn publish(uri: &str, diagnostics: &[lsp_types::Diagnostic]) -> Value {
    json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics",
           "params": {"uri": uri, "diagnostics": diagnostics}})
}

/// ライブラリの木の項目の JSON（`globe/libraryTree`・`globe/librarySearch`。wasm の `library_tree`・`library_search` も使う）。
pub fn tree_entries_json(entries: &[globe_mode_fmt::TreeEntry<'_>]) -> Vec<Value> {
    entries
        .iter()
        .map(|e| {
            json!({"name": e.name, "path": e.path, "kind": e.kind,
                "description": e.description, "file": e.file, "hasChildren": e.has_children})
        })
        .collect()
}

/// URI をワークスペースのパスにする。`file:` はパーセントを戻した path、それ以外は URI の文字列のまま。
/// `path` の下の `.mo`（隠しフォルダは読まない。frontend の `collect_mo_files`。読めないディレクトリは飛ばす）。
fn collect_mo(path: &std::path::Path, out: &mut Vec<PathBuf>) {
    let _ = globe_mode::collect_mo_files(path, out);
    out.retain(|p| p.extension().is_some_and(|e| e == "mo"));
}

/// 開いていない `.mo` の中の、クラス `t`（字面 `name`）に行き着く識別子（S230）。`path` のファイルごと。
struct DiskHit {
    path: String,
    text: String,
    ranges: Vec<TextRange>,
    /// `-L` の下で、ワークスペースの根の下でないファイル（参照には出すが、リネームでは変えない）
    library: bool,
}

/// 根の下とライブラリ（`-L`）の `.mo` で、`open`（開いている文書。正規化したパス）でないもの（重複は除く）。
fn disk_files(root: Option<&std::path::Path>, libs: &[PathBuf], open: &[String]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Some(root) = root {
        collect_mo(root, &mut files);
    }
    for lib in libs {
        collect_mo(lib, &mut files);
    }
    let mut seen = std::collections::HashSet::new();
    files.retain(|f| {
        let key = normalize_path(&f.display().to_string());
        !open.contains(&key) && seen.insert(key)
    });
    files
}

/// ワークスペースの根の下とライブラリ（`-L`）の `.mo` から、`open`（開いている文書。正規化したパス）以外を `name` で絞って調べる。
/// `name` を含まないファイルは字句に分けない（MSL 2,500 本でも読むだけ）。
/// 2 つ目は、根の下の（ライブラリでない）ファイルで、識別子 `name` があるのに `t` に行き着くものが 0 件だったもの
/// （開いていない中間のパッケージの `import` を通るなど、解決できなかった候補。`rename` が断る理由になる）。
fn disk_class_hits(
    r: &mut definition::Resolver,
    root: Option<&std::path::Path>,
    libs: &[PathBuf],
    open: &[String],
    name: &str,
    t: &definition::Target,
) -> (Vec<DiskHit>, Vec<String>) {
    let (mut out, mut unresolved) = (Vec::new(), Vec::new());
    for f in disk_files(root, libs, open) {
        let path = f.display().to_string();
        let Some(text) = std::fs::read_to_string(&f)
            .ok()
            .filter(|b| b.contains(name))
        else {
            continue;
        };
        let library =
            libs.iter().any(|l| f.starts_with(l)) && !root.is_some_and(|d| f.starts_with(d));
        let ranges = definition::class_hits(r, &path, &text, name, t);
        if !ranges.is_empty() {
            out.push(DiskHit {
                path,
                text,
                ranges,
                library,
            });
        } else if !library
            && globe_mode_fmt::lex(&text).is_ok_and(|k| {
                k.iter()
                    .any(|k| k.kind == globe_mode_fmt::Kind::Ident && k.text == name)
            })
        {
            unresolved.push(path);
        }
    }
    (out, unresolved)
}

/// 部品 `t`（字面 `name`）に行き着く識別子のあるファイル（S235）: `uri`・本文・範囲・ライブラリか。
/// 開いている文書 `docs`（uri と本文）は全部調べる。ディスクのファイルは、`t` を宣言したクラスを extends でたどって継承する
/// クラスの名前の組を（開いている文書とディスクの `extends` から）不動点まで広げ、`name` かつその名前のどれかを含むファイルだけ調べる
/// （MSL 約 2,500 本のうち `SISO` を継承する先と使う先だけを字句に分ける）。継承の鎖の途中のファイルはアウトラインを `scratch` に読むので、
/// `Resolver::locate` が引ける。shortcut: クラスの名前の一致は部分文字列・`model C = B;` の短いクラス定義は鎖と見ない。要るなら索引を持つ。
fn component_files(
    r: &mut definition::Resolver,
    root: Option<&std::path::Path>,
    libs: &[PathBuf],
    docs: &[(String, String)],
    name: &str,
    t: &definition::Target,
) -> Vec<(String, String, Vec<TextRange>, bool)> {
    fn extenders(classes: &[ClassOutline], names: &mut std::collections::HashSet<String>) {
        for c in classes {
            if c.extends
                .iter()
                .any(|e| names.contains(e.rsplit('.').next().unwrap_or(e)))
            {
                names.insert(c.name.clone());
            }
            extenders(&c.classes, names);
        }
    }
    // text の中の `extends X.Y` の先の最後の名前に names のどれかがあるか
    fn extends_any(text: &str, names: &std::collections::HashSet<String>) -> bool {
        text.match_indices("extends").any(|(i, w)| {
            let rest = text[i + w.len()..].trim_start();
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            names.contains(rest[..end].rsplit('.').next().unwrap_or(""))
        })
    }
    let mut out = Vec::new();
    for (u, body) in docs {
        let ranges = definition::component_hits(r, &uri_path(u), body, name, t);
        if !ranges.is_empty() {
            out.push((u.clone(), body.clone(), ranges, false));
        }
    }
    let open: Vec<String> = docs
        .iter()
        .map(|(u, _)| normalize_path(&uri_path(u)))
        .collect();
    let disk: Vec<(String, String)> = disk_files(root, libs, &open)
        .into_iter()
        .filter_map(|f| Some((f.display().to_string(), std::fs::read_to_string(&f).ok()?)))
        .collect();
    let mut names = std::collections::HashSet::new();
    if let Some(o) = r.outline(&t.path) {
        let (chain, _, _) = definition::scopes_at(o, t.range.start as usize);
        names.extend(chain.last().map(|c| c.name.clone()));
    }
    let mut loaded = vec![false; disk.len()];
    loop {
        let before = names.len();
        for (u, _) in docs {
            if let Some(o) = r.outline(&uri_path(u)) {
                extenders(&o.classes, &mut names);
            }
        }
        for (k, (p, text)) in disk.iter().enumerate() {
            if !loaded[k] && extends_any(text, &names) {
                loaded[k] = true;
                if let Some(o) = r.outline(p) {
                    extenders(&o.classes, &mut names);
                }
            }
        }
        if names.len() == before {
            break;
        }
    }
    for (p, text) in &disk {
        if !text.contains(name) || !names.iter().any(|n| text.contains(n.as_str())) {
            continue;
        }
        let ranges = definition::component_hits(r, p, text, name, t);
        if !ranges.is_empty() {
            let library = libs.iter().any(|l| std::path::Path::new(p).starts_with(l))
                && !root.is_some_and(|d| std::path::Path::new(p).starts_with(d));
            out.push((file_uri(p), text.clone(), ranges, library));
        }
    }
    out
}

/// 範囲の一覧を LSP の TextEdit の配列にする。
fn text_edits(text: &str, ranges: &[TextRange], new_name: &str) -> Value {
    json!(
        ranges
            .iter()
            .map(|x| json!({"range": range(text, *x), "newText": new_name}))
            .collect::<Vec<_>>()
    )
}

/// `p` が `-L` の下で、ワークスペースの根の下でないファイルか（S235。S372 から `globe/rename` の自分の文書の判定にも使う）。
fn in_library(p: &str, root: Option<&std::path::Path>, libs: &[PathBuf]) -> bool {
    let p = std::path::Path::new(p);
    libs.iter().any(|l| p.starts_with(l)) && !root.is_some_and(|d| p.starts_with(d))
}

/// 部品の定義元が（根の下でない）ライブラリのファイルなら、リネームを断る理由（S235）。`disk` は (根, ライブラリ, 開いている文書)。
fn component_rename_blocked(
    t: &definition::Target,
    disk: Option<&(Option<PathBuf>, Vec<PathBuf>, Vec<String>)>,
) -> Result<(), String> {
    let Some((root, libs, _)) = disk else {
        return Ok(());
    };
    if in_library(&t.path, root.as_deref(), libs) {
        return Err(format!(
            "部品はライブラリのファイル（{}）で宣言されていて、リネームできない",
            t.path
        ));
    }
    Ok(())
}

/// クラスのリネームが、ファイル名と食い違うか（S198。`textDocument/rename` と `prepareRename` だけ）。理由を返す。
/// ファイルの最上位のクラスがファイル名（`M.mo` の `model M`、`package.mo`）に対応しているとき。
/// S230: 開いていない `.mo` の解決できた参照は `textDocument/rename` の `changes` に入れる。「同じ名前の識別子があれば断る」守りは、解決できなかった候補だけを断る弱い形にした（`disk_class_hits`）。
/// 開いていない中間のパッケージの `import` を通る参照は引けない。`textDocument/rename` は、識別子があるのに解決できなかった根の下のファイルがあれば、そのファイルを挙げて断る（`disk_class_hits`）。
/// shortcut: 同名の部品を持つだけのファイルも断る。要るなら根の下の `.mo` の索引を持つ。
fn class_rename_blocked(
    r: &mut definition::Resolver,
    path: &str,
    text: &str,
    at: usize,
) -> Option<String> {
    let (old, t) = definition::class_name_at(r, path, text, at)?;
    if t.path != path {
        return None; // 別のファイルのクラスは `rename` が断る
    }
    let o = r.ws.outline(path)?.as_ref().ok()?;
    let name = std::path::Path::new(path).file_name()?.to_string_lossy();
    (o.classes.iter().any(|c| c.range == t.range)
        && (name == "package.mo" || name.strip_suffix(".mo") == Some(old.as_str())))
    .then(|| {
        format!("{old} はファイル {name} に対応する最上位のクラスで、リネームするとファイル名とほかのファイルの参照が食い違う")
    })
}

/// LSP の `Position` の JSON（読めない欄は 0）。
fn lsp_position(p: &Value) -> Position {
    Position::new(
        p["line"].as_u64().unwrap_or(0) as u32,
        p["character"].as_u64().unwrap_or(0) as u32,
    )
}

/// パス → `file:` の URI（[`uri_path`] の逆。英数字と `/-._~:` 以外はパーセントにする）。
fn file_uri(path: &str) -> String {
    let mut path = path.replace('\\', "/");
    // #118: 相対（`--library data/msl` の木のパス）は cwd を足す。`/` 始まりと `C:` 始まりはそのまま
    let drive = matches!(path.as_bytes(), [d, b':', ..] if d.is_ascii_alphabetic());
    if !path.starts_with('/')
        && !drive
        && let Ok(a) = std::path::absolute(&path)
    {
        path = a.display().to_string().replace('\\', "/");
    }
    let mut out = String::from(if path.starts_with('/') {
        "file://"
    } else {
        "file:///"
    });
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// パスの比べる形: 絶対、`..` を字句で畳む、区切りは `/`、ドライブ文字は小文字（`uri_path` の形に合わせる）。
/// shortcut: symlink は解かない（syscall を避ける）。symlink 越しに開く人が出たら `canonicalize` にする。
fn same_path_key(p: &str) -> String {
    use std::path::Component;
    let abs = std::path::absolute(p).unwrap_or_else(|_| PathBuf::from(p));
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    let mut s = out.display().to_string().replace('\\', "/");
    if s.as_bytes().get(1) == Some(&b':') {
        s[..1].make_ascii_lowercase();
    }
    s
}

fn uri_path(uri: &str) -> String {
    match uri.parse::<Uri>() {
        Ok(u) if u.scheme().is_some_and(|s| s.as_str() == "file") => {
            let p = u.path().as_estr().decode().into_string_lossy().into_owned();
            // Windows: `/C:/x` → `C:/x`
            match p.as_bytes() {
                [b'/', d, b':', ..] if d.is_ascii_alphabetic() => p[1..].to_string(),
                _ => p,
            }
        }
        _ => uri.to_string(),
    }
}

/// バイト位置 → LSP の位置（行は 0 始まり、列は UTF-16 の単位）。範囲外は末尾、文字の途中は手前に寄せる。
fn position(text: &str, offset: u32) -> Position {
    let mut end = (offset as usize).min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let before = &text[..end];
    let line = before.matches('\n').count() as u32;
    let tail = before.rsplit('\n').next().unwrap_or("");
    Position::new(line, tail.encode_utf16().count() as u32)
}

/// LSP の位置 → バイト位置。行の終わりを越える列は行末、行が足りなければ本文の末尾。
fn offset(text: &str, pos: Position) -> usize {
    let mut start = 0;
    for _ in 0..pos.line {
        match text[start..].find('\n') {
            Some(i) => start += i + 1,
            None => return text.len(),
        }
    }
    let line = &text[start..];
    let line = &line[..line.find('\n').unwrap_or(line.len())];
    let mut units = 0;
    for (i, c) in line.char_indices() {
        if units >= pos.character {
            return start + i;
        }
        units += c.len_utf16() as u32;
    }
    start + line.len()
}

fn range(text: &str, r: globe_mode_core::TextRange) -> Range {
    Range::new(position(text, r.start), position(text, r.end))
}

fn lsp_diagnostic(d: &Diagnostic, text: &str) -> lsp_types::Diagnostic {
    let mut message = d.message.clone();
    for n in &d.notes {
        message.push('\n');
        message.push_str(n);
    }
    lsp_types::Diagnostic {
        range: d.range.map_or_else(Range::default, |r| range(text, r)),
        severity: Some(match d.severity {
            Severity::Error => DiagnosticSeverity::ERROR,
            Severity::Warning => DiagnosticSeverity::WARNING,
            Severity::Info => DiagnosticSeverity::INFORMATION,
        }),
        code: Some(NumberOrString::String(d.code.to_string())),
        source: Some("globe-mode".to_string()),
        message,
        ..Default::default()
    }
}

fn keyword(kind: ClassKind) -> &'static str {
    match kind {
        ClassKind::Model => "model",
        ClassKind::Class => "class",
        ClassKind::Block => "block",
        ClassKind::Connector => "connector",
        ClassKind::Record => "record",
        ClassKind::Type => "type",
        ClassKind::Package => "package",
        ClassKind::Function => "function",
        ClassKind::Operator => "operator",
    }
}

/// クラス → シンボル。子は入れ子のクラスとコンポーネント。
#[allow(deprecated)] // DocumentSymbol::deprecated は構造体の初期化で必ず書く
fn symbol(c: &ClassOutline, text: &str) -> DocumentSymbol {
    let r = range(text, c.range);
    let kind = match c.kind {
        ClassKind::Package => SymbolKind::MODULE,
        ClassKind::Record => SymbolKind::STRUCT,
        ClassKind::Connector => SymbolKind::INTERFACE,
        ClassKind::Function | ClassKind::Operator => SymbolKind::FUNCTION,
        _ => SymbolKind::CLASS,
    };
    let mut children: Vec<_> = c.classes.iter().map(|k| symbol(k, text)).collect();
    children.extend(c.components.iter().map(|v| {
        let r = range(text, v.range);
        DocumentSymbol {
            name: v.name.clone(),
            detail: Some(v.type_name.clone()),
            kind: SymbolKind::FIELD,
            tags: None,
            deprecated: None,
            range: r,
            selection_range: r,
            children: None,
        }
    }));
    DocumentSymbol {
        name: c.name.clone(),
        detail: Some(keyword(c.kind).to_string()),
        kind,
        tags: None,
        deprecated: None,
        range: r,
        selection_range: r,
        children: Some(children),
    }
}

/// 位置（バイト）を含む一番内側のクラス。
fn innermost(classes: &[ClassOutline], at: u32) -> Option<&ClassOutline> {
    let c = classes
        .iter()
        .find(|c| c.range.start <= at && at < c.range.end)?;
    Some(innermost(&c.classes, at).unwrap_or(c))
}

fn hover(c: &ClassOutline) -> Hover {
    let partial = if c.partial { "partial " } else { "" };
    let mut value = format!("**{partial}{} {}**", keyword(c.kind), c.name);
    if !c.extends.is_empty() {
        value.push_str(&format!("\n\nextends {}", c.extends.join(", ")));
    }
    Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value,
        }),
        range: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #64: 別の文書を直す・閉じると、それに依存する開いている文書の診断も出し直される（変わらない文書には出さない）
    #[test]
    fn editing_or_closing_a_document_republishes_the_ones_that_depend_on_it() {
        let mut s = Server::new(&[]).unwrap();
        let open = |s: &mut Server, uri: &str, text: &str| {
            s.handle(
                json!({"method": "textDocument/didOpen", "params": {"textDocument": {
                "uri": uri, "languageId": "modelica", "version": 1, "text": text}}}),
            )
        };
        // 出し直されたかと、その誤り（severity 1）の数。lint の warning は文書に依らず付くので数えない
        let diags_of = |out: &[Value], uri: &str| -> Option<usize> {
            out.iter().find(|m| m["params"]["uri"] == uri).map(|m| {
                let d = m["params"]["diagnostics"].as_array().unwrap();
                d.iter().filter(|d| d["severity"] == 1).count()
            })
        };
        open(&mut s, "file:///P.mo", "model P\n  Real R;\nend P;\n");
        let out = open(
            &mut s,
            "file:///T.mo",
            "model T\n  extends P;\nequation\n  R = 1;\nend T;\n",
        );
        assert_eq!(diags_of(&out, "file:///T.mo"), Some(0), "{out:?}");
        // R を Q に変える。T.mo は変えていないが、T の R が未定義になる
        let out = s.handle(json!({"method": "textDocument/didChange", "params": {
            "textDocument": {"uri": "file:///P.mo"},
            "contentChanges": [{"text": "model P\n  Real Q;\nend P;\n"}]}}));
        assert!(
            diags_of(&out, "file:///T.mo").is_some_and(|n| n > 0),
            "{out:?}"
        );
        // もう一度同じ内容を送っても、T.mo の診断は変わらないので出し直さない
        let out = s.handle(json!({"method": "textDocument/didChange", "params": {
            "textDocument": {"uri": "file:///P.mo"},
            "contentChanges": [{"text": "model P\n  Real Q;\nend P;\n"}]}}));
        assert_eq!(diags_of(&out, "file:///T.mo"), None, "{out:?}");
        // P を直すと消える
        let out = s.handle(json!({"method": "textDocument/didChange", "params": {
            "textDocument": {"uri": "file:///P.mo"},
            "contentChanges": [{"text": "model P\n  Real R;\nend P;\n"}]}}));
        assert_eq!(diags_of(&out, "file:///T.mo"), Some(0), "{out:?}");
        // S384: `text` の無い didChange は無視する（P を空にして T を壊さない）
        let out = s.handle(json!({"method": "textDocument/didChange", "params": {
            "textDocument": {"uri": "file:///P.mo"}, "contentChanges": [{}]}}));
        assert!(out.is_empty(), "{out:?}");
        assert_eq!(
            s.texts.get("file:///P.mo").map(String::as_str),
            Some("model P\n  Real R;\nend P;\n")
        );
        // P を閉じると、T の extends P が解決できなくなる
        let out = s.handle(json!({"method": "textDocument/didClose", "params": {
            "textDocument": {"uri": "file:///P.mo"}}}));
        assert!(
            diags_of(&out, "file:///T.mo").is_some_and(|n| n > 0),
            "{out:?}"
        );
    }

    #[test]
    fn annotation_order_is_information_and_blank_sections_can_be_turned_off() {
        let src = "model A \"d\"\n  Real x;\nequation\n  x = 1;\n  annotation(Documentation(info = \"i\"), experiment(StopTime = 1));\nend A;\n";
        let d = lint_diagnostics(src, &globe_mode_fmt::LintOptions::default());
        let order: Vec<_> = d
            .iter()
            .filter(|d| d.code == Some(NumberOrString::String("GM-L0004".into())))
            .collect();
        assert_eq!(order.len(), 1, "{d:?}");
        assert_eq!(order[0].severity, Some(DiagnosticSeverity::INFORMATION));

        let mut s = Server::new(&[]).unwrap();
        // S062: formatHtml の切り替え
        let html = "model H \"d\"\n  annotation(Documentation(info = \"<html><body><p>x</p></body></html>\"));\nend H;\n";
        for (on, want) in [(true, "info = \"\n"), (false, "info = \"<html><body>")] {
            let r = s.handle(json!({"id": 1, "method": "globe/format", "params": {"text": html, "formatHtml": on}}));
            assert!(r[0]["result"].as_str().unwrap().contains(want), "{}", r[0]);
        }
        let r = s.handle(json!({"id": 1, "method": "globe/format", "params": {"text": src, "blankAroundSections": false}}));
        let out = r[0]["result"].as_str().unwrap();
        assert!(out.contains("  Real x;\nequation\n  x = 1;"), "{out}");
        assert!(
            out.contains("annotation(experiment(StopTime = 1), Documentation(info = \"i\"));"),
            "{out}"
        );
    }

    #[test]
    fn position_counts_utf16_units() {
        // 「日本語」は UTF-8 で 3 バイト、UTF-16 で 1 単位。絵文字は UTF-16 で 2 単位
        let text = "// 日本語😀x\nmodel A end A;";
        let x = text.find('x').unwrap() as u32;
        assert_eq!(position(text, x), Position::new(0, 3 + 3 + 2));
        assert_eq!(
            position(text, text.find("model").unwrap() as u32),
            Position::new(1, 0)
        );
        // 文字の途中は手前に寄せ、範囲外は末尾
        assert_eq!(position(text, 4), Position::new(0, 3));
        assert_eq!(position(text, 9999).line, 1);
    }

    #[test]
    fn offset_is_the_inverse_of_position() {
        let text = "// 日本語😀x\nmodel A end A;";
        for (i, _) in text.char_indices() {
            assert_eq!(offset(text, position(text, i as u32)), i);
        }
        assert_eq!(
            offset(text, Position::new(0, 999)),
            text.find('\n').unwrap()
        );
        assert_eq!(offset(text, Position::new(9, 0)), text.len());
    }

    #[test]
    fn uri_to_path() {
        assert_eq!(uri_path("file:///home/a%20b/X.mo"), "/home/a b/X.mo");
        assert_eq!(uri_path("file:///C:/x/X.mo"), "C:/x/X.mo");
        assert_eq!(uri_path("untitled:Untitled-1"), "untitled:Untitled-1");
    }

    #[test]
    fn diagnostic_mapping_keeps_code_notes_and_range() {
        let text = "// 日本語\nmodel A end A;";
        let mut d = Diagnostic::error("GM-E6001", globe_mode::Stage::S6, "壊れている");
        d.range = Some(globe_mode_core::TextRange { start: 0, end: 2 });
        d.notes = vec!["補足".into()];
        let l = lsp_diagnostic(&d, text);
        assert_eq!(l.code, Some(NumberOrString::String("GM-E6001".into())));
        assert_eq!(l.message, "壊れている\n補足");
        assert_eq!(l.severity, Some(DiagnosticSeverity::ERROR));
        assert_eq!(
            l.range,
            Range::new(Position::new(0, 0), Position::new(0, 2))
        );
        d.range = None;
        assert_eq!(lsp_diagnostic(&d, text).range, Range::default());
    }

    #[test]
    fn server_answers_open_symbol_hover_and_unknown() {
        let mut s = Server::new(&[]).unwrap();
        let uri = "file:///tmp/A.mo";
        let out = s.handle(
            json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": uri, "languageId": "modelica", "version": 1,
            "text": "model A\n  Real x(start = 1);\nequation\n  der(x) = -x;\nend A;\n"}}}),
        );
        assert_eq!(out[0]["method"], "textDocument/publishDiagnostics");
        // 警告と情報は出るが、誤り（severity 1）は無い
        let diags = out[0]["params"]["diagnostics"].as_array().unwrap();
        assert!(!diags.is_empty() && diags.iter().all(|d| d["severity"] != 1));
        let sym = s.handle(json!({"id": 1, "method": "textDocument/documentSymbol", "params": {"textDocument": {"uri": uri}}}));
        assert_eq!(sym[0]["result"][0]["name"], "A");
        assert_eq!(sym[0]["result"][0]["children"][0]["name"], "x");
        let h = s.handle(json!({"id": 2, "method": "textDocument/hover", "params": {"textDocument": {"uri": uri}, "position": {"line": 0, "character": 7}}}));
        assert_eq!(h[0]["result"]["contents"]["value"], "**model A**");
        let h = s.handle(json!({"id": 3, "method": "textDocument/hover", "params": {"textDocument": {"uri": uri}, "position": {"line": 9, "character": 0}}}));
        assert_eq!(h[0]["result"], Value::Null);
        assert_eq!(
            s.handle(json!({"id": 4, "method": "foo/bar"}))[0]["error"]["code"],
            -32601
        );
        assert!(s.handle(json!({"method": "foo/bar"})).is_empty());
    }

    #[test]
    fn connect_with_different_types_is_a_warning() {
        let mut s = Server::new(&[]).unwrap();
        let src = "connector Pin\n  Real v;\n  flow Real i;\nend Pin;\n\
                   connector Port\n  Real T;\n  flow Real Q;\nend Port;\n\
                   model R\n  Pin p;\n  Port h;\nend R;\n\
                   model C\n  R a;\n  R b;\nequation\n  connect(a.p, b.p);\n  connect(a.p, b.h);\nend C;\n";
        let out = s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "A.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let d: Vec<_> = out[0]["params"]["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["code"] == "GM-L0005")
            .collect();
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0]["severity"], 2);
        assert_eq!(d[0]["range"]["start"]["line"], 17); // 2 本目の connect
        assert!(d[0]["message"].as_str().unwrap().contains("Port"));
    }

    /// S173: 検査の応答の `can_force`、`force: true` の実行（RPC で通る）
    #[test]
    fn force_runs_an_over_determined_initialization() {
        let mut s = Server::new(&[]).unwrap();
        let src = "model Over\n  Real x(start = 1, fixed = true);\ninitial equation\n  x = 1;\nequation\n  der(x) = -x;\nend Over;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "A.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "globe/check", "params": {"model": "Over"}}));
        assert_eq!(r[0]["result"]["can_force"], true, "{}", r[0]);
        // S184: 結果の 1 行は応答の `summary`
        assert!(
            r[0]["result"]["summary"]
                .as_str()
                .unwrap()
                .starts_with("Over: NG（S8 "),
            "{}",
            r[0]
        );
        let mut run = |force: bool| {
            s.handle(
                json!({"id": 2, "method": "globe/simulate", "params": {"request": {
            "model": "Over", "force": force, "no_csv": true}}}),
            )
        };
        let refused = run(false);
        assert_eq!(refused[0]["result"]["can_force"], true, "{}", refused[0]);
        let forced = run(true);
        assert!(
            forced[0]["result"]["final"]["x"].is_number(),
            "{}",
            forced[0]
        );
        assert!(forced[0]["result"].get("can_force").is_none());
        assert!(
            refused[0]["result"]["summary"]
                .as_str()
                .unwrap()
                .contains("force で強行できる）。最初の error: GM-E8001 "),
            "{}",
            refused[0]
        );
    }

    #[test]
    fn custom_requests_check_simulate_and_graph() {
        let mut s = Server::new(&[]).unwrap();
        let src = "connector Pin\n  Real v;\n  flow Real i;\nend Pin;\n\
                   model R\n  Pin p;\n  Pin n;\nequation\n  p.v - n.v = p.i;\n  p.i + n.i = 0;\nend R;\n\
                   model C\n  R a;\n  R b;\nequation\n  connect(a.n, b.p);\nend C;\n\
                   model D\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -x;\nend D;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "A.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "globe/check", "params": {"model": "D"}}));
        assert_eq!(r[0]["result"]["model"], "D");
        assert_eq!(r[0]["result"]["passed"], true);
        let r = s.handle(
            json!({"id": 2, "method": "globe/simulate", "params": {"request": {
            "model": "D", "settings": {"stop_time": 1.0}, "no_csv": true}}}),
        );
        assert_eq!(r[0]["result"]["ok"], true, "{}", r[0]);
        let x = r[0]["result"]["final"]["x"].as_f64().unwrap();
        assert!((x - (-1f64).exp()).abs() < 1e-2, "x = {x}");
        let r = s.handle(
            json!({"id": 4, "method": "globe/simulateColumns", "params": {"request": {
            "model": "D", "settings": {"stop_time": 1.0}}}}),
        );
        let res = &r[0]["result"];
        assert_eq!(res["response"]["ok"], true, "{}", r[0]);
        assert!(res["response"]["csv"].is_null());
        assert_eq!(res["layout"]["names"], json!(["time", "x"]));
        assert_eq!(res["layout"]["defaults"], json!(["x"])); // S190
        let cols = res["columns"].as_array().unwrap();
        let n = res["layout"]["points"].as_u64().unwrap() as usize;
        assert!(n > 1 && cols.iter().all(|c| c.as_array().unwrap().len() == n));
        assert_eq!(cols[1][n - 1].as_f64().unwrap(), x);
        let r = s.handle(
            json!({"id": 3, "method": "globe/graph", "params": {"model": "C", "depth": 1}}),
        );
        assert_eq!(
            r[0]["result"]["edges"].as_array().unwrap().len(),
            1,
            "{}",
            r[0]
        );
        // S322: 複数ソルバ。逐次と並列で同じ最終値、比較つき、実行ごとの列
        for parallel in [false, true] {
            let r = s.handle(
                json!({"id": 5, "method": "globe/simulateMany", "params": {"request": {
                "model": "D", "settings": {"stop_time": 1.0, "tolerance": 1e-9, "max_order": 3},
                "solvers": ["bdf", "esdirk34", "tsit45"], "parallel": parallel,
                "compare": {"threshold_exp": 4}}}}),
            );
            let res = &r[0]["result"];
            assert_eq!(res["response"]["ok"], true, "{}", r[0]);
            assert_eq!(res["response"]["comparison"]["passed"], true, "{}", r[0]);
            assert!(
                res["response"]["comparison"]["pairs"][0]["max_rel"].is_number(),
                "{}",
                r[0]
            );
            let runs = res["response"]["runs"].as_array().unwrap();
            assert_eq!(runs.len(), 3);
            assert_eq!(runs[0]["solver"], "bdf");
            assert_eq!(runs[0]["notes"].as_array().unwrap().len(), 1); // 最大次数は bdf では使わない
            let cols = res["columns"].as_array().unwrap();
            assert_eq!(cols.len(), 3);
            assert_eq!(cols[2]["layout"]["names"], json!(["time", "x"]));
        }
        // 読めない params は -32602、モデルが無ければ -32000、通知（id 無し）には何も返さない
        for (method, params, code) in [
            ("globe/check", json!({}), -32602),
            ("globe/simulate", json!({"request": {"nope": 1}}), -32602),
            (
                "globe/simulateColumns",
                json!({"request": {"nope": 1}}),
                -32602,
            ),
            (
                "globe/simulateMany",
                json!({"request": {"model": "D"}}),
                -32602,
            ),
            ("globe/graph", json!({"model": "Nope"}), -32000),
        ] {
            let r = s.handle(json!({"id": 9, "method": method, "params": params}));
            assert_eq!(r[0]["error"]["code"], code, "{method}: {}", r[0]);
        }
        assert!(
            s.handle(json!({"method": "globe/check", "params": {}}))
                .is_empty()
        );
    }

    #[test]
    fn export_fmu_writes_the_source_fmu() {
        let mut s = Server::new(&[]).unwrap();
        let src = "model Decay\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -x;\nend Decay;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "Decay.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let dir = std::env::temp_dir().join(format!("globe-lsp-fmu-{}", std::process::id()));
        let out = dir.to_string_lossy().to_string();
        std::fs::create_dir_all(&dir).unwrap();
        let r = s.handle(json!({"id": 1, "method": "globe/exportFmu",
            "params": {"model": "Decay", "outDir": out}}));
        let path = PathBuf::from(r[0]["result"]["path"].as_str().unwrap());
        assert_eq!(path, dir.join("Decay-fmi2.fmu"));
        assert!(path.is_file());
        assert!(dir.join("Decay/modelDescription.xml").is_file());
        let r = s.handle(json!({"id": 2, "method": "globe/exportFmu",
            "params": {"model": "Nope", "outDir": out}}));
        assert_eq!(r[0]["error"]["code"], -32000);
        let r =
            s.handle(json!({"id": 3, "method": "globe/exportFmu", "params": {"model": "Decay"}}));
        assert_eq!(r[0]["error"]["code"], -32602);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// S239: `runtime` が通る。p5a・p5b 以外は -32602。p5b は `runtimeLib`（ここでは中身は何でもよい）を zip に入れる
    /// （cargo は要らない）。共有ライブラリの無いパスは -32000。この版に P5b が無ければ -32000。
    #[test]
    fn export_fmu_passes_the_runtime() {
        let mut s = Server::new(&[]).unwrap();
        let src = "model Decay\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -x;\nend Decay;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "Decay.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let dir = std::env::temp_dir().join(format!("globe-lsp-p5b-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.to_string_lossy().to_string();
        let call = |s: &mut Server, p: Value| {
            s.handle(json!({"id": 1, "method": "globe/exportFmu", "params": p}))
        };
        let r = call(
            &mut s,
            json!({"model": "Decay", "outDir": out, "runtime": "p6"}),
        );
        assert_eq!(r[0]["error"]["code"], -32602);
        let lib = dir.join("fake_runtime.so");
        std::fs::write(&lib, b"not a real library").unwrap();
        let r = call(
            &mut s,
            json!({"model": "Decay", "outDir": out, "runtime": "p5b", "runtimeLib": lib}),
        );
        if cfg!(feature = "fmu-p5b") {
            let path = PathBuf::from(r[0]["result"]["path"].as_str().unwrap());
            assert_eq!(path, dir.join("Decay-p5b-fmi2.fmu"));
            assert!(dir.join("Decay-p5b/resources/Decay.mo").is_file());
            let r = call(
                &mut s,
                json!({"model": "Decay", "outDir": out, "runtime": "p5b", "runtimeLib": dir.join("none")}),
            );
            assert_eq!(r[0]["error"]["code"], -32000);
        } else {
            assert_eq!(r[0]["error"]["code"], -32000);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tunable_parameters_are_listed() {
        let mut s = Server::new(&[]).unwrap();
        let src = "model D\n  parameter Real k(unit = \"1/s\") = 1 \"rate\";\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -k * x;\nend D;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "D.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(
            json!({"id": 1, "method": "globe/tunableParameters", "params": {"model": "D"}}),
        );
        let p = &r[0]["result"]["parameters"][0];
        assert_eq!(
            (p["name"].as_str(), p["default"].as_f64()),
            (Some("k"), Some(1.0)),
            "{}",
            r[0]
        );
        assert_eq!(p["unit"], "1/s");
        assert_eq!(p["description"], "rate");
        let r = s.handle(
            json!({"id": 2, "method": "globe/tunableParameters", "params": {"model": "Nope"}}),
        );
        assert_eq!(r[0]["error"]["code"], -32000);
    }

    #[test]
    fn blt_is_served_in_solving_order() {
        // S262: globe/blt。x' = -x は大きさ 1 のブロックだけ、検査が通らなければ -32000
        let mut s = Server::new(&[]).unwrap();
        let src = "model D\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -x;\nend D;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "D.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "globe/blt", "params": {"model": "D"}}));
        let b = &r[0]["result"]["blocks"];
        assert_eq!(b[0]["size"], 1, "{}", r[0]);
        assert_eq!(b[0]["algebraic_loop"], false);
        assert_eq!(b[0]["variables"][0], "der(x)");
        let r = s.handle(json!({"id": 2, "method": "globe/blt", "params": {"model": "Nope"}}));
        assert_eq!(r[0]["error"]["code"], -32000);
        let r = s.handle(json!({"id": 3, "method": "globe/blt", "params": {}}));
        assert_eq!(r[0]["error"]["code"], -32602);
    }

    #[test]
    fn stages_are_served() {
        // S282: globe/stages。x' = -x は index 1、検査が通らなければ -32000
        let mut s = Server::new(&[]).unwrap();
        let src = "model D\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -x;\nend D;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "D.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "globe/stages", "params": {"model": "D"}}));
        assert_eq!(r[0]["result"]["index"]["index"], 1, "{}", r[0]);
        let r = s.handle(json!({"id": 2, "method": "globe/stages", "params": {"model": "Nope"}}));
        assert_eq!(r[0]["error"]["code"], -32000);
        let r = s.handle(json!({"id": 3, "method": "globe/stages", "params": {}}));
        assert_eq!(r[0]["error"]["code"], -32602);
    }

    #[test]
    fn declared_parameters_are_listed() {
        // S248: 部品ごとの入れ子の名前・型・修飾で変えた既定値・単位
        let mut s = Server::new(&[]).unwrap();
        let src = "model P\n  parameter Real k(unit = \"1/s\") = 1;\n  parameter Boolean on = true;\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -k * x;\nend P;\nmodel T\n  P c(k = 5, on = false);\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "globe/parameters", "params": {"model": "T"}}));
        let ps = r[0]["result"]["parameters"].as_array().unwrap();
        let get = |n: &str| {
            ps.iter()
                .find(|p| p["name"] == n)
                .unwrap_or_else(|| panic!("{n}: {}", r[0]))
        };
        assert_eq!(
            (get("c.k")["type"].as_str(), get("c.k")["value"].as_f64()),
            (Some("Real"), Some(5.0))
        );
        assert_eq!(get("c.k")["unit"], "1/s");
        assert_eq!(
            (get("c.on")["type"].as_str(), get("c.on")["value"].as_f64()),
            (Some("Boolean"), Some(0.0))
        );
        let r =
            s.handle(json!({"id": 2, "method": "globe/parameters", "params": {"model": "Nope"}}));
        assert_eq!(r[0]["error"]["code"], -32000);
    }

    #[test]
    fn linearize_returns_state_space() {
        // S260: der(x) = -k x + u, y = x
        let mut s = Server::new(&[]).unwrap();
        let src = "model L\n  parameter Real k = 2;\n  input Real u;\n  output Real y;\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -k * x + u;\n  y = x;\nend L;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "L.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "globe/linearize", "params": {"model": "L", "parameters": {"k": 3}}}));
        let a = r[0]["result"]["A"][0][0]
            .as_f64()
            .unwrap_or_else(|| panic!("{}", r[0]));
        assert!((a + 3.0).abs() < 1e-6, "{a}");
        assert_eq!(r[0]["result"]["u"], json!(["u"]));
        let r =
            s.handle(json!({"id": 2, "method": "globe/linearize", "params": {"model": "Nope"}}));
        assert_eq!(r[0]["error"]["code"], -32000);
        // S288 (#104): 型の違う parameters・time は既定値で線形化せず -32602
        for p in [
            json!({"model": "L", "parameters": {"k": "3"}}),
            json!({"model": "L", "time": "1"}),
            json!({"model": "L", "parameters": [1]}),
        ] {
            let r = s.handle(json!({"id": 3, "method": "globe/linearize", "params": p}));
            assert_eq!(r[0]["error"]["code"], -32602, "{p}: {}", r[0]);
        }
    }

    #[test]
    fn solvers_and_experiment() {
        let mut s = Server::new(&[]).unwrap();
        let r = s.handle(json!({"id": 1, "method": "globe/solvers"}));
        let all = r[0]["result"].as_array().unwrap();
        assert!(
            all.iter()
                .any(|e| e["name"] == "dopri45" && e["status"]["kind"] == "available")
        );
        let src = "model E\n  Real x(start = 1, fixed = true);\nequation\n  der(x) = -x;\n  annotation(experiment(StopTime = 3, Tolerance = 1e-5));\nend E;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "E.mo", "languageId": "modelica", "version": 1, "text": src}}}),
        );
        let r = s.handle(json!({"id": 2, "method": "globe/check", "params": {"model": "E"}}));
        let e = &r[0]["result"]["experiment"];
        assert_eq!(
            (e["stop_time"].as_f64(), e["tolerance"].as_f64()),
            (Some(3.0), Some(1e-5)),
            "{}",
            r[0]
        );
        assert!(e["interval"].is_null());
    }

    #[test]
    fn library_tree_and_source() {
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let r = s.handle(json!({"id": 1, "method": "globe/libraryTree", "params": {"prefix": ""}}));
        assert_eq!(r[0]["result"][0]["path"], "GlobeModeValidation", "{}", r[0]);
        let r = s.handle(json!({"id": 2, "method": "globe/libraryTree", "params": {"prefix": "GlobeModeValidation.Simulation"}}));
        assert!(
            r[0]["result"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["name"] == "Decay" && e["kind"] == "model"),
            "{}",
            r[0]
        );
        let model = "GlobeModeValidation.Simulation.Decay";
        let r =
            s.handle(json!({"id": 3, "method": "globe/librarySource", "params": {"path": model}}));
        let (file, text) = (
            r[0]["result"]["file"].as_str().unwrap(),
            r[0]["result"]["text"].as_str().unwrap(),
        );
        assert!(
            file.ends_with("Decay.mo") && text.contains("model Decay"),
            "{}",
            r[0]
        );
        // 開くとライブラリの同じファイルを差し替える（検査が通る）
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": file, "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let r = s.handle(json!({"id": 4, "method": "globe/check", "params": {"model": model}}));
        assert_eq!(r[0]["result"]["passed"], true, "{}", r[0]);
        let r =
            s.handle(json!({"id": 5, "method": "globe/librarySource", "params": {"path": "Nope"}}));
        assert_eq!(r[0]["error"]["code"], -32000);
        // S167: ファイルの中の入れ子のクラスも木の子になり、検索で見つかる。開くのは定義するファイル
        let r = s.handle(json!({"id": 6, "method": "globe/libraryTree", "params": {"prefix": "GlobeModeValidation.Components"}}));
        let names: Vec<_> = r[0]["result"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap())
            .collect();
        assert!(
            names.contains(&"Resistor") && names.contains(&"Switch"),
            "{names:?}"
        );
        let r = s.handle(
            json!({"id": 7, "method": "globe/librarySearch", "params": {"query": "resis"}}),
        );
        let hit = &r[0]["result"][0];
        assert_eq!(
            hit["path"], "GlobeModeValidation.Components.Resistor",
            "{}",
            r[0]
        );
        assert!(
            hit["file"].as_str().unwrap().ends_with("Components.mo"),
            "{hit}"
        );
        let r = s.handle(
            json!({"id": 8, "method": "globe/librarySource", "params": {"path": hit["path"]}}),
        );
        assert!(
            r[0]["result"]["text"]
                .as_str()
                .unwrap()
                .contains("model Resistor"),
            "{}",
            r[0]
        );
        // S186: 入れ子のクラスを開くとき、宣言の行（0 始まり）が range で分かる。1 行目ではない
        let text = r[0]["result"]["text"].as_str().unwrap();
        let line = r[0]["result"]["range"]["start"]["line"].as_u64().unwrap() as usize;
        assert!(
            line > 0 && text.lines().nth(line).unwrap().contains("model Resistor"),
            "{}",
            r[0]
        );
        let r = s.handle(json!({"id": 9, "method": "globe/librarySearch", "params": {"query": 1}}));
        assert_eq!(r[0]["error"]["code"], -32602);
    }

    #[test]
    fn config_file_at_the_root_drives_lint_and_formatting() {
        let dir = std::env::temp_dir().join(format!("globe-lsp-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let toml = dir.join("globe-mode.toml");
        std::fs::write(
            &toml,
            "[fmt]\nindent = 4\n[lint]\ndisable = [\"GM-L0003\", \"class-name-pascal-case\"]\n",
        )
        .unwrap();
        let mut s = Server::new(&[]).unwrap();
        let init = s.handle(json!({"id": 0, "method": "initialize", "params": {"rootPath": dir}}));
        assert_eq!(init.len(), 1, "{init:?}");
        let uri = "file:///tmp/C.mo";
        let text = "model C\nReal x;\nend C;\n";
        let out = s.handle(json!({"method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "text": text}}}));
        assert!(!out[0].to_string().contains("GM-L0003"), "{}", out[0]);
        // エディタの tabSize 2 より設定ファイルの indent 4
        let f = s.handle(json!({"id": 1, "method": "textDocument/formatting", "params": {"textDocument": {"uri": uri}, "options": {"tabSize": 2}}}));
        assert!(
            f[0]["result"][0]["newText"]
                .as_str()
                .unwrap()
                .contains("\n    Real x;"),
            "{}",
            f[0]
        );
        // S143: UI 向けの globe/format・globe/lint も、params に indent が無ければ設定ファイル、あればそれを採る
        let f = s.handle(json!({"id": 2, "method": "globe/format", "params": {"text": text}}));
        assert!(
            f[0]["result"].as_str().unwrap().contains("\n    Real x;"),
            "{}",
            f[0]
        );
        // S214: 設定ファイルがあれば params の indent（VS Code は常に tabSize を送る）より設定が勝つ
        let f = s.handle(
            json!({"id": 3, "method": "globe/format", "params": {"text": text, "indent": 2}}),
        );
        assert!(
            f[0]["result"].as_str().unwrap().contains("\n    Real x;"),
            "{}",
            f[0]
        );
        // 設定ファイルが無ければ params の indent（ブラウザ版の UI）
        let mut bare = Server::new(&[]).unwrap();
        let f = bare.handle(
            json!({"id": 3, "method": "globe/format", "params": {"text": text, "indent": 3}}),
        );
        assert!(
            f[0]["result"].as_str().unwrap().contains("\n   Real x;"),
            "{}",
            f[0]
        );
        let l = s.handle(
            json!({"id": 4, "method": "globe/lint", "params": {"text": "model c\nend c;\n"}}),
        );
        assert_eq!(l[0]["result"], json!([]), "{}", l[0]);
        // 誤りを書いて読み直すと showMessage で知らせ、既定に戻る
        std::fs::write(&toml, "[fmt]\nindnt = 4\n").unwrap();
        let out = s.handle(
            json!({"method": "workspace/didChangeConfiguration", "params": {"settings": {}}}),
        );
        assert_eq!(out[0]["method"], "window/showMessage");
        assert!(out[1].to_string().contains("GM-L0003"), "{}", out[1]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `workspace/didChangeWatchedFiles`（VS Code の拡張が `globe-mode.toml` の変更で送る）でも設定を読み直す
    #[test]
    fn watched_config_file_change_reloads_the_config() {
        let dir = std::env::temp_dir().join(format!("globe-lsp-watched-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let toml = dir.join("globe-mode.toml");
        std::fs::write(&toml, "[fmt]\nindent = 4\n").unwrap();
        let mut s = Server::new(&[]).unwrap();
        s.handle(json!({"id": 0, "method": "initialize", "params": {"rootPath": dir}}));
        let uri = "file:///tmp/W.mo";
        let text = "model W\nReal x;\nend W;\n";
        s.handle(json!({"method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "text": text}}}));
        let fmt = |s: &mut Server| {
            s.handle(json!({"id": 1, "method": "textDocument/formatting", "params": {"textDocument": {"uri": uri}, "options": {"tabSize": 8}}}))
                [0]["result"][0]["newText"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert!(fmt(&mut s).contains("\n    Real x;"));
        std::fs::write(&toml, "[fmt]\nindent = 2\n").unwrap();
        s.handle(
            json!({"method": "workspace/didChangeWatchedFiles", "params": {"changes": [
            {"uri": format!("file://{}", toml.display()), "type": 2}]}}),
        );
        let after = fmt(&mut s);
        assert!(
            after.contains("\n  Real x;") && !after.contains("\n    Real x;"),
            "{after}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// ライブラリのファイルの編集で捨てたライブラリの木を、そのファイルの inlayHint のためだけには作り直さない
    /// （打鍵のたびに MSL 全体の読み直しで単一のスレッドが止まる）。ほかの文書の inlayHint は今までどおり作って出す
    #[test]
    fn inlay_hints_do_not_rebuild_a_library_dropped_by_an_edit() {
        let dir = scratch_dir("inlay-dropped");
        let lib = dir.join("Lib");
        std::fs::create_dir_all(&lib).unwrap();
        let file = lib.join("package.mo");
        let src = "package Lib\n  function f\n    input Real a;\n    output Real y = a;\n  end f;\nend Lib;\n";
        std::fs::write(&file, src).unwrap();
        let fp = file.display().to_string();
        let mut s = Server::new(std::slice::from_ref(&dir)).unwrap();
        let send = |s: &mut Server, method: &str, uri: &str, text: &str| {
            s.handle(json!({"method": method, "params": {"textDocument": {
                "uri": uri, "languageId": "modelica", "version": 1, "text": text},
                "contentChanges": [{"text": text}]}}))
        };
        send(&mut s, "textDocument/didOpen", &fp, src);
        send(
            &mut s,
            "textDocument/didOpen",
            "T.mo",
            "model T\n  Real x = Lib.f(1);\n  Real = ;\nend T;\n",
        );
        let hints_of = |s: &mut Server, uri: &str| {
            s.handle(json!({"id": 1, "method": "textDocument/inlayHint", "params": {
                "textDocument": {"uri": uri},
                "range": {"start": {"line": 0, "character": 0}, "end": {"line": 3, "character": 0}}}}))
                .remove(0)["result"]
                .clone()
        };
        // まだ作っていない: 作って出す
        assert!(s.lib.is_none());
        assert_eq!(hints_of(&mut s, "T.mo").as_array().unwrap().len(), 1);
        assert!(s.lib.is_some());
        // ライブラリのファイルの編集で捨てる。そのファイルの inlayHint は作り直さず空
        send(&mut s, "textDocument/didChange", &fp, src);
        assert!(s.lib.is_none());
        assert_eq!(hints_of(&mut s, &fp), json!([]));
        assert!(s.lib.is_none());
        // ほかの文書の inlayHint は作り直して出す
        assert_eq!(hints_of(&mut s, "T.mo").as_array().unwrap().len(), 1);
        assert!(s.lib.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// S313: `[check] frontend = "native"` なら診断を自前の段で出す（断る形は `GM-U0006`）。無ければ Rumoca のまま。
    #[test]
    fn config_frontend_native_drives_diagnostics() {
        let dir = std::env::temp_dir().join(format!("globe-lsp-native-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let toml = dir.join("globe-mode.toml");
        let uri = "file:///tmp/E.mo";
        let text = "model E\n  extends Real;\nend E;\n";
        let open = |s: &mut Server| {
            s.handle(json!({"id": 0, "method": "initialize", "params": {"rootPath": dir}}));
            s.handle(json!({"method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "text": text}}}))
        };
        std::fs::write(&toml, "[check]\nfrontend = \"native\"\n").unwrap();
        let mut s = Server::new(&[]).unwrap();
        let out = open(&mut s);
        assert!(out[0].to_string().contains("GM-U0006"), "{}", out[0]);
        // S350: `globe/check` も frontend を省けばこの設定に従い（応答の frontend が native）、選べば選んだ方
        let mut check = |params: Value| {
            s.handle(json!({"id": 1, "method": "globe/check", "params": params}))
                .remove(0)["result"]
                .clone()
        };
        if cfg!(feature = "native") {
            assert_eq!(check(json!({"model": "E"}))["frontend"], "native");
        }
        let rumoca = check(json!({"model": "E", "frontend": "rumoca"}));
        assert!(
            rumoca["passed"] == true && rumoca.get("frontend").is_none(),
            "{rumoca}"
        );
        std::fs::write(&toml, "[fmt]\nindent = 2\n").unwrap();
        let out = open(&mut Server::new(&[]).unwrap());
        assert!(!out[0].to_string().contains("GM-U0006"), "{}", out[0]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// S349: `globe/check` は `params.frontend` で自前の段（native）を選べる。無ければ設定か Rumoca、知らない名前・文字列でない値は -32602。
    #[test]
    fn check_selects_the_frontend() {
        let mut s = Server::new(&[]).unwrap();
        let text = "model E\n  extends Real;\nend E;\n";
        s.handle(json!({"method": "textDocument/didOpen", "params": {"textDocument": {"uri": "E.mo", "text": text}}}));
        let mut check = |params: Value| {
            s.handle(json!({"id": 1, "method": "globe/check", "params": params}))
                .remove(0)
        };
        // 組み込みの型を継承する `extends Real` は Rumoca が通し、自前の段は GM-U0006 で断る
        assert_eq!(check(json!({"model": "E"}))["result"]["passed"], true);
        assert_eq!(
            check(json!({"model": "E", "frontend": "rumoca"}))["result"]["passed"],
            true
        );
        let native = check(json!({"model": "E", "frontend": "native"}));
        assert_eq!(native["result"]["passed"], false, "{native}");
        if cfg!(feature = "native") {
            assert_eq!(native["result"]["frontend"], "native", "{native}"); // S350: 使った方を応答が言う（Rumoca では出ない）
        }
        assert!(native.to_string().contains("GM-U0006"), "{native}");
        for bad in [json!("nope"), json!(1)] {
            let r = check(json!({"model": "E", "frontend": bad}));
            assert_eq!(r["error"]["code"], -32602, "{r}");
        }
    }

    /// 文書を開き、`needle` の `k` 文字目に置いたカーソルで `method` を頼む。
    fn ask_at(
        s: &mut Server,
        uri: &str,
        text: &str,
        method: &str,
        needle: &str,
        k: usize,
    ) -> Value {
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": uri, "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let pos = position(text, (text.find(needle).unwrap() + k) as u32);
        s.handle(
            json!({"id": 1, "method": method, "params": {"textDocument": {"uri": uri},
            "position": pos, "context": {"includeDeclaration": true}}}),
        )
        .remove(0)
    }

    #[test]
    fn definition_of_a_type_and_a_component_in_the_same_document() {
        let mut s = Server::new(&[]).unwrap();
        let init = s.handle(json!({"id": 0, "method": "initialize", "params": {}}));
        assert_eq!(
            init[0]["result"]["capabilities"]["definitionProvider"],
            true
        );
        assert_eq!(
            init[0]["result"]["capabilities"]["referencesProvider"],
            true
        );
        let uri = "file:///tmp/D.mo";
        let text = "package D\n  connector Pin\n    Real v;\n    flow Real i;\n  end Pin;\n  model M\n    Pin p;\n  equation\n    p.v = 0;\n  end M;\nend D;\n";
        // 型 Pin の上 → connector Pin の範囲
        let r = ask_at(&mut s, uri, text, "textDocument/definition", "Pin p;", 1);
        assert_eq!(r["result"]["uri"], uri, "{r}");
        assert_eq!(
            r["result"]["range"]["start"],
            json!({"line": 1, "character": 12}),
            "{r}"
        );
        // p.v の v → Pin の部品 v
        let r = ask_at(&mut s, uri, text, "textDocument/definition", "p.v =", 2);
        assert_eq!(
            r["result"]["range"]["start"],
            json!({"line": 2, "character": 9}),
            "{r}"
        );
        // 予約語や数は null
        let r = ask_at(&mut s, uri, text, "textDocument/definition", "= 0", 2);
        assert_eq!(r["result"], Value::Null, "{r}");
    }

    #[test]
    fn definition_into_another_file_of_the_library() {
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let uri = "file:///tmp/T.mo";
        let text = "model T\n  import GlobeModeValidation.Components;\n  Components.Resistor r1;\nequation\n  r1.p.v = 0;\nend T;\n";
        let r = ask_at(
            &mut s,
            uri,
            text,
            "textDocument/definition",
            "Resistor r1",
            1,
        );
        let u = r["result"]["uri"].as_str().unwrap_or_default();
        assert!(
            u.starts_with("file://") && u.ends_with("/Components.mo"),
            "{r}"
        );
        assert_eq!(r["result"]["range"]["start"]["line"], 19, "{r}");
        // r1.p の p は extends TwoPin の先の部品
        let r = ask_at(&mut s, uri, text, "textDocument/definition", "r1.p.v", 3);
        assert_eq!(
            r["result"]["range"]["start"],
            json!({"line": 6, "character": 19}),
            "{r}"
        );
    }

    /// S296: 読めない文書（ほかの行に誤り・`end` の前で切れている）でも、型名・部品の続きの定義ジャンプとホバーが自前の構文と名前解決で答える。
    #[test]
    fn definition_and_hover_in_a_broken_document_via_the_tolerant_syntax() {
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let uri = "file:///tmp/Broken.mo";
        let text = "model Other
  Real = ;
end Other;
model T
  import GlobeModeValidation.Components;
  Components.Resistor r1;
equation
  connect(r1.p.v, r1.n.v);
  r1.p.v = 0;
";
        let line = |r: &Value| r["result"]["range"]["start"]["line"].clone();
        // 型名は Components.mo の `model Resistor`（正常な文書の試験と同じ行）
        let r = ask_at(
            &mut s,
            uri,
            text,
            "textDocument/definition",
            "Resistor r1",
            1,
        );
        let u = r["result"]["uri"].as_str().unwrap_or_default();
        assert!(u.ends_with("/Components.mo"), "{r}");
        assert_eq!(line(&r), 19, "{r}");
        // `r1.p.v` の p は TwoPin の部品（正常な文書の試験と同じ位置）、v はそのコネクタの部品
        let r = ask_at(
            &mut s,
            uri,
            text,
            "textDocument/definition",
            "r1.p.v = 0",
            3,
        );
        assert_eq!(
            r["result"]["range"]["start"],
            json!({"line": 6, "character": 19}),
            "{r}"
        );
        let r = ask_at(
            &mut s,
            uri,
            text,
            "textDocument/definition",
            "r1.p.v = 0",
            5,
        );
        assert!(
            r["result"]["uri"]
                .as_str()
                .unwrap_or_default()
                .ends_with("/Connectors.mo"),
            "{r}"
        );
        // ホバーは宣言の行（`textDocument/hover` は太字、`globe/hover` は文字列）
        let h = ask_at(&mut s, uri, text, "textDocument/hover", "Resistor r1", 1);
        assert!(
            h["result"]["contents"]["value"]
                .as_str()
                .unwrap_or_default()
                .contains("model Resistor"),
            "{h}"
        );
        let h = ask_at(&mut s, uri, text, "textDocument/hover", "r1.p.v = 0", 3);
        assert!(
            h["result"]["contents"]["value"]
                .as_str()
                .unwrap_or_default()
                .contains("p"),
            "{h}"
        );
        // `end` の前で切れていても同じ
        let cut = "model T\n  import GlobeModeValidation.Components;\n  Components.Resistor r1;\nequation\n  r1.p.v";
        let r = ask_at(&mut s, uri, cut, "textDocument/definition", "r1.p.v", 3);
        assert_eq!(
            r["result"]["range"]["start"],
            json!({"line": 6, "character": 19}),
            "{r}"
        );
    }

    /// S345: 補完の `a.`・定義ジャンプ・ホバーが、差し替えた後の型（`class extends` の `TS`・`extends B(redeclare T x)` の部品）を引く。
    /// 読めない文書は自前の名前解決（S279・S296）、読める文書はアウトラインで引けなかった成分参照だけ自前の名前解決で引く。
    #[test]
    fn completion_and_definition_follow_redeclared_types() {
        let dir = scratch_dir("redeclared");
        std::fs::create_dir_all(dir.join("Lib")).unwrap();
        std::fs::write(
            dir.join("Lib/package.mo"),
            "package Lib
  package PM
    replaceable record TS end TS;
    replaceable partial model BP TS state; end BP;
  end PM;
  package Simple
    extends PM;
    redeclare record extends TS Real T; end TS;
    redeclare model extends BP Real x = state.T; end BP;
  end Simple;
  model Port Real p; end Port;
  model PortX
    extends Port;
    Real hot;
  end PortX;
  model Base replaceable Port port; end Base;
end Lib;
",
        )
        .unwrap();
        let mut s = Server::new(std::slice::from_ref(&dir)).unwrap();
        let labels = |r: &Value| -> Vec<String> {
            r["result"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["label"].as_str().unwrap().to_string())
                .collect()
        };
        // 補完（別の行にも誤りがある書きかけ）: 差し替えた `PortX` の `hot` と受け継いだ `p`、`class extends` で差し替えた `TS` の `T`
        let text = "model M\n  extends Lib.Base(redeclare Lib.PortX port);\n  Real = ;\nequation\n  port.\nend M;\n";
        let r = ask_at(
            &mut s,
            "M.mo",
            text,
            "textDocument/completion",
            "port.\n",
            5,
        );
        assert_eq!(labels(&r), ["hot", "p"], "{r}");
        let text =
            "within Lib.Simple;\nmodel M\n  extends BP;\n  Real = ;\nequation\n  state.\nend M;\n";
        let r = ask_at(
            &mut s,
            "S.mo",
            text,
            "textDocument/completion",
            "state.\n",
            6,
        );
        assert_eq!(labels(&r), ["T"], "{r}");
        // 読める文書（カーソルの行だけ書きかけ）でも、今の道は既定の空の `TS` で 0 件なので自前の道に回って同じ
        let text = "within Lib.Simple;\nmodel M3\n  extends BP;\nequation\n  state.\nend M3;\n";
        let r = ask_at(
            &mut s,
            "S3.mo",
            text,
            "textDocument/completion",
            "state.\n",
            6,
        );
        assert_eq!(labels(&r), ["T"], "{r}");
        // 定義ジャンプとホバー: `PortX` の `Real hot;`（0 始まりで 13 行目）。読める文書も、読めない文書も
        let valid = "model N\n  extends Lib.Base(redeclare Lib.PortX port);\nequation\n  port.hot = 0;\nend N;\n";
        for (uri, text) in [
            ("N.mo", valid.to_string()),
            ("N2.mo", format!("{valid}Real = ;\n")),
        ] {
            let r = ask_at(&mut s, uri, &text, "textDocument/definition", "port.hot", 6);
            assert_eq!(r["result"]["range"]["start"]["line"], 13, "{uri}: {r}");
        }
        // ホバー: 書きかけの文書は `textDocument/hover`、読める文書の名前のホバーは UI 向けの `globe/hover`（`textDocument/hover` はクラスの見出し）
        let h = ask_at(
            &mut s,
            "N2.mo",
            &format!("{valid}Real = ;\n"),
            "textDocument/hover",
            "port.hot",
            6,
        );
        assert!(
            h["result"]["contents"]["value"]
                .as_str()
                .unwrap_or_default()
                .contains("hot"),
            "{h}"
        );
        let h = s.handle(json!({"id": 2, "method": "globe/hover", "params": {"file": "N.mo", "line": 3, "character": 9}}));
        assert!(
            h[0]["result"]["contents"]
                .as_str()
                .unwrap_or_default()
                .contains("hot"),
            "{h:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn globe_definition_returns_the_target_file_text() {
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let text = "model T\n  import GlobeModeValidation.Components;\n  Components.Resistor r1;\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let ask = |s: &mut Server, line: u32, character: u32| {
            s.handle(json!({"id": 1, "method": "globe/definition",
                "params": {"file": "T.mo", "line": line, "character": character}}))
                .remove(0)["result"]
                .clone()
        };
        let r = ask(&mut s, 2, 15); // Resistor
        assert!(
            r["file"].as_str().unwrap().ends_with("Components.mo"),
            "{r}"
        );
        assert!(r["text"].as_str().unwrap().contains("Resistor"), "{r}");
        assert_eq!(r["range"]["start"]["line"], 19, "{r}");
        assert_eq!(ask(&mut s, 0, 0), Value::Null); // 予約語 model
    }

    #[test]
    fn globe_hover_returns_the_declaration_and_description() {
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let text = "model T\n  import GlobeModeValidation.Components;\n  Components.Resistor r1;\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let r = s
            .handle(json!({"id": 1, "method": "globe/hover",
                "params": {"file": "T.mo", "line": 2, "character": 15}}))
            .remove(0)["result"]
            .clone();
        assert!(r["contents"].as_str().unwrap().contains("Resistor"), "{r}");
        assert_eq!(r["range"]["start"]["line"], 2, "{r}");
    }

    #[test]
    fn documentation_is_served_for_the_library_and_the_cursor_class() {
        // S232: クラス名ならライブラリのファイルから、空なら開いている文書の行・列のクラスから。クラスが無ければ null
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let text = "model T\n  Real x;\nequation\n  der(x) = 1;\n  annotation(Documentation(info = \"<p>\\\"T\\\"</p>\", revisions = \"r\"));\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut doc = |params: Value| {
            s.handle(json!({"id": 1, "method": "globe/documentation", "params": params}))
                .remove(0)["result"]
                .clone()
        };
        let pkg = doc(json!({"class": "GlobeModeValidation"}));
        assert!(
            pkg["info"]
                .as_str()
                .unwrap()
                .contains("<code>Connectors</code>"),
            "{pkg}"
        );
        let t = doc(json!({"file": "T.mo", "line": 3, "character": 2}));
        assert_eq!(
            (
                t["class"].as_str(),
                t["info"].as_str(),
                t["revisions"].as_str()
            ),
            (Some("T"), Some("<p>\"T\"</p>"), Some("r")),
            "{t}"
        );
        assert_eq!(doc(json!({"class": "Nope"})), Value::Null);
        assert_eq!(
            doc(json!({"file": "T.mo", "line": 9, "character": 0})),
            Value::Null
        );
        assert_eq!(doc(json!({})), Value::Null);
    }

    #[test]
    fn icon_is_served_for_the_cursor_class_with_the_base_layered() {
        // S244: globe/icon。文書のクラスはカーソルで、基底クラス（ライブラリ）のアイコンを 1 段重ねる。クラスが無ければ null
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let text = "model T\n  Real x;\nequation\n  der(x) = 1;\n  annotation(Icon(graphics = {Rectangle(extent = {{-10, -10}, {10, 10}}, fillColor = {1, 2, 3}, fillPattern = FillPattern.Solid), Text(extent = {{-10, 10}, {10, 20}}, textString = \"%name\")}));\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut icon = |params: Value| {
            s.handle(json!({"id": 1, "method": "globe/icon", "params": params}))
                .remove(0)["result"]
                .clone()
        };
        let t = icon(json!({"file": "T.mo", "line": 3, "character": 2}));
        assert_eq!(t["class"], "T", "{t}");
        assert_eq!(t["extent"], json!([-100.0, -100.0, 100.0, 100.0]));
        assert_eq!(t["shapes"][0]["kind"], "rect", "{t}");
        assert_eq!(t["shapes"][0]["fill"], json!([1, 2, 3]));
        assert_eq!(t["shapes"][1]["text"], "T");
        assert_eq!(icon(json!({"class": "Nope"})), Value::Null);
        assert_eq!(
            icon(json!({"file": "T.mo", "line": 9, "character": 0})),
            Value::Null
        );
        assert_eq!(icon(json!({})), Value::Null);
    }

    #[test]
    fn anim3d_without_shape_columns_is_empty_and_bad_params_are_refused() {
        // S395: globe/anim3d。Shape の列が無ければコンパイルせず空、model・names の型が違えば -32602
        let mut s = Server::new(&[]).unwrap();
        let mut call = |params: Value| {
            s.handle(json!({"id": 1, "method": "globe/anim3d", "params": params}))
                .remove(0)
        };
        let r = call(json!({"model": "M", "names": ["time", "x"]}));
        assert_eq!(
            r["result"],
            json!({"model": "M", "bodies": [], "skipped": 0}),
            "{r}"
        );
        assert_eq!(call(json!({"names": []}))["error"]["code"], -32602);
        assert_eq!(
            call(json!({"model": "M", "names": 3}))["error"]["code"],
            -32602
        );
    }

    #[test]
    fn diagram_is_served_with_parts_and_connections() {
        // S245: globe/diagram。部品の型は文書のクラスから、connect の線は Line か中心どうし。クラスが無ければ null
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Icon1 a annotation(Placement(transformation(extent = {{-10, -10}, {10, 10}})));\n  Icon1 b annotation(Placement(transformation(extent = {{-10, -10}, {10, 10}}, origin = {50, 0})));\nequation\n  connect(a.p, b.p);\nend T;\nmodel Icon1\n  annotation(Icon(graphics = {Rectangle(extent = {{-100, -100}, {100, 100}})}));\nend Icon1;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut dg = |params: Value| {
            s.handle(json!({"id": 1, "method": "globe/diagram", "params": params}))
                .remove(0)["result"]
                .clone()
        };
        let d = dg(json!({"file": "T.mo", "line": 4, "character": 2}));
        assert_eq!(d["class"], "T", "{d}");
        assert_eq!(d["parts"].as_array().unwrap().len(), 2, "{d}");
        assert_eq!(d["parts"][1]["shapes"][0]["kind"], "rect", "{d}");
        assert_eq!(
            d["connections"][0]["line"]["points"],
            json!([[0.0, 0.0], [50.0, 0.0]])
        );
        assert_eq!(dg(json!({"class": "Nope"})), Value::Null);
        assert_eq!(dg(json!({})), Value::Null);
    }

    #[test]
    fn move_part_returns_a_text_edit_for_the_origin() {
        // S250: globe/movePart。origin の `{…}` を書き換える TextEdit。動かせなければ null
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Box a annotation(Placement(transformation(extent = {{-10, -10}, {10, 10}}, origin = {50, 0})));\n  Box c;\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut mv = |part: &str| {
            s.handle(json!({"id": 1, "method": "globe/movePart", "params": {"file": "T.mo", "class": "T", "part": part, "dx": 2, "dy": -4}}))
                .remove(0)["result"]
                .clone()
        };
        let e = mv("a");
        assert_eq!(e[0]["newText"], "{52, -4}", "{e}");
        assert_eq!(
            e[0]["range"]["start"],
            json!({"line": 1, "character": 86}),
            "{e}"
        );
        assert_eq!(mv("c"), Value::Null, "Placement が無い");
    }

    #[test]
    fn add_connect_returns_a_text_edit_that_appends_to_the_equation_section() {
        // S261: globe/addConnect。equation 節の末尾に connect を足す TextEdit。端が不正なら null
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Box a;\n  Box b;\nequation\n  x = 1;\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut ac = |to: &str| {
            s.handle(json!({"id": 1, "method": "globe/addConnect", "params": {"file": "T.mo", "class": "T", "from": "a.p", "to": to, "points": [[0, 0], [10, 5]]}}))
                .remove(0)["result"]
                .clone()
        };
        let e = ac("b.n");
        assert_eq!(
            e[0]["newText"],
            "\n  connect(a.p, b.n) annotation(Line(points = {{0, 0}, {10, 5}}, color = {0, 0, 255}));",
            "{e}"
        );
        assert_eq!(
            e[0]["range"]["start"],
            json!({"line": 4, "character": 8}),
            "{e}"
        );
        assert_eq!(ac("b.n; x"), Value::Null);
    }

    #[test]
    fn move_and_add_waypoint_return_text_edits() {
        // S299: globe/moveWaypoint は途中の点だけ、globe/addWaypoint は points があれば挿し、無ければ ends と合わせた 3 点を足す
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Box a;\n  Box b;\nequation\n  connect(a.p, b.n) annotation(Line(points = {{0, 0}, {10, 0}, {20, 5}}));\n  connect(a.q, b.q);\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut rpc = |m: &str, p: Value| {
            let mut p = p;
            p["file"] = json!("T.mo");
            p["class"] = json!("T");
            s.handle(json!({"id": 1, "method": m, "params": p}))
                .remove(0)["result"]
                .clone()
        };
        let e = rpc(
            "globe/moveWaypoint",
            json!({"from": "b.n", "to": "a.p", "index": 1, "dx": 2, "dy": -1}),
        );
        assert_eq!(e[0]["newText"], "{12, -1}", "{e}");
        assert_eq!(
            rpc(
                "globe/moveWaypoint",
                json!({"from": "a.p", "to": "b.n", "index": 0, "dx": 2, "dy": 0})
            ),
            Value::Null,
            "端は動かさない"
        );
        let e = rpc(
            "globe/addWaypoint",
            json!({"from": "a.p", "to": "b.n", "index": 2, "x": 15, "y": 5}),
        );
        assert_eq!(e[0]["newText"], "{15, 5}, ", "{e}");
        assert_eq!(
            rpc(
                "globe/addWaypoint",
                json!({"from": "a.q", "to": "b.q", "index": 1, "x": 3, "y": 4})
            ),
            Value::Null,
            "ends が無い"
        );
        let e = rpc(
            "globe/addWaypoint",
            json!({"from": "a.q", "to": "b.q", "index": 1, "x": 3, "y": 4, "ends": [[0, 0], [9, 9]]}),
        );
        assert_eq!(
            e[0]["newText"],
            " annotation(Line(points = {{0, 0}, {3, 4}, {9, 9}}, color = {0, 0, 255}))",
            "{e}"
        );
    }

    #[test]
    fn delete_part_and_delete_connect_return_text_edits() {
        // S281: globe/deletePart は宣言とつながる connect をまとめて、globe/deleteConnect は結線だけ消す。消せなければ null
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Box a annotation(Placement(transformation(extent = {{-10, -10}, {10, 10}})));\n  Box b;\nequation\n  connect(a.p, b.n);\n  connect(b.p, b.n);\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut rpc = |m: &str, p: Value| {
            let mut params = json!({"file": "T.mo", "class": "T"});
            params
                .as_object_mut()
                .unwrap()
                .extend(p.as_object().unwrap().clone());
            s.handle(json!({"id": 1, "method": m, "params": params}))
                .remove(0)["result"]
                .clone()
        };
        let e = rpc("globe/deletePart", json!({"part": "a"}));
        assert_eq!(e.as_array().unwrap().len(), 2, "{e}");
        assert_eq!(
            e[0]["range"],
            json!({"start": {"line": 1, "character": 0}, "end": {"line": 2, "character": 0}}),
            "{e}"
        );
        assert_eq!(
            e[1]["range"],
            json!({"start": {"line": 4, "character": 0}, "end": {"line": 5, "character": 0}}),
            "{e}"
        );
        assert_eq!(e[1]["newText"], "");
        assert_eq!(
            rpc("globe/deletePart", json!({"part": "b"})),
            Value::Null,
            "Placement が無い"
        );
        let e = rpc("globe/deleteConnect", json!({"from": "b.n", "to": "b.p"}));
        assert_eq!(
            e[0]["range"]["start"],
            json!({"line": 5, "character": 0}),
            "{e}"
        );
        assert_eq!(
            rpc("globe/deleteConnect", json!({"from": "a.p", "to": "x.q"})),
            Value::Null
        );
    }

    #[test]
    fn set_modifier_writes_one_edit_and_explains_refusals() {
        // S294: 複数の修飾を順に当てて 1 つの編集（同じ部品でも壊れない）。断れば -32803 に理由、変わらなければ空の配列
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Res a;\n  Res b(R = 1);\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut rpc = |m: Value| {
            s.handle(json!({"id": 1, "method": "globe/setModifier", "params": {"file": "T.mo", "class": "T", "modifiers": m}})).remove(0)
        };
        let r = rpc(json!([{"part": "a", "name": "R", "value": "2"}, {"part": "a", "name": "C", "value": "3"}, {"part": "b", "name": "R", "value": ""}]))["result"].clone();
        assert_eq!(r.as_array().unwrap().len(), 1, "{r}");
        assert_eq!(r[0]["newText"], "(R = 2, C = 3);\n  Res b");
        assert_eq!(
            r[0]["range"]["start"],
            json!({"line": 1, "character": 7}),
            "{r}"
        );
        assert_eq!(
            rpc(json!([{"part": "a", "name": "R", "value": ""}]))["result"],
            json!([])
        );
        let e = rpc(json!([{"part": "a", "name": "x.y", "value": "1"}]));
        assert_eq!(e["error"]["code"], -32803, "{e}");
        assert!(
            e["error"]["message"].as_str().unwrap().contains("入れ子"),
            "{e}"
        );
        assert_eq!(
            rpc(json!([{"part": "a", "name": "R", "value": "1 +)"}]))["error"]["code"],
            -32803
        );
    }

    #[test]
    fn delete_connect_removes_only_the_matching_array_index() {
        // S283: 添字つきの端は添字ごとに別の結線。b[2].p を消しても b[1].p は残る
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Box b[2];\n  Box c;\nequation\n  connect(b[1].p, c.n);\n  connect(b[2].p, c.n);\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let e = s
            .handle(json!({"id": 1, "method": "globe/deleteConnect", "params": {"file": "T.mo", "class": "T", "from": "c.n", "to": "b[2].p"}}))
            .remove(0)["result"]
            .clone();
        assert_eq!(e.as_array().unwrap().len(), 1, "{e}");
        assert_eq!(
            e[0]["range"]["start"],
            json!({"line": 5, "character": 0}),
            "{e}"
        );
    }

    #[test]
    fn add_part_returns_a_text_edit_after_the_last_declaration() {
        // S265: globe/addPart。最後の宣言の後に部品の宣言を足す TextEdit。名前の重複は 1 を付け、型が名前でなければ null
        let mut s = Server::new(&[]).unwrap();
        let text = "model T\n  Box box;\nequation\n  x = 1;\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let mut ap = |ty: &str| {
            s.handle(json!({"id": 1, "method": "globe/addPart", "params": {"file": "T.mo", "class": "T", "type": ty, "x": 11, "y": -5}}))
                .remove(0)["result"]
                .clone()
        };
        let e = ap("L.Box");
        assert_eq!(
            e[0]["newText"],
            "\n  L.Box box1 annotation(Placement(transformation(origin = {12, -6}, extent = {{-10, -10}, {10, 10}})));",
            "{e}"
        );
        assert_eq!(
            e[0]["range"]["start"],
            json!({"line": 1, "character": 10}),
            "{e}"
        );
        assert_eq!(ap("L.Box; x"), Value::Null);
    }

    #[test]
    fn completion_lists_library_children_over_rpc() {
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let text = "model T\n  GlobeModeValidation.Components.\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let labels = |r: Value| -> Vec<String> {
            r["result"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["label"].as_str().unwrap().to_string())
                .collect()
        };
        let ui = s.handle(json!({"id": 1, "method": "globe/completion",
            "params": {"file": "T.mo", "line": 1, "character": 33}}));
        let ui = labels(ui[0].clone());
        assert!(ui.contains(&"Resistor".to_string()), "{ui:?}");
        let lsp = s.handle(json!({"id": 2, "method": "textDocument/completion",
            "params": {"textDocument": {"uri": "T.mo"}, "position": {"line": 1, "character": 33}}}));
        assert_eq!(labels(lsp[0].clone()), ui);
    }

    /// 文書を開き、行 `lines`（0 始まり、両端を含む）の範囲の `textDocument/inlayHint` を `(行, 列, ラベル)` で返す。
    fn inlay(s: &mut Server, text: &str, lines: (u32, u32)) -> Vec<(u32, u32, String)> {
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let r = s.handle(json!({"id": 1, "method": "textDocument/inlayHint", "params": {
            "textDocument": {"uri": "T.mo"},
            "range": {"start": {"line": lines.0, "character": 0}, "end": {"line": lines.1 + 1, "character": 0}}}}));
        r[0]["result"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| {
                let p = &h["position"];
                (
                    p["line"].as_u64().unwrap() as u32,
                    p["character"].as_u64().unwrap() as u32,
                    h["label"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn inlay_hints_name_the_positional_arguments_of_a_resolved_function() {
        // S352: `input` の並び（`extends` の基底が先）が名前。書きかけ（最後の行の誤り）でも、名前つき引数・`der`・範囲の外には出ない
        let text = "function f\n  input Real a;\n  input Real b;\n  output Real y = a;\nend f;\n\
function g\n  extends f;\n  input Real c;\nend g;\n\
model T\n  Real x = f(1, 2 * 3);\n  Real z = g(x, -x, f(0, b = 1));\nequation\n  der(x) = f(x, 1);\n  Real = ;\nend T;\n";
        let mut s = Server::new(&[]).unwrap();
        let init = s.handle(json!({"id": 0, "method": "initialize", "params": {}}));
        assert_eq!(init[0]["result"]["capabilities"]["inlayHintProvider"], true);
        let want = |v: &[(u32, u32, &str)]| -> Vec<(u32, u32, String)> {
            v.iter().map(|(l, c, n)| (*l, *c, n.to_string())).collect()
        };
        let all = inlay(&mut s, text, (0, 20));
        assert_eq!(
            all,
            want(&[
                (10, 13, "a:"),
                (10, 16, "b:"),
                (11, 13, "a:"),
                (11, 16, "b:"),
                (11, 20, "c:"),
                (11, 22, "a:"),
                (13, 13, "a:"),
                (13, 16, "b:"),
            ])
        );
        // 範囲（11 行目だけ）の内側だけ
        let one = inlay(&mut s, text, (11, 11));
        assert!(one.len() == 4 && one.iter().all(|h| h.0 == 11), "{one:?}");
    }

    #[test]
    fn inlay_hints_are_silent_when_the_callee_cannot_be_resolved() {
        // 組み込み・未定義・部品・引数が input より多い分には、推測して出さない
        let text = "function f\n  input Real a;\n  output Real y = a;\nend f;\n\
model T\n  Real x;\n  Real y[2];\nequation\n  x = sin(time) + nope(1) + Lib.nope(2) + y(1) + f(1, 2);\nend T;\n";
        let mut s = Server::new(&[]).unwrap();
        assert_eq!(
            inlay(&mut s, text, (0, 10)),
            [(8, 51, "a:".to_string())] // `f(1, 2)` の 1 だけ。2 は input が無い
        );
    }

    #[test]
    fn dot_completion_in_a_broken_document_over_rpc() {
        // S279: ほかの行にも誤りのある書きかけ（`r.`）でも、ライブラリの型のメンバー（受け継ぎを含む）が出る。2 回目はライブラリを作り直さない
        let lib =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Modelica/GlobeModeValidation");
        let mut s = Server::new(std::slice::from_ref(&lib)).unwrap();
        let text = "model T\n  Real = ;\n  GlobeModeValidation.Components.Resistor r;\nequation\n  r.\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        for _ in 0..2 {
            let r = s.handle(json!({"id": 1, "method": "textDocument/completion",
                "params": {"textDocument": {"uri": "T.mo"}, "position": {"line": 4, "character": 4}}}));
            let got: Vec<&str> = r[0]["result"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["label"].as_str().unwrap())
                .collect();
            for want in ["R", "p", "n"] {
                assert!(got.contains(&want), "{want} in {got:?}");
            }
        }
        assert!(s.lib.is_some());
    }

    #[test]
    fn completion_is_incomplete_only_when_the_limit_cuts() {
        // S198: 200 件で切ったら `isIncomplete: true`、打ち足して絞れば false（配列ではなく CompletionList）
        let mut s = Server::new(&[]).unwrap();
        let comps: String = (0..250).map(|i| format!("  Real x{i:03};\n")).collect();
        let text = format!("model T\n{comps}  Real \nend T;\n");
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let ask = |s: &mut Server, method: &str, word: &str| {
            let line = 251; // `  Real ` の行
            let mut text = text.clone();
            text.insert_str(text.find("  Real \n").unwrap() + 7, word);
            s.handle(json!({"method": "textDocument/didChange", "params": {"textDocument": {"uri": "T.mo"},
                "contentChanges": [{"text": text}]}}));
            s.handle(json!({"id": 1, "method": method, "params": {"file": "T.mo", "textDocument": {"uri": "T.mo"},
                "line": line, "character": 7 + word.len(), "position": {"line": line, "character": 7 + word.len()}}}))
                .remove(0)["result"]
                .clone()
        };
        for m in ["globe/completion", "textDocument/completion"] {
            let r = ask(&mut s, m, "");
            assert_eq!(r["isIncomplete"], true, "{m}");
            assert_eq!(r["items"].as_array().unwrap().len(), 200);
            let r = ask(&mut s, m, "x24");
            assert_eq!(r["isIncomplete"], false, "{m}");
            assert!(
                r["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|i| i["label"] == "x249")
            );
        }
        // 開いていない文書も同じ形
        let r = s.handle(json!({"id": 2, "method": "textDocument/completion", "params": {"textDocument": {"uri": "none.mo"}, "position": {"line": 0, "character": 0}}}));
        assert_eq!(r[0]["result"], json!({"isIncomplete": false, "items": []}));
    }

    /// 一時ディレクトリ（テストごとに別の名前）。
    fn scratch_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("globe-lsp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// S368: UI の `globe/references` は、ライブラリ（`-L`）のクラスの参照を `library: true` で足す（見るだけ）。`globe/rename` は変えず、定義が別のファイルなら断る。
    #[test]
    fn globe_references_list_library_hits_but_rename_leaves_them() {
        let dir = scratch_dir("ui-library-refs");
        let lib = dir.join("Lib");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(
            lib.join("package.mo"),
            "package Lib\n  model R\n  end R;\n  model U\n    R r;\n  end U;\nend Lib;\n",
        )
        .unwrap();
        let mut s = Server::new(std::slice::from_ref(&dir)).unwrap();
        s.handle(json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": "model T\n  Lib.R r;\nend T;\n"}}}));
        let at = |s: &mut Server, m: &str| {
            s.handle(json!({"id": 1, "method": m, "params": {"file": "T.mo", "line": 1, "character": 7, "newName": "Q"}})).remove(0)
        };
        let refs = at(&mut s, "globe/references")["result"].clone();
        let all = refs.as_array().unwrap();
        assert_eq!(
            all.iter().filter(|l| l["uri"] == "T.mo").count(),
            1,
            "{refs}"
        );
        let lib_hits: Vec<_> = all.iter().filter(|l| l["library"] == true).collect();
        assert!(
            lib_hits.len() >= 2
                && lib_hits
                    .iter()
                    .all(|l| l["uri"].as_str().unwrap().starts_with("file://")),
            "{refs}"
        );
        assert_eq!(at(&mut s, "globe/rename")["error"]["code"], -32803); // 別のファイルで定義されたクラス
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// S372 (#141): UI がライブラリのファイル（`-L` の下）をタブで開いて didOpen しても、そこで宣言した継承の部品の `globe/rename` は断る
    /// （自分のタブだけが書き換わって宣言と食い違わない）。参照には出る。ライブラリのタブからのリネームも断る。
    #[test]
    fn globe_rename_refuses_a_component_declared_in_an_open_library_tab() {
        let dir = scratch_dir("ui-library-tab");
        let lib = dir.join("Lib");
        std::fs::create_dir_all(&lib).unwrap();
        let (file, text) = (
            lib.join("package.mo"),
            "package Lib\n  partial model SISO\n    Real u;\n  end SISO;\nend Lib;\n",
        );
        std::fs::write(&file, text).unwrap();
        let mut s = Server::new(std::slice::from_ref(&dir)).unwrap();
        let open = |s: &mut Server, uri: &str, text: &str| {
            s.handle(
                json!({"method": "textDocument/didOpen", "params": {"textDocument": {
                "uri": uri, "languageId": "modelica", "version": 1, "text": text}}}),
            );
        };
        open(
            &mut s,
            "T.mo",
            "model T\n  extends Lib.SISO;\nequation\n  u = 1;\nend T;\n",
        );
        let ask = |s: &mut Server, m: &str, f: &str, line: u32, ch: u32| {
            s.handle(json!({"id": 1, "method": m, "params": {"file": f, "line": line, "character": ch, "newName": "v"}})).remove(0)
        };
        assert_eq!(
            ask(&mut s, "globe/rename", "T.mo", 3, 2)["error"]["code"],
            -32803
        ); // ライブラリのタブを開く前から断る
        let name = file.display().to_string(); // `globe/librarySource` の `file`
        open(&mut s, &name, text);
        let e = ask(&mut s, "globe/rename", "T.mo", 3, 2);
        assert_eq!(e["error"]["code"], -32803, "{e}");
        assert!(
            e["error"]["message"]
                .as_str()
                .unwrap()
                .contains("ライブラリのファイル"),
            "{e}"
        );
        assert_eq!(
            ask(&mut s, "globe/references", "T.mo", 3, 2)["result"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            ask(&mut s, "globe/rename", &name, 2, 9)["error"]["code"],
            -32803
        ); // ライブラリのタブの上から
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn library_file_changed_on_disk_is_reread() {
        // S198: scratch に読んだライブラリのファイルがディスクで変わったら、次の要求で読み直す（古い範囲で本文を切らない）
        let dir = scratch_dir("stale");
        let lib = dir.join("Lib");
        std::fs::create_dir_all(&lib).unwrap();
        let file = lib.join("package.mo");
        std::fs::write(&file, "package Lib\n  model R\n  end R;\nend Lib;\n").unwrap();
        let mut s = Server::new(std::slice::from_ref(&dir)).unwrap();
        let text = "model T\n  Lib.R r;\nend T;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": "T.mo", "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let hover = |s: &mut Server| {
            s.handle(json!({"id": 1, "method": "globe/hover", "params": {"file": "T.mo", "line": 1, "character": 7}}))
                .remove(0)["result"]["contents"]
                .clone()
        };
        assert_eq!(hover(&mut s), "model R");
        let more = format!(
            "{}package Lib\n  model R\n  end R;\nend Lib;\n",
            "// padding\n".repeat(5)
        );
        std::fs::write(&file, more).unwrap();
        let t = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(t)
            .unwrap();
        assert_eq!(hover(&mut s), "model R");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn editing_an_open_library_file_refreshes_tolerant_definition() {
        // #107: 読めない文書の定義は自前の木（`lib`）を使う。開いているライブラリのファイルを didChange したら作り直す
        let dir = scratch_dir("tolerant-edit");
        let lib = dir.join("Lib");
        std::fs::create_dir_all(&lib).unwrap();
        let file = lib.join("package.mo");
        let src = "package Lib\n  model A\n  end A;\nend Lib;\n";
        std::fs::write(&file, src).unwrap();
        let (fp, uri) = (file.display().to_string(), "T.mo");
        let mut s = Server::new(std::slice::from_ref(&dir)).unwrap();
        let open = |s: &mut Server, method: &str, uri: &str, text: &str| {
            s.handle(json!({"method": method, "params": {"textDocument": {
                "uri": uri, "languageId": "modelica", "version": 1, "text": text},
                "contentChanges": [{"text": text}]}}))
        };
        open(&mut s, "textDocument/didOpen", &fp, src);
        open(
            &mut s,
            "textDocument/didOpen",
            uri,
            "model T\n  Lib.A a;\n  Real = ;\nend T;\n",
        );
        let line = |s: &mut Server| {
            s.handle(
                json!({"id": 1, "method": "textDocument/definition", "params": {
                "textDocument": {"uri": uri}, "position": {"line": 1, "character": 6}}}),
            )
            .remove(0)["result"]
                .to_string()
        };
        assert!(line(&mut s).contains(r#""line":1"#), "{}", line(&mut s));
        open(
            &mut s,
            "textDocument/didChange",
            &fp,
            &format!("\n\n\n\n\n{src}"),
        );
        assert!(line(&mut s).contains(r#""line":6"#), "{}", line(&mut s));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn editing_an_open_library_file_refreshes_with_relative_library_path() {
        // #115: `--library` が相対パスでも、木のファイル名（文字列のまま）と開いた文書の絶対パスが同じファイルだと分かる
        let dir = scratch_dir("tolerant-edit-rel");
        let lib = dir.join("Lib");
        std::fs::create_dir_all(&lib).unwrap();
        let file = lib.join("package.mo");
        let src = "package Lib\n  model A\n  end A;\nend Lib;\n";
        std::fs::write(&file, src).unwrap();
        let up = "../".repeat(std::env::current_dir().unwrap().components().count() - 1);
        let rel = PathBuf::from(format!("{up}{}", dir.strip_prefix("/").unwrap().display()));
        let (fp, uri) = (file.display().to_string(), "T.mo");
        let mut s = Server::new(&[rel]).unwrap();
        let open = |s: &mut Server, method: &str, uri: &str, text: &str| {
            s.handle(json!({"method": method, "params": {"textDocument": {
                "uri": uri, "languageId": "modelica", "version": 1, "text": text},
                "contentChanges": [{"text": text}]}}))
        };
        open(&mut s, "textDocument/didOpen", &fp, src);
        open(
            &mut s,
            "textDocument/didOpen",
            uri,
            "model T\n  Lib.A a;\n  Real = ;\nend T;\n",
        );
        let line = |s: &mut Server| {
            s.handle(
                json!({"id": 1, "method": "textDocument/definition", "params": {
                "textDocument": {"uri": uri}, "position": {"line": 1, "character": 6}}}),
            )
            .remove(0)["result"]
                .to_string()
        };
        assert!(line(&mut s).contains(r#""line":1"#), "{}", line(&mut s));
        open(
            &mut s,
            "textDocument/didChange",
            &fp,
            &format!("\n\n\n\n\n{src}"),
        );
        assert!(line(&mut s).contains(r#""line":6"#), "{}", line(&mut s));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_uri_makes_relative_paths_absolute() {
        // #118: 相対のライブラリのパスが `file:///data/msl/...`（存在しない）にならない
        assert_eq!(
            same_path_key(&uri_path(&file_uri("rel/A b.mo"))),
            same_path_key("rel/A b.mo")
        );
        assert_eq!(file_uri("/x/y.mo"), "file:///x/y.mo");
        assert_eq!(file_uri("C:\\x\\y.mo"), "file:///C:/x/y.mo");
    }

    #[cfg(windows)]
    #[test]
    fn same_path_key_ignores_separator_and_drive_case() {
        assert_eq!(same_path_key("C:\\lib\\A.mo"), same_path_key("c:/lib/A.mo"));
    }

    #[test]
    fn class_rename_refuses_what_the_disk_would_contradict() {
        // S198: M.mo の model M はファイル名に対応する。ほかのファイルが参照していれば別名のファイルでも断る
        let dir = scratch_dir("rename");
        let (m, foo, other) = (dir.join("M.mo"), dir.join("Foo.mo"), dir.join("Other.mo"));
        std::fs::write(&m, "model M\nend M;\n").unwrap();
        std::fs::write(&foo, "model Q\nend Q;\n").unwrap();
        std::fs::write(&other, "model Other\n  Q q;\nend Other;\n").unwrap();
        let mut s = Server::new(&[]).unwrap();
        s.handle(json!({"id": 0, "method": "initialize", "params": {"rootUri": file_uri(&dir.display().to_string())}}));
        let open = |s: &mut Server, p: &PathBuf, text: &str| {
            s.handle(json!({"method": "textDocument/didOpen", "params": {"textDocument": {
                "uri": file_uri(&p.display().to_string()), "languageId": "modelica", "version": 1, "text": text}}}))
        };
        open(&mut s, &m, "model M\nend M;\n");
        open(&mut s, &foo, "model Q\nend Q;\n");
        let ask = |s: &mut Server, method: &str, p: &PathBuf| {
            let uri = file_uri(&p.display().to_string());
            s.handle(json!({"id": 1, "method": method, "params": {"textDocument": {"uri": uri}, "file": uri,
                "position": {"line": 0, "character": 7}, "line": 0, "character": 7, "newName": "N"}}))
                .remove(0)
        };
        for method in ["textDocument/rename", "textDocument/prepareRename"] {
            let r = ask(&mut s, method, &m);
            assert_eq!(r["error"]["code"], -32803, "{method}: {r}");
            assert!(
                r["error"]["message"].as_str().unwrap().contains("M.mo"),
                "{r}"
            );
        }
        // S230: 開いていない Other.mo の参照は断る理由でなく、changes に入る
        let r = ask(&mut s, "textDocument/rename", &foo);
        let changes = r["result"]["changes"].as_object().unwrap();
        assert_eq!(changes.len(), 2, "{r}");
        assert!(changes.keys().any(|k| k.ends_with("/Other.mo")), "{r}");
        assert!(ask(&mut s, "textDocument/prepareRename", &foo)["result"].is_object());
        std::fs::remove_file(&other).unwrap();
        assert_eq!(
            ask(&mut s, "textDocument/rename", &foo)["result"]["changes"]
                .as_object()
                .unwrap()
                .len(),
            1
        );
        // UI の `globe/rename` はメモリ上の文書なので、ディスクを見ない（S368: 開いている文書の `changes`。開いていない Other.mo は入らない）
        assert_eq!(
            ask(&mut s, "globe/rename", &m)["result"]["changes"]
                .as_object()
                .unwrap()
                .len(),
            1
        );
        // 開いていない文書: references は空、リネームは断る
        let r = s.handle(json!({"id": 5, "method": "globe/references", "params": {"file": "none.mo", "line": 0, "character": 0}}));
        assert_eq!(r[0]["result"], json!([]));
        let r = s.handle(json!({"id": 6, "method": "globe/rename", "params": {"file": "none.mo", "line": 0, "character": 0, "newName": "x"}}));
        assert_eq!(r[0]["error"]["code"], -32803);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn references_in_the_same_class() {
        let mut s = Server::new(&[]).unwrap();
        let uri = "file:///tmp/R.mo";
        let text = "model R\n  Real x;\n  Real xx;\nequation\n  der(x) = -x + xx;\nend R;\n";
        let r = ask_at(&mut s, uri, text, "textDocument/references", "x;", 0);
        let lines: Vec<_> = r["result"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["range"]["start"]["line"].clone())
            .collect();
        assert_eq!(lines, [json!(1), json!(4), json!(4)], "{r}");
    }

    #[test]
    fn rename_edits_and_refusals_over_rpc() {
        let mut s = Server::new(&[]).unwrap();
        let uri = "file:///tmp/R.mo";
        let text = "model R\n  Real x;\n  Real xx;\nequation\n  der(x) = -x + xx;\nend R;\n";
        let init = s.handle(json!({"id": 0, "method": "initialize", "params": {}}));
        assert_eq!(
            init[0]["result"]["capabilities"]["renameProvider"],
            json!({"prepareProvider": true})
        );
        let r = ask_at(&mut s, uri, text, "textDocument/rename", "x;", 0);
        assert!(
            r["error"].is_object(),
            "newName が無いので識別子でない: {r}"
        );
        let mut ask = |method: &str, new: &str| {
            s.handle(json!({"id": 9, "method": method, "params": {"file": uri, "textDocument": {"uri": uri},
                "position": {"line": 1, "character": 7}, "line": 1, "character": 7, "newName": new}}))
                .remove(0)
        };
        assert_eq!(
            ask("globe/references", "")["result"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        let edits = ask("globe/rename", "pos")["result"].clone(); // S368: `textDocument/rename` と同じ `{changes}`
        assert_eq!(
            edits["changes"][uri].as_array().unwrap().len(),
            3,
            "{edits}"
        );
        let w = ask("textDocument/rename", "pos")["result"].clone();
        assert_eq!(w, edits, "{w}");
        for (new, why) in [("1a", "識別子"), ("end", "予約語"), ("xx", "既に")] {
            let e = ask("globe/rename", new);
            assert_eq!(e["error"]["code"], -32803, "{e}");
            assert!(e["error"]["message"].as_str().unwrap().contains(why), "{e}");
        }
    }

    /// S170: UI のモデル名の候補。開いた文書の model・block（partial は除く）の修飾名
    #[test]
    fn models_over_rpc() {
        let mut s = Server::new(&[]).unwrap();
        let uri = "file:///tmp/M.mo";
        let text = "model A\nend A;\npartial model P\nend P;\nblock B\nend B;\n";
        s.handle(
            json!({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": uri, "languageId": "modelica", "version": 1, "text": text}}}),
        );
        let r = s
            .handle(json!({"id": 3, "method": "globe/models", "params": {"file": uri}}))
            .remove(0);
        assert_eq!(r["result"], json!(["A", "B"]), "{r}");
    }

    /// S222: 結果のファイル（MAT v4 と CSV）を、`globe/simulateColumns` と同じ形の列で返す。
    #[test]
    fn read_results_over_rpc() {
        let mut s = Server::new(&[]).unwrap();
        let mat = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../globe-mode-sim/tests/data/omc_decay_res.mat"
        );
        let r = s.handle(json!({"id": 1, "method": "globe/readResults", "params": {"path": mat}}));
        let res = &r[0]["result"];
        assert_eq!(res["layout"]["names"][0], "time", "{}", r[0]);
        assert!(
            res["parameters"].as_array().is_some_and(|p| !p.is_empty()
                && p.iter()
                    .all(|x| x["name"].is_string() && x["value"].is_number())),
            "{}",
            r[0]
        ); // S236
        let n = res["layout"]["points"].as_u64().unwrap() as usize;
        assert!(
            n > 1
                && res["columns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|c| c.as_array().unwrap().len() == n)
        );
        let csv = std::env::temp_dir().join(format!("gm-lsp-read-{}.csv", std::process::id()));
        std::fs::write(&csv, "time,x\n0,1\n1,0.5\n").unwrap();
        let r = s.handle(json!({"id": 2, "method": "globe/readResults", "params": {"path": csv}}));
        assert_eq!(
            r[0]["result"]["layout"]["names"],
            json!(["time", "x"]),
            "{}",
            r[0]
        );
        assert_eq!(r[0]["result"]["layout"]["defaults"], json!(["x"]));
        assert_eq!(r[0]["result"]["columns"][1], json!([1.0, 0.5]));
        assert_eq!(r[0]["result"]["parameters"], json!([])); // CSV にパラメータは無い
        std::fs::remove_file(&csv).unwrap();
        for (params, code) in [
            (json!({}), -32602),
            (json!({"path": "/nonexistent/a.csv"}), -32000),
        ] {
            let r = s.handle(json!({"id": 3, "method": "globe/readResults", "params": params}));
            assert_eq!(r[0]["error"]["code"], code, "{}", r[0]);
        }
    }

    /// S229: `globe/fmuInfo`・`globe/fmuRun` の params の誤り（-32602）と、読めない FMU（fmuInfo の -32000）。
    /// **成功と fmuRun の -32000 は書かない**: ワーカーは `current_exe()` で、この試験ではテストのバイナリ（`fmu __worker` を
    /// 引数にしたテストの絞り込みで自分を再び起動する）。それらは `globe` を起動する globe-mode-cli の `tests/lsp.rs`。
    #[cfg(feature = "fmu-import")]
    #[test]
    fn fmu_requests_reject_bad_params_over_rpc() {
        let mut s = Server::new(&[]).unwrap();
        let bad = |s: &mut Server, method: &str, params: Value, code: i64| {
            let r = s.handle(json!({"id": 1, "method": method, "params": params}));
            assert_eq!(r[0]["error"]["code"], code, "{method} {params}: {}", r[0]);
        };
        bad(&mut s, "globe/cosim", json!({}), -32602); // S277（読めない path の -32000 は tests/lsp.rs）
        for method in ["globe/fmuInfo", "globe/fmuRun"] {
            bad(&mut s, method, json!({}), -32602);
            bad(&mut s, method, json!({"path": 1}), -32602);
        }
        let path = json!("/nonexistent/a.fmu");
        bad(&mut s, "globe/fmuInfo", json!({"path": path}), -32000);
        bad(
            &mut s,
            "globe/fmuRun",
            json!({"path": path, "request": {"nope": 1}}),
            -32602,
        );
        bad(
            &mut s,
            "globe/fmuRun",
            json!({"path": path, "request": {"kind": "xx"}}),
            -32602,
        );
    }

    /// S166: クラス名の参照・リネーム・prepareRename。S368: UI の `globe/*` も、ほかの開いた文書の参照を一覧に含め、リネームの `changes` に入れる。
    #[test]
    fn class_references_rename_and_prepare_over_rpc() {
        let mut s = Server::new(&[]).unwrap();
        let (a, b) = ("file:///tmp/A.mo", "file:///tmp/B.mo");
        let ta = "model Base
  Real x;
end Base;
model A
  extends Base;
  Base b;
end A;
";
        let tb = "model B
  Base c;
end B;
";
        for (u, t) in [(a, ta), (b, tb)] {
            s.handle(
                json!({"method": "textDocument/didOpen", "params": {"textDocument": {
                "uri": u, "languageId": "modelica", "version": 1, "text": t}}}),
            );
        }
        let mut ask = |m: &str, line: u32, ch: u32, new: &str| {
            s.handle(json!({"id": 3, "method": m, "params": {"file": a, "textDocument": {"uri": a},
                "position": {"line": line, "character": ch}, "line": line, "character": ch, "newName": new}}))
                .remove(0)
        };
        // Base の宣言の上: textDocument/references は A の 3 箇所 + B の 1 箇所
        let r = ask("textDocument/references", 4, 11, "");
        let uris: Vec<_> = r["result"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["uri"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(uris.iter().filter(|u| *u == a).count(), 4, "{r}"); // 宣言・end・extends・型
        assert_eq!(uris.iter().filter(|u| *u == b).count(), 1, "{r}");
        // S368: UI の `globe/references` も同じ（開いている文書の全部。`{uri, range}`）
        let g = ask("globe/references", 4, 11, "")["result"].clone();
        assert_eq!(g.as_array().unwrap().len(), 5, "{g}");
        assert_eq!(
            g.as_array()
                .unwrap()
                .iter()
                .filter(|l| l["uri"] == b)
                .count(),
            1,
            "{g}"
        );
        let p = ask("textDocument/prepareRename", 4, 11, "");
        assert_eq!(
            p["result"]["start"],
            json!({"line": 4, "character": 10}),
            "{p}"
        );
        // S368: UI の `globe/rename` は B の参照も同じ `changes` に入れる（以前は断った）。`textDocument/rename` と同じ結果
        let e = ask("globe/rename", 4, 11, "Root")["result"].clone();
        assert_eq!(e["changes"][a].as_array().unwrap().len(), 4, "{e}");
        assert_eq!(e["changes"][b].as_array().unwrap().len(), 1, "{e}");
        assert_eq!(ask("textDocument/rename", 4, 11, "Root")["result"], e);
        // 部品でもクラスでもない所（予約語 model）は prepareRename が断る
        let e = ask("textDocument/prepareRename", 3, 2, "");
        assert_eq!(e["error"]["code"], -32803, "{e}");
        // B の側（別のファイルで定義したクラスの使う側）からは、`rename` が断る（S166）。開いていない文書は参照が空・リネームは断る
        let ask_b = |s: &mut Server, m: &str, file: &str| {
            s.handle(json!({"id": 4, "method": m, "params": {"file": file, "line": 1, "character": 3, "newName": "Root"}}))
                .remove(0)
        };
        assert_eq!(ask_b(&mut s, "globe/rename", b)["error"]["code"], -32803);
        assert_eq!(
            ask_b(&mut s, "globe/references", b)["result"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
        assert_eq!(
            ask_b(&mut s, "globe/references", "none.mo")["result"],
            json!([])
        );
        assert_eq!(
            ask_b(&mut s, "globe/rename", "none.mo")["error"]["code"],
            -32803
        );
    }

    /// S214: 打鍵ごとの didChange が積まれたら、古い版は検査せずに捨て、最後の診断は最新の版のものになる。
    #[test]
    fn queued_did_changes_are_coalesced() {
        fn frame(m: Value) -> Vec<u8> {
            let b = m.to_string();
            format!("Content-Length: {}\r\n\r\n{b}", b.len()).into_bytes()
        }
        let uri = "file:///tmp/Typing.mo";
        let mut input =
            frame(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}));
        input.extend(frame(
            json!({"jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": {"textDocument": {"uri": uri, "text": "model Typing\nend Typing;\n"}}}),
        ));
        // n 回目の版は n 行目に構文の誤り（診断の行で版が分かる）
        const N: usize = 50;
        for n in 1..=N {
            let text = format!("model Typing\n{}x y z\nend Typing;\n", "\n".repeat(n));
            input.extend(frame(
                json!({"jsonrpc": "2.0", "method": "textDocument/didChange",
                "params": {"textDocument": {"uri": uri}, "contentChanges": [{"text": text}]}}),
            ));
        }
        input.extend(frame(json!({"jsonrpc": "2.0", "method": "exit"})));
        let mut out = Vec::new();
        serve(Server::new(&[]).unwrap(), io::Cursor::new(input), &mut out).unwrap();
        let mut rd = io::Cursor::new(out);
        let mut published = Vec::new();
        while let Some(m) = read_message(&mut rd).unwrap() {
            if m["method"] == "textDocument/publishDiagnostics" {
                published.push(m);
            }
        }
        let last = published.last().unwrap();
        assert_eq!(
            last["params"]["diagnostics"][0]["range"]["start"]["line"],
            N + 1,
            "{last}"
        );
        // didOpen の 1 回 + まとめた分。まとめなければ 1 + 50
        assert!(published.len() < N / 2, "{} 回検査した", published.len());
    }

    #[test]
    fn simulate_gets_a_default_wall_budget() {
        let mut r = SimulateRequest::default();
        with_default_budget(&mut r);
        assert_eq!(r.settings.max_wall_seconds, Some(DEFAULT_MAX_WALL_SECONDS));
        r.settings.max_wall_seconds = Some(5.0);
        with_default_budget(&mut r);
        assert_eq!(r.settings.max_wall_seconds, Some(5.0));
    }

    /// S136（ADR-0033）: 読みを別のスレッドにした `serve` を pipe で回す。長い実行の進捗が `$/progress` で届き、
    /// `$/cancelRequest` で止めると、普通の応答に GM-I11004 と途中までの列が載る。
    #[test]
    fn cancel_request_stops_a_long_run_with_partial_columns() {
        const WIGGLE: &str = "model Wiggle Real x(start = 0, fixed = true); equation der(x) = sin(100 * time); end Wiggle;";
        fn send(w: &mut impl Write, m: Value) {
            let b = m.to_string();
            write!(w, "Content-Length: {}\r\n\r\n{b}", b.len()).unwrap();
        }
        let (in_r, mut in_w) = io::pipe().unwrap();
        let (out_r, out_w) = io::pipe().unwrap();
        let server = Server::new(&[]).unwrap();
        let t = thread::spawn(move || serve(server, io::BufReader::new(in_r), out_w));
        let mut out = io::BufReader::new(out_r);
        send(
            &mut in_w,
            json!({"jsonrpc": "2.0", "id": 7, "method": "globe/simulateColumns", "params": {
                "workDoneToken": "run", "request": {"model": "Wiggle", "files": {"Wiggle.mo": WIGGLE},
                "settings": {"solver": "esdirk34", "stop_time": 100000.0, "interval": 1.0}}}}),
        );
        let mut kinds = Vec::new();
        loop {
            let m = read_message(&mut out).unwrap().unwrap();
            assert_eq!(m["method"], "$/progress", "{m}");
            kinds.push(m["params"]["value"]["kind"].clone());
            // 列は出力の点（間隔 1）までなので、t > 1 の report を待ってから止める（それより前だと列は t = 0 の 1 点だけ）
            if m["params"]["value"]["time"]
                .as_f64()
                .is_some_and(|t| t > 1.0)
            {
                assert!(m["params"]["value"]["percentage"].is_number(), "{m}");
                break;
            }
        }
        assert_eq!(kinds[0], "begin");
        send(
            &mut in_w,
            json!({"jsonrpc": "2.0", "method": "$/cancelRequest", "params": {"id": 7}}),
        );
        let r = loop {
            let m = read_message(&mut out).unwrap().unwrap();
            if m["id"] == 7 {
                break m;
            }
            kinds.push(m["params"]["value"]["kind"].clone());
        };
        assert_eq!(kinds.last().unwrap(), "end");
        let res = &r["result"];
        assert_eq!(
            res["response"]["termination"]["kind"], "cancelled",
            "{}",
            res["response"]
        );
        let codes: Vec<_> = res["response"]["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].clone())
            .collect();
        assert!(codes.contains(&json!("GM-I11004")), "{codes:?}");
        let time = res["columns"][0].as_array().unwrap();
        let last = time.last().unwrap().as_f64().unwrap();
        assert!((1.0..100000.0).contains(&last), "{last}");
        // exit で読みのスレッドが抜け、serve が返る
        send(&mut in_w, json!({"jsonrpc": "2.0", "method": "exit"}));
        t.join().unwrap().unwrap();
    }

    /// S384: 入力が終わったら（Desktop を閉じた）、走っている実行を止め、積まれた実行の要求は回さない。
    #[test]
    fn end_of_input_cancels_the_run_and_drops_queued_runs() {
        const WIGGLE: &str = "model Wiggle Real x(start = 0, fixed = true); equation der(x) = sin(100 * time); end Wiggle;";
        fn send(w: &mut impl Write, m: Value) {
            let b = m.to_string();
            write!(w, "Content-Length: {}\r\n\r\n{b}", b.len()).unwrap();
        }
        let run = |id: u32| {
            json!({"jsonrpc": "2.0", "id": id, "method": "globe/simulateColumns", "params": {
                "workDoneToken": "run", "request": {"model": "Wiggle", "files": {"Wiggle.mo": WIGGLE},
                "settings": {"solver": "esdirk34", "stop_time": 100000.0, "interval": 1.0, "max_wall_seconds": 60.0}}}})
        };
        let (in_r, mut in_w) = io::pipe().unwrap();
        let (out_r, out_w) = io::pipe().unwrap();
        let server = Server::new(&[]).unwrap();
        let t = thread::spawn(move || serve(server, io::BufReader::new(in_r), out_w));
        let mut out = io::BufReader::new(out_r);
        send(&mut in_w, run(7));
        // 1 つ目が積分を始めてから、2 つ目を積んで入力を閉じる
        loop {
            let m = read_message(&mut out).unwrap().unwrap();
            if m["params"]["value"]["kind"] == "report" {
                break;
            }
        }
        send(&mut in_w, run(8));
        drop(in_w);
        let mut ids = Vec::new();
        while let Some(m) = read_message(&mut out).unwrap() {
            if m.get("id").is_some() {
                // 積分の前でも後でも、止めた印（GM-I11004）が付く
                assert!(m.to_string().contains("GM-I11004"), "{m}");
                ids.push(m["id"].clone());
            }
        }
        assert_eq!(ids, [json!(7)]);
        t.join().unwrap().unwrap();
    }

    #[test]
    fn frames_are_read_by_content_length() {
        let body = r#"{"id":1,"method":"x"}"#;
        let raw = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        let mut input = raw.as_bytes();
        assert_eq!(read_message(&mut input).unwrap().unwrap()["method"], "x");
        assert!(read_message(&mut input).unwrap().is_none());
    }
}
