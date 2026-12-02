//! GlobeMode の wasm の束ね（S012）。ブラウザと Node で、検査（S0〜S10）→ DAE まで変換 → 実行を回す。
//!
//! ネイティブの `globe simulate` と同じ道（`globe-mode-db` の `check_model` → `compiled_model` →
//! `globe_mode_exec::run`）を通る。exec は wasm32 では Rumoca の session の道を使う（std の
//! `Instant::now` が panic するため。`globe-mode-exec/src/rumoca/session.rs`）。
//!
//! JS から使う形:
//!
//! ```js
//! const ws = new Workspace(JSON.stringify(mslFiles), "MSL");   // ライブラリは 1 回だけ読む（省略可）
//! ws.set_file("Decay.mo", text);
//! const res = JSON.parse(ws.simulate(JSON.stringify({ model: "Decay", settings: { solver: "bdf" } })));
//! ```
//!
//! wasm32-unknown-unknown には ファイルシステムが無いので、ライブラリ（MSL など）はファイルの組
//! （名前 → 本文）で渡す。[`Workspace::with_library`] は Rumoca の in-memory の組（DurableExternal）として
//! 読むので、ライブラリの文書を検査のたびに渡し直さない。ライブラリを文書として `files` に入れることも
//! できる（遅い。`globe-mode-db` が `deps_closure` で使うファイルだけを渡す）。
//!
//! 入出力は JSON の文字列（[`Request`] と [`Response`]。S035 から `globe-mode-protocol` の型で、中身は facade
//! `globe-mode` の `Workspace::simulate_with`）。Rust からは同じ処理を [`Workspace::run`] と
//! [`run`] で呼べる（ネイティブの試験のため。JS 向けの関数は `JsValue` を作るので wasm32 でしか呼べない）。
//!
//! wasm32-unknown-unknown は panic=abort なので、panic は JS では `RuntimeError: unreachable` になる。
//! panic の文言は [`last_panic`] で読める（モジュールを読み込んだときに panic の hook を差す）。
//! panic の後の `Workspace` は使えない（作り直す）。

mod fmt;

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::Serialize;
use wasm_bindgen::prelude::*;

use globe_mode::{Diagnostic, Simulated};
pub use globe_mode::{SimulateRequest as Request, SimulateResponse as Response};

/// 壁時計（ミリ秒）。wasm32-unknown-unknown では std の `Instant::now` が panic するので JS の
/// `performance.now()`（Node・ブラウザ・Worker にある。`Date.now()` は 1 ms 刻みなので使わない）を使う。
pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        performance_now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        globe_mode::now_ms()
    }
}

/// 木の項目の JSON（ライブラリが無ければ `[]`）。
fn entries_json(entries: Option<Vec<globe_mode_fmt::TreeEntry<'_>>>) -> String {
    let json = globe_mode_lsp::tree_entries_json(&entries.unwrap_or_default());
    serde_json::to_string(&json).unwrap_or_default()
}

/// ライブラリを 1 回だけ読み、作業中のファイルを出し入れしながら何度も実行する（facade の
/// [`globe_mode::Workspace`] に JS の時計とメモリの大きさを足したもの）。
#[wasm_bindgen]
#[derive(Debug)]
pub struct Workspace {
    inner: globe_mode::Workspace,
    /// ライブラリの木と本文（S127。`library_tree`・`library_source`）。
    /// shortcut: 本文を分割読み込みの写しと別に持つ（MSL で約 15 MiB）。facade が本文を返せるようになったらそちらを引く
    tree: Option<(globe_mode_fmt::LibraryTree, BTreeMap<String, String>)>,
    /// 定義・補完が読んだライブラリのファイルのアウトライン（S171。呼び出しをまたいで持つ。MSL の補完で毎回 260 ms かかっていた）
    scratch: std::cell::RefCell<globe_mode::Workspace>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

/// Rust から呼ぶ形。
impl Workspace {
    /// ライブラリ無しのワークスペース。
    pub fn new() -> Self {
        Workspace {
            inner: globe_mode::Workspace::new(),
            tree: None,
            scratch: Default::default(),
        }
    }

    /// `definition`・`hover`・`references`・`rename` の共通: ライブラリの木とファイル組で Resolver を作って `f` を回す。
    fn with_resolver<T>(
        &self,
        f: impl FnOnce(&mut globe_mode_lsp::definition::Resolver) -> T,
    ) -> T {
        let empty;
        let (tree, files) = match &self.tree {
            Some((t, f)) => (t, Some(f)),
            None => {
                empty = globe_mode_fmt::LibraryTree::new(std::iter::empty());
                (&empty, None)
            }
        };
        let mut scratch = self.scratch.borrow_mut();
        f(&mut globe_mode_lsp::definition::Resolver {
            ws: &self.inner,
            tree,
            scratch: &mut scratch,
            overlay: None,
            lib: None,
            read: &|f| files?.get(f).cloned(),
        })
    }

    /// `definition`・`hover` の共通: `f` の結果を JSON にする。
    fn resolve(
        &self,
        f: fn(
            &mut globe_mode_lsp::definition::Resolver,
            &str,
            &str,
            u32,
            u32,
        ) -> Option<serde_json::Value>,
        file: &str,
        text: &str,
        line: u32,
        character: u32,
    ) -> String {
        let found = self.with_resolver(|r| f(r, file, text, line, character));
        serde_json::to_string(&found).unwrap_or_default()
    }

    /// ライブラリ（名前 → 本文）を一度だけ全部読み込んだワークスペース。読めなければ S1 の診断（`GM-E1003`）。
    pub fn with_library(
        name: &str,
        files: &BTreeMap<String, String>,
    ) -> Result<Workspace, Vec<Diagnostic>> {
        Self::timed(|| globe_mode::Workspace::with_library_sources(name, files))
    }

