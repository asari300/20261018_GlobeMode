/* tslint:disable */
/* eslint-disable */

/**
 * 分割配信のライブラリ（S301）の閉包。`files_json` は名前 → 本文（まだ取っていないファイルは [`tree_stub`] の見出し）。
 * `closure` の答えに見出しのままのファイルが入っていたら、JS はその本文を取って `set_text` で替え、もう一度呼ぶ
 * （本文だけが参照を持つので、取るたびに閉包が広がる）。答えが全部本文になれば、全部読んだときの検査と同じ閉包。
 */
export class LibraryClosure {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * `model` と `user_texts_json`（文字列の配列。作業中の文書の本文）が使うファイルの名前の JSON の配列。
     * `bases_only` なら `extends` の基底だけをたどる（アイコンなど、クラス 1 つの `extends` の鎖だけが要るとき）。
     */
    closure(model: string, user_texts_json: string, bases_only: boolean): string;
    constructor(files_json: string);
    /**
     * ファイル `name` の本文を替える。
     */
    set_text(name: string, text: string): boolean;
}

/**
 * 複数ソルバの実行の結果（S322）。時系列は wasm の中に残し、JS は `layout(run)`・`column(run, i)` で実行ごとの列を受け取る。
 * 使い終わったら `free()`。
 */
export class ManyColumns {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * 実行 `run` の列 `i`（0 が時刻、1 から変数）。範囲外は空。
     */
    column(run: number, i: number): Float64Array;
    /**
     * 実行 `run` の [`globe_mode::ColumnsLayout`] の JSON。回せなかった実行・範囲外は空の列と 0 点。
     */
    layout(run: number): string;
    /**
     * `SimulateManyResponse` の JSON（`runs[i]` が `layout(i)`・`column(i, _)` の実行）。
     */
    readonly response: string;
}

/**
 * 開いた結果のファイルの列（S222）。[`SimColumns`] の `layout`・`column` と同じ形。使い終わったら `free()`。
 */
export class ResultColumns {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * 列 `i`（0 が時刻、1 から変数）。範囲外は空。
     */
    column(i: number): Float64Array;
    /**
     * [`globe_mode::ColumnsLayout`] の JSON。
     */
    layout(): string;
    /**
     * MAT のパラメータ（`[{name, value, unit?, description?}]` の JSON。CSV は `[]`。S236）。
     */
    parameters(): string;
}

/**
 * 列ごとの実行の結果（S051）。時系列は wasm の中に残し、JS は列を 1 本ずつ `Float64Array` で受け取る（CSV の文字列を作らず、
 * 解析もしない。コピーは wasm の線形メモリから JS への 1 回）。使い終わったら `free()`。
 */
export class SimColumns {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * 列 `i`（0 が時刻、1 から変数）。範囲外は空。
     */
    column(i: number): Float64Array;
    /**
     * [`globe_mode::ColumnsLayout`] の JSON。実行できなかったときは空の列と 0 点。
     */
    layout(): string;
    /**
     * [`Response`] の JSON（`csv` は無い）。
     */
    readonly response: string;
}

/**
 * ライブラリを 1 回だけ読み、作業中のファイルを出し入れしながら何度も実行する（facade の
 * [`globe_mode::Workspace`] に JS の時計とメモリの大きさを足したもの）。
 */