    /// [`Workspace::with_library`] と同じ入力で、モデルが使うファイルだけを検査のときに読む（S037）。
    /// MSL を全部読んだときの線形メモリ 262 MiB を 62 MiB にする（ブラウザ向け。JS の既定）。
    pub fn with_library_split(
        name: &str,
        files: &BTreeMap<String, String>,
    ) -> Result<Workspace, Vec<Diagnostic>> {
        Self::timed(|| globe_mode::Workspace::with_library_sources_split(name, files))
    }

    fn timed(
        load: impl FnOnce() -> Result<globe_mode::Workspace, Vec<Diagnostic>>,
    ) -> Result<Workspace, Vec<Diagnostic>> {
        // 読み込みの時間は facade の時計（wasm32 では 0）でなく、ここで測る
        let t = now_ms();
        let mut inner = load()?;
        inner.set_library_load_ms(now_ms() - t);
        Ok(Workspace {
            inner,
            tree: None,
            scratch: Default::default(),
        })
    }

    /// ライブラリの木を引けるようにする（S127。`files` は読み込みに渡したのと同じ組）。
    pub fn with_tree(mut self, files: BTreeMap<String, String>) -> Self {
        let tree =
            globe_mode_fmt::LibraryTree::new(files.iter().map(|(f, t)| (f.as_str(), t.as_str())));
        self.tree = Some((tree, files));
        self
    }

    /// `prefix`（空ならトップレベル）の直下の子（`[{name, path, kind, description, file, hasChildren}]` の JSON）。ライブラリが無ければ `[]`。
    pub fn tree_children(&self, prefix: &str) -> String {
        entries_json(self.tree.as_ref().map(|(t, _)| t.children(prefix)))
    }

    /// 名前の部分一致で最大 `limit` 件（S167。[`globe_mode_fmt::LibraryTree::search`]。形は [`Workspace::tree_children`] と同じ）。
    pub fn tree_search(&self, query: &str, limit: usize) -> String {
        entries_json(self.tree.as_ref().map(|(t, _)| t.search(query, limit)))
    }

    /// `path`（完全修飾名）を定義するライブラリのファイルと本文。
    pub fn tree_source(&self, path: &str) -> Option<(&str, &str)> {
        let (t, files) = self.tree.as_ref()?;
        let file = t.file(path)?;
        Some((file, files.get(file)?.as_str()))
    }

    /// 検査 → コンパイル → 実行。`request.files` は先にワークスペースに足す（残る）。
    pub fn run(&mut self, request: &Request) -> Response {
        let Simulated { mut response, .. } = self.inner.simulate_with(request, &now_ms);
        response.memory_bytes = memory_bytes();
        response
    }

    /// [`Workspace::run`] と同じだが、時系列を CSV にせず列ごとに持つ（S051。`request.no_csv` は無視して CSV を作らない）。
    pub fn run_columns(&mut self, request: Request) -> SimColumns {
        self.run_columns_observed(request, globe_mode::SimulateHandle::default())
    }

    /// [`Workspace::run_columns`] と同じだが、進捗を `handle` に知らせる（ADR-0033、S133）。wasm の Worker は
    /// 1 本のスレッドなので `handle.cancel` は外から立てられない（`simulate_columns` は進捗の関数の戻り値で立てる。S157）。
    pub fn run_columns_observed(
        &mut self,
        mut request: Request,
        handle: globe_mode::SimulateHandle<'_>,
    ) -> SimColumns {
        request.no_csv = true;
        let mut simulated = self.inner.simulate_observed(&request, &now_ms, handle);
        simulated.response.memory_bytes = memory_bytes();
        // 列だけを持つ（コンパイル済みのモデルは放す）
        simulated.compiled = None;
        SimColumns {
            response: serde_json::to_string(&simulated.response).unwrap_or_default(),
            simulated,
        }
    }

    /// ファイルを足すか、本文を差し替える。
    pub fn put_file(&mut self, name: &str, text: impl Into<String>) {
        self.inner.set_file(name, text);
    }

    /// ファイルを除く。無ければ false。
    pub fn delete_file(&mut self, name: &str) -> bool {
        self.inner.remove_file(name)
    }

    /// facade のワークスペース（検査やグラフも呼べる）。
    pub fn inner(&mut self) -> &mut globe_mode::Workspace {
        &mut self.inner
    }
}

/// 列ごとの実行の結果（S051）。時系列は wasm の中に残し、JS は列を 1 本ずつ `Float64Array` で受け取る（CSV の文字列を作らず、
/// 解析もしない。コピーは wasm の線形メモリから JS への 1 回）。使い終わったら `free()`。
#[wasm_bindgen]
#[derive(Debug)]
pub struct SimColumns {
    response: String,
    simulated: Simulated,
}

#[wasm_bindgen]
impl SimColumns {
    /// [`Response`] の JSON（`csv` は無い）。
    #[wasm_bindgen(getter)]
    pub fn response(&self) -> String {
        self.response.clone()
    }

    /// [`globe_mode::ColumnsLayout`] の JSON。実行できなかったときは空の列と 0 点。
    pub fn layout(&self) -> String {
        serde_json::to_string(&self.simulated.columns().0).unwrap_or_default()
    }

    /// 列 `i`（0 が時刻、1 から変数）。範囲外は空。
    pub fn column(&self, i: usize) -> Vec<f64> {
        self.simulated
            .columns()
            .1
            .get(i)
            .map_or_else(Vec::new, |c| c.to_vec())
    }
}

/// 複数ソルバの実行の結果（S322）。時系列は wasm の中に残し、JS は `layout(run)`・`column(run, i)` で実行ごとの列を受け取る。
/// 使い終わったら `free()`。
#[wasm_bindgen]
#[derive(Debug)]
pub struct ManyColumns {
    response: String,
    many: globe_mode::ManyResult,
}

#[wasm_bindgen]
impl ManyColumns {
    /// `SimulateManyResponse` の JSON（`runs[i]` が `layout(i)`・`column(i, _)` の実行）。
    #[wasm_bindgen(getter)]
    pub fn response(&self) -> String {
        self.response.clone()
    }

    /// 実行 `run` の [`globe_mode::ColumnsLayout`] の JSON。回せなかった実行・範囲外は空の列と 0 点。
    pub fn layout(&self, run: usize) -> String {
        let empty = globe_mode::ManyData {
            run: None,
            default_plot: Vec::new(),
        };
        serde_json::to_string(&self.many.runs.get(run).unwrap_or(&empty).columns().0)
            .unwrap_or_default()
    }

    /// 実行 `run` の列 `i`（0 が時刻、1 から変数）。範囲外は空。
    pub fn column(&self, run: usize, i: usize) -> Vec<f64> {
        self.many.runs.get(run).map_or_else(Vec::new, |d| {
            d.columns().1.get(i).map_or_else(Vec::new, |c| c.to_vec())
        })
    }
}

/// 開いた結果のファイルの列（S222）。[`SimColumns`] の `layout`・`column` と同じ形。使い終わったら `free()`。
#[wasm_bindgen]
#[derive(Debug)]
pub struct ResultColumns(globe_mode::OpenedResults);

#[wasm_bindgen]
impl ResultColumns {
    /// [`globe_mode::ColumnsLayout`] の JSON。
    pub fn layout(&self) -> String {
        serde_json::to_string(&self.0.columns().0).unwrap_or_default()
    }

    /// MAT のパラメータ（`[{name, value, unit?, description?}]` の JSON。CSV は `[]`。S236）。
    pub fn parameters(&self) -> String {
        serde_json::to_string(self.0.parameters()).unwrap_or_default()
    }

    /// 列 `i`（0 が時刻、1 から変数）。範囲外は空。
    pub fn column(&self, i: usize) -> Vec<f64> {
        self.0
            .columns()
            .1
            .get(i)
            .map_or_else(Vec::new, |c| c.to_vec())
    }
}

/// 結果のファイル（`.mat` か `.csv`。`name` の拡張子で読み分ける）を列にする（S222）。読めなければ理由を投げる。
#[wasm_bindgen]
pub fn read_results(name: &str, bytes: &[u8]) -> Result<ResultColumns, JsValue> {
    globe_mode::open_results(name, bytes)
        .map(ResultColumns)
        .map_err(js_error)
}

/// 一度きりの実行（Rust から呼ぶ形）。ライブラリ無しのワークスペースを作り、`request.files` を足して回す。
pub fn run(request: &Request) -> Response {
    Workspace::new().run(request)
}

fn js_error(message: String) -> JsValue {
    JsValue::from_str(&message)
}

/// 実行の入口（`simulate`・`simulate_columns`・自由関数 `simulate`）が最初に呼ぶ。前の panic の文言を消す（#12。消さないと、
/// 後の panic でない例外を `last_panic()` を見るホストが panic と誤る）。
fn parse_request(request_json: &str) -> Result<Request, JsValue> {
    clear_last_panic();
    serde_json::from_str(request_json).map_err(|e| js_error(format!("入力の JSON が読めない: {e}")))
}

fn to_json<T: Serialize>(value: &T) -> Result<String, JsValue> {
    globe_mode::to_json(value).map_err(js_error)
}

/// JS から呼ぶ形（入出力は JSON の文字列）。
#[wasm_bindgen]
impl Workspace {
    /// `library_json` はライブラリのファイルの組（`{"名前": "本文", …}` の JSON。省略するとライブラリ無し）、
    /// `name` はその組の名前（診断に出す。既定は `library`）。読めなければ診断の配列の JSON を例外で投げる。
    ///
    /// ライブラリは分割して読む（S037）: 検査のたびにモデルと文書が使うファイルだけを足す。構文の誤りはそのファイルを
    /// 使うときに分かる。1 ファイルに複数のトップレベルのクラスがあるライブラリは `eager = true` で全部を読む。
    #[wasm_bindgen(constructor)]
    pub fn js_new(
        library_json: Option<String>,
        name: Option<String>,
        eager: Option<bool>,
    ) -> Result<Workspace, JsValue> {
        clear_last_panic();
        let Some(json) = library_json else {
            return Ok(Workspace::new());
        };
        let files: BTreeMap<String, String> = serde_json::from_str(&json)
            .map_err(|e| js_error(format!("ライブラリの JSON が読めない: {e}")))?;
        let name = name.as_deref().unwrap_or("library");
        let loaded = if eager.unwrap_or(false) {
            Workspace::with_library(name, &files)
        } else {
            Workspace::with_library_split(name, &files)
        };
        loaded
            .map(|ws| ws.with_tree(files))
            .map_err(|ds| js_error(serde_json::to_string(&ds).unwrap_or_default()))
    }

    /// ライブラリの木の `prefix` の直下の子（S127。[`Workspace::tree_children`]）。
    pub fn library_tree(&self, prefix: &str) -> String {
        self.tree_children(prefix)
    }

    /// ライブラリのクラスを名前の部分一致で探す（S167。木の項目と同じ形の JSON、最大 `limit` 件、近い順）。
    pub fn library_search(&self, query: &str, limit: usize) -> String {
        self.tree_search(query, limit)
    }

    /// ライブラリのクラス `path` を定義するファイルの `{file, text, range}` の JSON（S127。S186 から、`range` はそのクラスの宣言の範囲で LSP の Range。引けなければ無い）。無ければ例外（文字列）。
    pub fn library_source(&self, path: &str) -> Result<String, JsValue> {
        let (file, text) = self
            .tree_source(path)
            .ok_or_else(|| js_error(format!("ライブラリに {path} が無い")))?;
        to_json(
            &self
                .with_resolver(|r| globe_mode_lsp::definition::library_source(r, path, file, text)),
        )
    }