export class Workspace {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * 図に結線 `connect(from, to)` を足す TextEdit の配列 `[{range, newText}]` の JSON（S261。LSP の `globe/addConnect` と同じ形）。
     * `points` は図の座標の `[[x, y], …]` の JSON（空・読めなければ線の annotation なし）。足せなければ `null`。ファイルは書かない。
     */
    add_connect(_class: string, text: string, from: string, to: string, points: string): string;
    /**
     * 図に部品 `ty` の宣言を足す TextEdit の配列 `[{range, newText}]` の JSON（S265。LSP の `globe/addPart` と同じ形）。
     * `(x, y)` は図の座標（2 単位に吸着）。package・function・record・type と分かる型・名前でない型は断って `null`。ファイルは書かない。
     */
    add_part(_class: string, text: string, ty: string, x: number, y: number): string;
    /**
     * 図の結線の線に途中の点 `(x, y)` を足す TextEdit の配列の JSON（S299。LSP の `globe/addWaypoint` と同じ形。`ends` は `[[x1, y1], [x2, y2]]` の JSON で、`points` が無い結線にだけ使う）。断れば `null`。
     */
    add_waypoint(_class: string, text: string, from: string, to: string, index: number, x: number, y: number, ends: string): string;
    /**
     * 方程式の BLT 分解（`globe blt --json` と同じ `BltReport` の JSON。S262）。検査が通らなければ例外（診断の文を `;` でつないだ文字列）。
     */
    blt(model: string): string;
    /**
     * モデルの検査だけ（S0〜S10。実行しない）。`CheckResponse` の JSON を返す（S041。ブラウザ UI の診断パネル用）。
     */
    check(model: string): string;
    /**
     * `check` の検査のフロントエンドを選ぶ版（S347）。`frontend` は `rumoca`・`native`（facade の `CheckFrontend`。知らない名前は例外）。
     * feature `native` の無い build の `native` は `GM-U0006`（この build に入っていない）。
     */
    check_with(model: string, frontend: string): string;
    /**
     * 文書 `file`（本文 `text`。先に `set_file` で足しておく）の行・列（UTF-16）の補完候補を LSP の `CompletionItem` の**配列**の JSON で返す（S171。LSP の `globe/completion` は S198 から `{isIncomplete, items}` で、`items` が同じ形。ここは配列のまま）。
     */
    completion(file: string, text: string, line: number, character: number): string;
    /**
     * 文書 `file`（本文 `text`。先に `set_file` で足しておく）の行・列（LSP と同じ UTF-16）にある名前の定義を
     * `{file, text, range}` の JSON で返す（S138。LSP の `globe/definition` と同じ形。`text` は定義のあるファイルの本文）。無ければ `null`。
     */
    definition(file: string, text: string, line: number, character: number): string;
    /**
     * 図の `connect(from, to)` を消す TextEdit の配列の JSON（S281。LSP の `globe/deleteConnect` と同じ形）。無ければ `null`。ファイルは書かない。
     */
    delete_connect(_class: string, text: string, from: string, to: string): string;
    /**
     * 図の部品 `part` の宣言とつながる `connect` を消す TextEdit の配列の JSON（S281。LSP の `globe/deletePart` と同じ形）。消せなければ `null`。ファイルは書かない。
     */
    delete_part(_class: string, text: string, part: string): string;
    /**
     * `check` に渡すファイルの閉包（パスの昇順）の JSON の配列。モデルが無ければ `[]`（S191）。
     */
    deps(model: string): string;
    /**
     * クラスの図（部品の配置と `connect`）を形のデータ `{class, extent, parts, connections, shapes}` の JSON で返す（S245。LSP の `globe/diagram` と同じ形）。
     * 引数は `icon` と同じ。引けなければ `null`。描くのは UI。
     */
    diagram(_class: string, text: string, line: number, character: number): string;
    /**
     * クラスの Documentation（`annotation(Documentation(info, revisions))` の生の HTML）を `{class, info, revisions}` の JSON で返す（S232。LSP の `globe/documentation` と同じ形）。
     * `class` は完全修飾名。空なら `text`（開いている文書の本文。空なら使わない）の行・列（UTF-16）にあるいちばん内側のクラス。
     * 文書のクラスを先に、無ければライブラリのクラスから引く。クラスが引けなければ `null`。HTML は洗わない（洗うのは UI）。
     */
    documentation(_class: string, text: string, line: number, character: number): string;
    /**
     * ソースの FMU（FMI `fmi_version`、2 か 3。build 無し）を zip のバイト列（`Uint8Array`）で返す（S144。UI は Blob にしてダウンロードする）。
     * DAE まで変換できないなど、作れなければ例外（文字列）。
     */
    export_fmu(model: string, fmi_version: number): Uint8Array;
    /**
     * ワークスペースのファイルの名前（JSON の配列。区切りは `/`、昇順）。
     */
    files(): string;
    /**
     * flat モデルの要約（`FlatSummary` の JSON）。flatten まで通らなければ `null`（S191）。
     */
    flat(model: string): string;
    /**
     * 文書 `file`（先に `set_file` で足しておく。本文 `text`）の折りたたみの範囲を `{startLine, endLine, kind}` の配列の JSON で返す（S225。LSP の `textDocument/foldingRange` と同じ関数。構文が壊れていればクラスと節は出ない）。
     */
    folding_ranges(file: string, text: string): string;
    /**
     * connect グラフ（graphology の JSON。`graph.import(json)` で読める形。S046）。ライブラリとして読んだモデルも引ける（S079）。モデルが無ければ例外（文字列）。
     */
    graph(model: string, depth: number): string;
    /**
     * `definition` と同じ解決で、名前の宣言の 1 行を `{contents, range}` の JSON で返す（S149。LSP の `globe/hover` と同じ形）。無ければ `null`。
     */
    hover(file: string, text: string, line: number, character: number): string;
    /**
     * クラスのアイコン（`annotation(Icon(…))`）を形のデータ `{class, extent, shapes}` の JSON で返す（S244。LSP の `globe/icon` と同じ形。
     * `class`・`text`・`line`・`character` は `documentation` と同じ。`extends` の基底クラスのアイコンを 1 段重ねる。引けなければ `null`。描くのは UI。
     */
    icon(_class: string, text: string, line: number, character: number): string;
    /**
     * `library_json` はライブラリのファイルの組（`{"名前": "本文", …}` の JSON。省略するとライブラリ無し）、
     * `name` はその組の名前（診断に出す。既定は `library`）。読めなければ診断の配列の JSON を例外で投げる。
     *
     * ライブラリは分割して読む（S037）: 検査のたびにモデルと文書が使うファイルだけを足す。構文の誤りはそのファイルを
     * 使うときに分かる。1 ファイルに複数のトップレベルのクラスがあるライブラリは `eager = true` で全部を読む。
     */
    constructor(library_json?: string | null, name?: string | null, eager?: boolean | null);
    /**
     * ライブラリのクラスを名前の部分一致で探す（S167。木の項目と同じ形の JSON、最大 `limit` 件、近い順）。
     */
    library_search(query: string, limit: number): string;
    /**
     * ライブラリのクラス `path` を定義するファイルの `{file, text, range}` の JSON（S127。S186 から、`range` はそのクラスの宣言の範囲で LSP の Range。引けなければ無い）。無ければ例外（文字列）。
     */
    library_source(path: string): string;
    /**
     * ライブラリの木の `prefix` の直下の子（S127。[`Workspace::tree_children`]）。
     */
    library_tree(prefix: string): string;
    /**
     * モデルの線形化（S260）。`globe linearize --json` と同じ JSON `{model, time, x, u, y, x0, u0, y0, A, B, C, D}`。
     * `time` が未指定なら実験の開始時刻、`parameters` は名前 → 数の上書きの JSON（空なら `{}`）。線形化できなければ例外（診断の文）。
     */
    linearize(model: string, time: number | null | undefined, parameters: string): string;
    /**
     * 文書 `file`（先に `set_file` で足しておく）の実行できるクラスの修飾名を文字列の配列の JSON で返す（S170。LSP の `globe/models` と同じ形）。
     */
    models(file: string): string;
    /**
     * 図の部品 `part` を (dx, dy) だけ動かす TextEdit の配列 `[{range, newText}]` の JSON（S250。LSP の `globe/movePart` と同じ形）。
     * `class` は完全修飾名（`diagram` の `class`）、`text` は文書の本文（空なら `null`）。動かせなければ `null`。ファイルは書かない。
     */
    move_part(_class: string, text: string, part: string, dx: number, dy: number): string;
    /**
     * 図の結線 `connect(from, to)` の線の途中の点 `index` を (dx, dy) だけ動かす TextEdit の配列の JSON（S299。LSP の `globe/moveWaypoint` と同じ形）。断れば `null`。ファイルは書かない。
     */
    move_waypoint(_class: string, text: string, from: string, to: string, index: number, dx: number, dy: number): string;
    /**
     * ファイル（`set_file` に渡した名前）のアウトライン（`globe outline --json` と同じ `Outline` の JSON。S191）。
     * ファイルが無いか、構文の誤りがあれば例外（文字列。誤りは最初の診断の `コード: 文`）。
     */
    outline(path: string): string;
    /**
     * パラメータ宣言の一覧（S248）。`ModelParametersResponse` の JSON。DAE まで変換できなければ例外（診断の文）。
     */
    parameters(model: string): string;
    /**
     * 文書 `file`（本文 `text`）の行・列にある名前の参照を、ワークスペースの文書の全部に広げて LSP の `Location`（`{uri, range}`。`uri` はファイル名）の配列の JSON で返す
     * （S161・S368。LSP の `globe/references` と同じ形）。クラス名は、読み込んだライブラリで同じクラスに行き着くものも `library: true` で足す（見るだけ）。
     */
    references(file: string, text: string, line: number, character: number): string;
    /**
     * ファイルを除く。無ければ false。
     */
    remove_file(name: string): boolean;
    /**
     * 名前を `new_name` に変える LSP の `WorkspaceEdit`（`{changes: {ファイル名: [{range, newText}]}}`）の JSON（S161・S368。LSP の `globe/rename` と同じ形）。
     * ワークスペースの文書の全部に届く（クラス名・継承した部品。ライブラリのファイルは変えない）。
     * 断る場合（部品でもクラスでもない・別のファイルのクラス・ライブラリで宣言した部品・識別子でない・予約語・同じ階層に既にある）は理由を例外（文字列）で返す。
     */
    rename(file: string, text: string, line: number, character: number, new_name: string): string;
    /**
     * ファイルを足すか、本文を差し替える。
     */
    set_file(name: string, text: string): void;
    /**
     * 部品の修飾 `(name = value)` を書く TextEdit の配列の JSON（S294。LSP の `globe/setModifier` と同じ形）。`modifiers` は `[{part, name, value}]` の JSON（`value` が空なら外す）。
     * 断る場合（クラス・部品が無い・入れ子の名前・`each`/`final`・壊れた式）は理由を例外（文字列）で返す。ファイルは書かない。
     */
    set_modifier(_class: string, text: string, modifiers: string): string;
    /**
     * 検査 → コンパイル → 実行（[`Request`] の JSON → [`Response`] の JSON）。入力の JSON が読めなければ
     * 例外（文字列）を投げる。モデルの誤りや実行の失敗は例外にせず、出力の `ok` と `diagnostics` で返す。
     */
    simulate(request_json: string): string;
    /**
     * [`Workspace::simulate`] と同じだが、時系列を CSV でなく列ごとに返す（S051。[`SimColumns`]）。
     *
     * `on_progress` を渡すと、進捗のたびに `on_progress(stage, time, start_time, stop_time)` を同期で呼ぶ
     * （ADR-0033、S133。`stage` は `"lowering"`・`"integration"` などの小文字、`time` は積分の t で、無ければ
     * `undefined`）。関数が投げた例外は無視する。**関数が `true`（厳密に）を返すと、次の 1 歩の前に止めて、
     * そこまでの列と `GM-I11004` を返す**（S157。1 本のスレッドの Worker は外から立てられないので、
     * 呼び手が SharedArrayBuffer のフラグを読んで返す）。`push` の戻り値のような真の値では止まらない。
     */
    simulate_columns(request_json: string, on_progress?: any | null): SimColumns;
    /**
     * 複数のソルバで回す（S322、ADR-0040。`SimulateManyRequest` の JSON → [`ManyColumns`]）。ブラウザにはスレッドが無いので
     * `parallel` は逐次に落とし、応答の `mode_note` に書く。`on_progress(stage, time, start_time, stop_time, solver)` を同期で呼び、
     * 厳密に `true` を返すと全部の実行が次の区切りで止まる（`simulate_columns` と同じ）。
     */
    simulate_many_columns(request_json: string, on_progress?: any | null): ManyColumns;
    /**
     * 変換の段ごとの要約（`globe stages --json` と同じ `StagesReport` の JSON。S282）。検査が通らなければ例外（診断の文を `;` でつないだ文字列）。
     */
    stages(model: string): string;
    /**
     * 上書きできるパラメータの一覧（S150）。`ParametersResponse` の JSON。DAE まで変換できなければ例外（診断の文）。
     */
    tunable_parameters(model: string): string;
    /**
     * 読み込んだライブラリのファイルの数。
     */
    readonly library_files: number;
    /**
     * ライブラリを読み込むのにかかった時間（ミリ秒）。
     */
    readonly library_load_ms: number;
}