    /// 文書 `file`（本文 `text`。先に `set_file` で足しておく）の行・列（LSP と同じ UTF-16）にある名前の定義を
    /// `{file, text, range}` の JSON で返す（S138。LSP の `globe/definition` と同じ形。`text` は定義のあるファイルの本文）。無ければ `null`。
    pub fn definition(&self, file: &str, text: &str, line: u32, character: u32) -> String {
        self.resolve(
            globe_mode_lsp::definition::definition_at,
            file,
            text,
            line,
            character,
        )
    }

    /// `definition` と同じ解決で、名前の宣言の 1 行を `{contents, range}` の JSON で返す（S149。LSP の `globe/hover` と同じ形）。無ければ `null`。
    pub fn hover(&self, file: &str, text: &str, line: u32, character: u32) -> String {
        self.resolve(
            globe_mode_lsp::definition::hover_at,
            file,
            text,
            line,
            character,
        )
    }

    /// 文書 `file`（本文 `text`。先に `set_file` で足しておく）の行・列（UTF-16）の補完候補を LSP の `CompletionItem` の**配列**の JSON で返す（S171。LSP の `globe/completion` は S198 から `{isIncomplete, items}` で、`items` が同じ形。ここは配列のまま）。
    pub fn completion(&self, file: &str, text: &str, line: u32, character: u32) -> String {
        self.with_resolver(|r| {
            globe_mode_lsp::completion::complete_at(r, file, text, line, character)
        })
        .to_string()
    }

    /// `file`（本文 `text`）とワークスペースのほかの文書（S368。UI は開いているタブの全部を `set_file` してから呼ぶ）。`file` の番号を添える。
    fn docs(&self, file: &str, text: &str) -> (Vec<globe_mode_lsp::definition::Doc>, usize) {
        // S372: ライブラリのファイルを開いたタブ（`library_source` の `file`）は自分の文書でない
        let own = |f: &str| {
            !self
                .tree
                .as_ref()
                .is_some_and(|(_, files)| files.contains_key(f))
        };
        let doc = |f: &str, text: String| globe_mode_lsp::definition::Doc {
            key: f.into(),
            path: f.into(),
            text,
            own: own(f),
        };
        let mut docs: Vec<_> = self
            .inner
            .files()
            .filter_map(|f| {
                Some(doc(
                    f,
                    if f == file {
                        text.into()
                    } else {
                        self.inner.text(f)?
                    },
                ))
            })
            .collect();
        let cur = docs.iter().position(|d| d.key == file).unwrap_or_else(|| {
            docs.push(doc(file, text.into()));
            docs.len() - 1
        });
        (docs, cur)
    }

    /// 文書 `file`（本文 `text`）の行・列にある名前の参照を、ワークスペースの文書の全部に広げて LSP の `Location`（`{uri, range}`。`uri` はファイル名）の配列の JSON で返す
    /// （S161・S368。LSP の `globe/references` と同じ形）。クラス名は、読み込んだライブラリで同じクラスに行き着くものも `library: true` で足す（見るだけ）。
    pub fn references(&self, file: &str, text: &str, line: u32, character: u32) -> String {
        let (docs, cur) = self.docs(file, text);
        self.with_resolver(|r| {
            let mut refs =
                globe_mode_lsp::definition::references_at(r, &docs, cur, line, character);
            if let Some((_, files)) = &self.tree {
                let at = globe_mode_lsp::definition::offset_of(text, line, character);
                let extra =
                    globe_mode_lsp::definition::library_references(r, &docs, cur, at, files.iter());
                refs.as_array_mut().expect("配列").extend(extra);
            }
            refs
        })
        .to_string()
    }

    /// 文書 `file`（先に `set_file` で足しておく）の実行できるクラスの修飾名を文字列の配列の JSON で返す（S170。LSP の `globe/models` と同じ形）。
    pub fn models(&self, file: &str) -> String {
        let o = self.inner.outline(file).and_then(|r| r.as_ref().ok());
        globe_mode_lsp::definition::models(o).to_string()
    }

    /// 文書 `file`（先に `set_file` で足しておく。本文 `text`）の折りたたみの範囲を `{startLine, endLine, kind}` の配列の JSON で返す（S225。LSP の `textDocument/foldingRange` と同じ関数。構文が壊れていればクラスと節は出ない）。
    pub fn folding_ranges(&self, file: &str, text: &str) -> String {
        let o = self.inner.outline(file).and_then(|r| r.as_ref().ok());
        let classes = o.map(|o| o.classes.as_slice());
        serde_json::Value::Array(globe_mode_lsp::folding::folding_ranges(text, classes)).to_string()
    }

    /// クラスの Documentation（`annotation(Documentation(info, revisions))` の生の HTML）を `{class, info, revisions}` の JSON で返す（S232。LSP の `globe/documentation` と同じ形）。
    /// `class` は完全修飾名。空なら `text`（開いている文書の本文。空なら使わない）の行・列（UTF-16）にあるいちばん内側のクラス。
    /// 文書のクラスを先に、無ければライブラリのクラスから引く。クラスが引けなければ `null`。HTML は洗わない（洗うのは UI）。
    pub fn documentation(&self, class: &str, text: &str, line: u32, character: u32) -> String {
        let at = (!text.is_empty()).then_some((text, line, character));
        let found = globe_mode_lsp::documentation::documentation(class, at, |c| {
            self.tree_source(c).map(|(_, t)| t.to_string())
        });
        found.to_string()
    }

    /// クラスのアイコン（`annotation(Icon(…))`）を形のデータ `{class, extent, shapes}` の JSON で返す（S244。LSP の `globe/icon` と同じ形。
    /// `class`・`text`・`line`・`character` は `documentation` と同じ。`extends` の基底クラスのアイコンを 1 段重ねる。引けなければ `null`。描くのは UI。
    pub fn icon(&self, class: &str, text: &str, line: u32, character: u32) -> String {
        let at = (!text.is_empty()).then_some((text, line, character));
        globe_mode_lsp::icon::icon(class, at, &|c| {
            self.tree_source(c).map(|(_, t)| t.to_string())
        })
        .to_string()
    }