/**
 * S308: ファイルごとの直接の依存（名前 → 名前の配列の JSON）。pack が、塊ごとの「参照する他の塊」を作る。
 * `files_json` は名前 → 本文（見出しでなく全部の本文）。
 */
export function file_deps(files_json: string): string;

/**
 * 本文を整形する。文法が壊れていれば `Err`（文字列）で、本文は変えない。
 */
export function format(text: string, indent: number, insert_origin: boolean): string;

/**
 * panic の hook を差す（文言を残し、JS の console.error にも出す）。依存を足さずに
 * console_error_panic_hook と同じことをする。モジュールを読み込んだときに一度だけ呼ばれる。
 */
export function install_panic_hook(): void;

/**
 * 最後の panic の文言（場所を含む）。panic していなければ undefined。
 */
export function last_panic(): string | undefined;

/**
 * lint の結果（`[{rule, line, column, message}]` の JSON）。
 */
export function lint(text: string): string;

/**
 * wasm の線形メモリの大きさ（バイト）。線形メモリは縮まないので、呼んだ時点までの最大と同じ。
 */
export function memory_bytes(): number;

/**
 * panic の hook を試すために、わざと panic する（試験用）。
 */
export function panic_for_test(message: string): void;

/**
 * 結果のファイル（`.mat` か `.csv`。`name` の拡張子で読み分ける）を列にする（S222）。読めなければ理由を投げる。
 */
export function read_results(name: string, bytes: Uint8Array): ResultColumns;

/**
 * 一度きりの実行（JS から呼ぶ形）。ライブラリ無しで、`files` にすべてを入れる。
 */
export function simulate(request_json: string): string;

/**
 * ソルバの登録表（`globe_mode_sim::solvers::SOLVERS` の JSON の配列）。
 */
export function solvers(): string;

/**
 * ファイルの本文の代わりに配る見出し（[`globe_mode_fmt::tree_stub`]）。見出しが読めなければ `undefined`（本文のまま配る）。
 */
export function tree_stub(text: string): string | undefined;

/**
 * 版（Cargo の版）。
 */
export function version(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_libraryclosure_free: (a: number, b: number) => void;
    readonly __wbg_manycolumns_free: (a: number, b: number) => void;
    readonly __wbg_resultcolumns_free: (a: number, b: number) => void;
    readonly __wbg_simcolumns_free: (a: number, b: number) => void;
    readonly __wbg_workspace_free: (a: number, b: number) => void;
    readonly file_deps: (a: number, b: number, c: number) => void;
    readonly format: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly install_panic_hook: () => void;
    readonly last_panic: (a: number) => void;
    readonly libraryclosure_closure: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly libraryclosure_js_new: (a: number, b: number, c: number) => void;
    readonly libraryclosure_set_text: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly lint: (a: number, b: number, c: number) => void;
    readonly manycolumns_column: (a: number, b: number, c: number, d: number) => void;
    readonly manycolumns_layout: (a: number, b: number, c: number) => void;
    readonly manycolumns_response: (a: number, b: number) => void;
    readonly memory_bytes: () => number;
    readonly panic_for_test: (a: number, b: number) => void;
    readonly read_results: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly resultcolumns_column: (a: number, b: number, c: number) => void;
    readonly resultcolumns_layout: (a: number, b: number) => void;
    readonly resultcolumns_parameters: (a: number, b: number) => void;
    readonly simcolumns_column: (a: number, b: number, c: number) => void;
    readonly simcolumns_layout: (a: number, b: number) => void;
    readonly simcolumns_response: (a: number, b: number) => void;
    readonly simulate: (a: number, b: number, c: number) => void;
    readonly solvers: (a: number) => void;
    readonly tree_stub: (a: number, b: number, c: number) => void;
    readonly version: (a: number) => void;
    readonly workspace_add_connect: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number) => void;
    readonly workspace_add_part: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => void;
    readonly workspace_add_waypoint: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number, m: number, n: number, o: number) => void;
    readonly workspace_blt: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_check: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_check_with: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly workspace_completion: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_definition: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_delete_connect: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => void;
    readonly workspace_delete_part: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_deps: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_diagram: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_documentation: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_export_fmu: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly workspace_files: (a: number, b: number) => void;
    readonly workspace_flat: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_folding_ranges: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly workspace_graph: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly workspace_hover: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_icon: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_js_new: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly workspace_library_files: (a: number) => number;
    readonly workspace_library_load_ms: (a: number) => number;
    readonly workspace_library_search: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly workspace_library_source: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_library_tree: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_linearize: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_models: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_move_part: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => void;
    readonly workspace_move_waypoint: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number, m: number) => void;
    readonly workspace_outline: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_parameters: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_references: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_remove_file: (a: number, b: number, c: number) => number;
    readonly workspace_rename: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => void;
    readonly workspace_set_file: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly workspace_set_modifier: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => void;
    readonly workspace_simulate: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_simulate_columns: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly workspace_simulate_many_columns: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly workspace_stages: (a: number, b: number, c: number, d: number) => void;
    readonly workspace_tunable_parameters: (a: number, b: number, c: number, d: number) => void;
    readonly __wbindgen_export: (a: number, b: number) => number;
    readonly __wbindgen_export2: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_export3: (a: number) => void;
    readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
    readonly __wbindgen_export4: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