    /// クラスの図（部品の配置と `connect`）を形のデータ `{class, extent, parts, connections, shapes}` の JSON で返す（S245。LSP の `globe/diagram` と同じ形）。
    /// 引数は `icon` と同じ。引けなければ `null`。描くのは UI。
    pub fn diagram(&self, class: &str, text: &str, line: u32, character: u32) -> String {
        let at = (!text.is_empty()).then_some((text, line, character));
        globe_mode_lsp::diagram::diagram(class, at, &|c| {
            self.tree_source(c).map(|(_, t)| t.to_string())
        })
        .to_string()
    }

    /// 図の部品 `part` を (dx, dy) だけ動かす TextEdit の配列 `[{range, newText}]` の JSON（S250。LSP の `globe/movePart` と同じ形）。
    /// `class` は完全修飾名（`diagram` の `class`）、`text` は文書の本文（空なら `null`）。動かせなければ `null`。ファイルは書かない。
    pub fn move_part(&self, class: &str, text: &str, part: &str, dx: f64, dy: f64) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        globe_mode_lsp::diagram::move_part(class, at, part, dx, dy).to_string()
    }

    /// 図に結線 `connect(from, to)` を足す TextEdit の配列 `[{range, newText}]` の JSON（S261。LSP の `globe/addConnect` と同じ形）。
    /// `points` は図の座標の `[[x, y], …]` の JSON（空・読めなければ線の annotation なし）。足せなければ `null`。ファイルは書かない。
    pub fn add_connect(
        &self,
        class: &str,
        text: &str,
        from: &str,
        to: &str,
        points: &str,
    ) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        let pts = serde_json::from_str(points)
            .map_or_else(|_| Vec::new(), |v| globe_mode_lsp::diagram::points(&v));
        globe_mode_lsp::diagram::add_connect(class, at, from, to, &pts).to_string()
    }

    /// 図に部品 `ty` の宣言を足す TextEdit の配列 `[{range, newText}]` の JSON（S265。LSP の `globe/addPart` と同じ形）。
    /// `(x, y)` は図の座標（2 単位に吸着）。package・function・record・type と分かる型・名前でない型は断って `null`。ファイルは書かない。
    pub fn add_part(&self, class: &str, text: &str, ty: &str, x: f64, y: f64) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        globe_mode_lsp::diagram::add_part(class, at, ty, [x, y], &|c| {
            self.tree_source(c).map(|(_, t)| t.to_string())
        })
        .to_string()
    }

    /// 部品の修飾 `(name = value)` を書く TextEdit の配列の JSON（S294。LSP の `globe/setModifier` と同じ形）。`modifiers` は `[{part, name, value}]` の JSON（`value` が空なら外す）。
    /// 断る場合（クラス・部品が無い・入れ子の名前・`each`/`final`・壊れた式）は理由を例外（文字列）で返す。ファイルは書かない。
    pub fn set_modifier(
        &self,
        class: &str,
        text: &str,
        modifiers: &str,
    ) -> Result<String, JsValue> {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        let m = serde_json::from_str(modifiers).map_err(|e| js_error(format!("modifiers: {e}")))?;
        globe_mode_lsp::diagram::set_modifiers(class, at, &m)
            .map(|v| v.to_string())
            .map_err(js_error)
    }

    /// 図の部品 `part` の宣言とつながる `connect` を消す TextEdit の配列の JSON（S281。LSP の `globe/deletePart` と同じ形）。消せなければ `null`。ファイルは書かない。
    pub fn delete_part(&self, class: &str, text: &str, part: &str) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        globe_mode_lsp::diagram::delete_part(class, at, part).to_string()
    }

    /// 図の `connect(from, to)` を消す TextEdit の配列の JSON（S281。LSP の `globe/deleteConnect` と同じ形）。無ければ `null`。ファイルは書かない。
    pub fn delete_connect(&self, class: &str, text: &str, from: &str, to: &str) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        globe_mode_lsp::diagram::delete_connect(class, at, from, to).to_string()
    }

    /// 図の結線 `connect(from, to)` の線の途中の点 `index` を (dx, dy) だけ動かす TextEdit の配列の JSON（S299。LSP の `globe/moveWaypoint` と同じ形）。断れば `null`。ファイルは書かない。
    #[allow(clippy::too_many_arguments)] // wasm-bindgen の入口は引数をフラットに渡す
    pub fn move_waypoint(
        &self,
        class: &str,
        text: &str,
        from: &str,
        to: &str,
        index: usize,
        dx: f64,
        dy: f64,
    ) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        globe_mode_lsp::diagram::move_waypoint(class, at, (from, to), index, (dx, dy)).to_string()
    }

    /// 図の結線の線に途中の点 `(x, y)` を足す TextEdit の配列の JSON（S299。LSP の `globe/addWaypoint` と同じ形。`ends` は `[[x1, y1], [x2, y2]]` の JSON で、`points` が無い結線にだけ使う）。断れば `null`。
    #[allow(clippy::too_many_arguments)] // wasm-bindgen の入口は引数をフラットに渡す
    pub fn add_waypoint(
        &self,
        class: &str,
        text: &str,
        from: &str,
        to: &str,
        index: usize,
        x: f64,
        y: f64,
        ends: &str,
    ) -> String {
        let at = (!text.is_empty()).then_some((text, 0, 0));
        let ends = serde_json::from_str(ends)
            .map_or_else(|_| Vec::new(), |v| globe_mode_lsp::diagram::points(&v));
        globe_mode_lsp::diagram::add_waypoint(class, at, (from, to), index, [x, y], &ends)
            .to_string()
    }

    /// 名前を `new_name` に変える LSP の `WorkspaceEdit`（`{changes: {ファイル名: [{range, newText}]}}`）の JSON（S161・S368。LSP の `globe/rename` と同じ形）。
    /// ワークスペースの文書の全部に届く（クラス名・継承した部品。ライブラリのファイルは変えない）。
    /// 断る場合（部品でもクラスでもない・別のファイルのクラス・ライブラリで宣言した部品・識別子でない・予約語・同じ階層に既にある）は理由を例外（文字列）で返す。
    pub fn rename(
        &self,
        file: &str,
        text: &str,
        line: u32,
        character: u32,
        new_name: &str,
    ) -> Result<String, JsValue> {
        let (docs, cur) = self.docs(file, text);
        self.with_resolver(|r| {
            globe_mode_lsp::definition::rename_at(r, &docs, cur, line, character, new_name)
        })
        .map(|v| v.to_string())
        .map_err(js_error)
    }

    /// ファイルを足すか、本文を差し替える。
    pub fn set_file(&mut self, name: &str, text: String) {
        self.put_file(name, text);
    }

    /// ファイルを除く。無ければ false。
    pub fn remove_file(&mut self, name: &str) -> bool {
        self.delete_file(name)
    }

    /// ワークスペースのファイルの名前（JSON の配列。区切りは `/`、昇順）。
    pub fn files(&self) -> String {
        serde_json::to_string(&self.inner.files().collect::<Vec<_>>()).unwrap_or_default()
    }

    /// 読み込んだライブラリのファイルの数。
    #[wasm_bindgen(getter)]
    pub fn library_files(&self) -> usize {
        self.inner.library_files()
    }

    /// ライブラリを読み込むのにかかった時間（ミリ秒）。
    #[wasm_bindgen(getter)]
    pub fn library_load_ms(&self) -> f64 {
        self.inner.library_load_ms()
    }

    /// 検査 → コンパイル → 実行（[`Request`] の JSON → [`Response`] の JSON）。入力の JSON が読めなければ
    /// 例外（文字列）を投げる。モデルの誤りや実行の失敗は例外にせず、出力の `ok` と `diagnostics` で返す。
    pub fn simulate(&mut self, request_json: &str) -> Result<String, JsValue> {
        let request = parse_request(request_json)?;
        to_json(&self.run(&request))
    }

    /// [`Workspace::simulate`] と同じだが、時系列を CSV でなく列ごとに返す（S051。[`SimColumns`]）。
    ///
    /// `on_progress` を渡すと、進捗のたびに `on_progress(stage, time, start_time, stop_time)` を同期で呼ぶ
    /// （ADR-0033、S133。`stage` は `"lowering"`・`"integration"` などの小文字、`time` は積分の t で、無ければ
    /// `undefined`）。関数が投げた例外は無視する。**関数が `true`（厳密に）を返すと、次の 1 歩の前に止めて、
    /// そこまでの列と `GM-I11004` を返す**（S157。1 本のスレッドの Worker は外から立てられないので、
    /// 呼び手が SharedArrayBuffer のフラグを読んで返す）。`push` の戻り値のような真の値では止まらない。
    pub fn simulate_columns(
        &mut self,
        request_json: &str,
        on_progress: Option<ProgressFn>,
    ) -> Result<SimColumns, JsValue> {
        let request = parse_request(request_json)?;
        let Some(f) = on_progress else {
            return Ok(self.run_columns(request));
        };
        let token = globe_mode::CancelToken::default();
        let mut notify = |p: &globe_mode::Progress| {
            let stage = p.stage.as_str();
            let stop = f.call4(&JsValue::NULL, stage, p.time, p.start_time, p.stop_time);
            if stop.is_ok_and(|v| v.as_bool() == Some(true)) {
                token.cancel();
            }
        };
        let handle = globe_mode::SimulateHandle {
            on_progress: Some(&mut notify),
            cancel: Some(token.clone()),
        };
        Ok(self.run_columns_observed(request, handle))
    }

    /// 複数のソルバで回す（S322、ADR-0040。`SimulateManyRequest` の JSON → [`ManyColumns`]）。ブラウザにはスレッドが無いので
    /// `parallel` は逐次に落とし、応答の `mode_note` に書く。`on_progress(stage, time, start_time, stop_time, solver)` を同期で呼び、
    /// 厳密に `true` を返すと全部の実行が次の区切りで止まる（`simulate_columns` と同じ）。
    pub fn simulate_many_columns(
        &mut self,
        request_json: &str,
        on_progress: Option<ProgressFn>,
    ) -> Result<ManyColumns, JsValue> {
        clear_last_panic();
        let request: globe_mode::SimulateManyRequest = serde_json::from_str(request_json)
            .map_err(|e| js_error(format!("入力の JSON が読めない: {e}")))?;
        let token = globe_mode::CancelToken::default();
        let mut notify = |_: usize, solver: &str, p: &globe_mode::Progress| {
            if let Some(f) = &on_progress {
                let stop = f.call5(
                    &JsValue::NULL,
                    p.stage.as_str(),
                    p.time,
                    p.start_time,
                    p.stop_time,
                    solver,
                );
                if stop.is_ok_and(|v| v.as_bool() == Some(true)) {
                    token.cancel();
                }
            }
        };
        let many = self.inner.simulate_many(
            &request,
            &now_ms,
            globe_mode::ManyHandle {
                on_progress: Some(&mut notify),
                cancel: Some(token.clone()),
            },
        );
        Ok(ManyColumns {
            response: to_json(&many.response)?,
            many,
        })
    }

    /// ソースの FMU（FMI `fmi_version`、2 か 3。build 無し）を zip のバイト列（`Uint8Array`）で返す（S144。UI は Blob にしてダウンロードする）。
    /// DAE まで変換できないなど、作れなければ例外（文字列）。
    pub fn export_fmu(&mut self, model: &str, fmi_version: u8) -> Result<Vec<u8>, JsValue> {
        self.inner
            .export_fmu_bytes(model, fmi_version)
            .map_err(js_error)
    }

    /// 上書きできるパラメータの一覧（S150）。`ParametersResponse` の JSON。DAE まで変換できなければ例外（診断の文）。
    pub fn tunable_parameters(&mut self, model: &str) -> Result<String, JsValue> {
        let r = self.inner.tunable_parameters(model).map_err(|ds| {
            js_error(
                ds.iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        to_json(&r)
    }

    /// パラメータ宣言の一覧（S248）。`ModelParametersResponse` の JSON。DAE まで変換できなければ例外（診断の文）。
    pub fn parameters(&mut self, model: &str) -> Result<String, JsValue> {
        let r = self.inner.parameters(model).map_err(|ds| {
            js_error(
                ds.iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        to_json(&r)
    }

    /// MultiBody の Shape の一覧（S395。3D のアニメーション）。`names_json` は結果の列の名前（`time` を含む）の JSON 配列。
    /// `Anim3dResponse` の JSON `{model, bodies, skipped}`（列の番号は `names` の位置。`shapeType` は束縛から引く）。DAE まで変換できなければ例外（診断の文）。
    pub fn anim3d(&mut self, model: &str, names_json: &str) -> Result<String, JsValue> {
        let names: Vec<String> =
            serde_json::from_str(names_json).map_err(|e| js_error(format!("names: {e}")))?;
        let r = self.inner.anim3d(model, &names).map_err(|ds| {
            js_error(
                ds.iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        to_json(&r)
    }

    /// モデルの線形化（S260）。`globe linearize --json` と同じ JSON `{model, time, x, u, y, x0, u0, y0, A, B, C, D}`。
    /// `time` が未指定なら実験の開始時刻、`parameters` は名前 → 数の上書きの JSON（空なら `{}`）。線形化できなければ例外（診断の文）。
    pub fn linearize(
        &mut self,
        model: &str,
        time: Option<f64>,
        parameters: &str,
    ) -> Result<String, JsValue> {
        let ov: std::collections::BTreeMap<String, f64> =
            serde_json::from_str(parameters).map_err(|e| js_error(format!("parameters: {e}")))?;
        let l = self.inner.linearize(model, &ov, time).map_err(|ds| {
            js_error(
                ds.iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        to_json(&globe_mode::linearization_json(model, &l))
    }

    /// モデルの検査だけ（S0〜S10。実行しない）。`CheckResponse` の JSON を返す（S041。ブラウザ UI の診断パネル用）。
    pub fn check(&mut self, model: &str) -> Result<String, JsValue> {
        to_json(&self.inner.check(model))
    }

    /// `check` の検査のフロントエンドを選ぶ版（S347）。`frontend` は `rumoca`・`native`（facade の `CheckFrontend`。知らない名前は例外）。
    /// feature `native` の無い build の `native` は `GM-U0006`（この build に入っていない）。
    pub fn check_with(&mut self, model: &str, frontend: &str) -> Result<String, JsValue> {
        let frontend: globe_mode::CheckFrontend = frontend.parse().map_err(js_error)?;
        to_json(&self.inner.check_with(model, frontend))
    }

    /// 方程式の BLT 分解（`globe blt --json` と同じ `BltReport` の JSON。S262）。検査が通らなければ例外（診断の文を `;` でつないだ文字列）。
    pub fn blt(&mut self, model: &str) -> Result<String, JsValue> {
        let r = self.inner.blt(model).map_err(|ds| {
            js_error(
                ds.iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        to_json(&r)
    }

    /// 変換の段ごとの要約（`globe stages --json` と同じ `StagesReport` の JSON。S282）。検査が通らなければ例外（診断の文を `;` でつないだ文字列）。
    pub fn stages(&mut self, model: &str) -> Result<String, JsValue> {
        let r = self.inner.stages(model).map_err(|ds| {
            js_error(
                ds.iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        to_json(&r)
    }

    /// connect グラフ（graphology の JSON。`graph.import(json)` で読める形。S046）。ライブラリとして読んだモデルも引ける（S079）。モデルが無ければ例外（文字列）。
    pub fn graph(&mut self, model: &str, depth: u32) -> Result<String, JsValue> {
        let g = self
            .inner
            .graph(model, depth)
            .map_err(|e| js_error(e.to_string()))?;
        to_json(&g.to_graphology())
    }

    /// ファイル（`set_file` に渡した名前）のアウトライン（`globe outline --json` と同じ `Outline` の JSON。S191）。
    /// ファイルが無いか、構文の誤りがあれば例外（文字列。誤りは最初の診断の `コード: 文`）。
    pub fn outline(&self, path: &str) -> Result<String, JsValue> {
        self.inner.outline_json(path).map_err(js_error)
    }

    /// `check` に渡すファイルの閉包（パスの昇順）の JSON の配列。モデルが無ければ `[]`（S191）。
    pub fn deps(&mut self, model: &str) -> Result<String, JsValue> {
        to_json(&self.inner.deps(model))
    }

    /// flat モデルの要約（`FlatSummary` の JSON）。flatten まで通らなければ `null`（S191）。
    pub fn flat(&mut self, model: &str) -> Result<String, JsValue> {
        to_json(&self.inner.flat(model))
    }
}

/// 一度きりの実行（JS から呼ぶ形）。ライブラリ無しで、`files` にすべてを入れる。
#[wasm_bindgen]
pub fn simulate(request_json: &str) -> Result<String, JsValue> {
    let request = parse_request(request_json)?;
    to_json(&run(&request))
}

/// 分割配信のライブラリ（S301）の閉包。`files_json` は名前 → 本文（まだ取っていないファイルは [`tree_stub`] の見出し）。
/// `closure` の答えに見出しのままのファイルが入っていたら、JS はその本文を取って `set_text` で替え、もう一度呼ぶ
/// （本文だけが参照を持つので、取るたびに閉包が広がる）。答えが全部本文になれば、全部読んだときの検査と同じ閉包。
#[wasm_bindgen]
#[derive(Debug)]
pub struct LibraryClosure(globe_mode::LibraryClosure);

#[wasm_bindgen]
impl LibraryClosure {
    #[wasm_bindgen(constructor)]
    pub fn js_new(files_json: &str) -> Result<LibraryClosure, JsValue> {
        let files: BTreeMap<String, String> = serde_json::from_str(files_json)
            .map_err(|e| js_error(format!("ライブラリの JSON が読めない: {e}")))?;
        Ok(LibraryClosure(globe_mode::LibraryClosure::new(files)))
    }

    /// ファイル `name` の本文を替える。
    pub fn set_text(&mut self, name: &str, text: &str) -> bool {
        self.0.set_text(name, text)
    }

    /// `model` と `user_texts_json`（文字列の配列。作業中の文書の本文）が使うファイルの名前の JSON の配列。
    /// `bases_only` なら `extends` の基底だけをたどる（アイコンなど、クラス 1 つの `extends` の鎖だけが要るとき）。
    pub fn closure(
        &mut self,
        model: &str,
        user_texts_json: &str,
        bases_only: bool,
    ) -> Result<String, JsValue> {
        let texts: Vec<String> = serde_json::from_str(user_texts_json)
            .map_err(|e| js_error(format!("文書の JSON が読めない: {e}")))?;
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        to_json(&self.0.closure(model, &texts, bases_only))
    }
}

/// S308: ファイルごとの直接の依存（名前 → 名前の配列の JSON）。pack が、塊ごとの「参照する他の塊」を作る。
/// `files_json` は名前 → 本文（見出しでなく全部の本文）。
#[wasm_bindgen]
pub fn file_deps(files_json: &str) -> Result<String, JsValue> {
    let files: BTreeMap<String, String> = serde_json::from_str(files_json)
        .map_err(|e| js_error(format!("ライブラリの JSON が読めない: {e}")))?;
    to_json(&globe_mode::LibraryClosure::new(files).direct_deps())
}

/// ファイルの本文の代わりに配る見出し（[`globe_mode_fmt::tree_stub`]）。見出しが読めなければ `undefined`（本文のまま配る）。
#[wasm_bindgen]
pub fn tree_stub(text: &str) -> Option<String> {
    globe_mode_fmt::tree_stub(text)
}

/// ソルバの登録表（`globe_mode_sim::solvers::SOLVERS` の JSON の配列）。
#[wasm_bindgen]
pub fn solvers() -> String {
    solvers_json()
}

/// [`solvers`] の中身（Rust から呼ぶ形）。
pub fn solvers_json() -> String {
    serde_json::to_string(globe_mode::solvers()).unwrap_or_default()
}

/// 版（Cargo の版）。
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// wasm の線形メモリの大きさ（バイト）。線形メモリは縮まないので、呼んだ時点までの最大と同じ。
#[wasm_bindgen]
pub fn memory_bytes() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        (core::arch::wasm32::memory_size(0) * 65536) as f64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

/// 最後の panic の文言（場所を含む）。panic していなければ undefined。
#[wasm_bindgen]
pub fn last_panic() -> Option<String> {
    LAST_PANIC.lock().ok().and_then(|g| g.clone())
}

fn clear_last_panic() {
    if let Ok(mut g) = LAST_PANIC.lock() {
        *g = None;
    }
}

/// panic の hook を試すために、わざと panic する（試験用）。
#[doc(hidden)]
#[wasm_bindgen]
pub fn panic_for_test(message: &str) {
    panic!("{message}");
}

#[wasm_bindgen]
extern "C" {
    /// JS の関数（`simulate_columns` の進捗の受け手。js-sys を足さないための最小の宣言）
    #[wasm_bindgen(js_name = Function)]
    pub type ProgressFn;
    #[wasm_bindgen(method, catch, js_name = call)]
    fn call4(
        this: &ProgressFn,
        context: &JsValue,
        stage: &str,
        time: Option<f64>,
        start_time: f64,
        stop_time: f64,
    ) -> Result<JsValue, JsValue>;
    /// `call4` に、どのソルバの進捗かを足したもの（`simulate_many_columns`）
    #[wasm_bindgen(method, catch, js_name = call)]
    fn call5(
        this: &ProgressFn,
        context: &JsValue,
        stage: &str,
        time: Option<f64>,
        start_time: f64,
        stop_time: f64,
        solver: &str,
    ) -> Result<JsValue, JsValue>;
}

static LAST_PANIC: Mutex<Option<String>> = Mutex::new(None);

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(message: &str);
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn performance_now() -> f64;
}

/// panic の hook を差す（文言を残し、JS の console.error にも出す）。依存を足さずに
/// console_error_panic_hook と同じことをする。モジュールを読み込んだときに一度だけ呼ばれる。
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let message = info.to_string();
        if let Ok(mut g) = LAST_PANIC.lock() {
            *g = Some(message.clone());
        }
        console_error(&message);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #12: 読んだあとも残る panic の文言が、次の実行・作り直しで別の失敗の原因と誤られない
    #[test]
    fn a_new_call_clears_the_last_panic() {
        let stale = || *LAST_PANIC.lock().unwrap() = Some("古い panic".to_string());
        stale();
        assert_eq!(last_panic().as_deref(), Some("古い panic"));
        Workspace::js_new(None, None, None).unwrap();
        assert_eq!(last_panic(), None, "js_new");
        stale();
        simulate(r#"{"model":"X"}"#).unwrap();
        assert_eq!(last_panic(), None, "simulate");
        let mut ws = Workspace::new();
        stale();
        ws.simulate(r#"{"model":"X"}"#).unwrap();
        assert_eq!(last_panic(), None, "Workspace::simulate");
        stale();
        ws.simulate_columns(r#"{"model":"X"}"#, None).unwrap();
        assert_eq!(last_panic(), None, "simulate_columns");
    }
}
