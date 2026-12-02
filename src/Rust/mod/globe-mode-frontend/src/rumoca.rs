//! Rumoca（Apache-2.0、https://github.com/CogniPilot/rumoca）のアダプタ。
//!
//! Rumoca の型を使ってよいのはこのファイルだけ。外へは中立 IR と GlobeMode の診断だけを出す。

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use globe_mode_core::{Diagnostic, Stage, TextRange, codes};
use globe_mode_fmt::LibraryTree;
use globe_mode_ir::{
    BalanceCount, Causality, ClassKind, ClassOutline, ComponentOutline, Connect, ConnectPrefix,
    DaeCounts, Experiment, FlatSummary, ModelParameter, Outline,
};
use rumoca_compile::compile::{
    Dae, FailedPhase, FlatModel, PhaseResult, SourceRootKind, StrictCompileReport,
    StructuralOverride, VariableRole,
};
use rumoca_compile::parsing::{ParseError, ast};
use rumoca_compile::source_roots::parse_source_root_with_cache;
use rumoca_compile::{Session, SessionConfig};
use rumoca_ir_dae::{DaeLiteral, ExpressionOperation, ScalarType};

use crate::split_library::SplitLibrary;
use crate::{CheckReport, Frontend, Source};

/// Phase A のフロントエンド。
#[derive(Debug, Clone, Default)]
pub struct RumocaFrontend {
    _private: (),
}

impl RumocaFrontend {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Frontend for RumocaFrontend {
    fn outline(&self, source: Source<'_>) -> Result<Outline, Vec<Diagnostic>> {
        match rumoca_compile::parsing::parse_source_to_ast_with_errors(source.text, source.name) {
            Ok(def) => Ok(Outline {
                within: def.within.as_ref().map(ToString::to_string),
                classes: def.classes.values().map(class_outline).collect(),
            }),
            Err(errors) => Err(errors
                .iter()
                .map(|e| parse_diagnostic(source.name, e))
                .collect()),
        }
    }

    /// 1 回限りの検査。毎回ライブラリを読み直すので、繰り返すなら [`Checker`] を使う。
    fn check(&self, sources: &[Source<'_>], libraries: &[&Path], model: &str) -> CheckReport {
        // S0 はライブラリを読む前に見る（構文の誤りは、ライブラリの有無に関係なく先に出す）
        let mut report = CheckReport::new(model);
        report.diagnostics = syntax_diagnostics(sources);
        if !report.passed() {
            return report;
        }
        match Checker::new(libraries) {
            Ok(checker) => checker.check_parsed(sources, model),
            Err(diagnostics) => {
                report.diagnostics = diagnostics;
                report
            }
        }
    }
}

/// ライブラリ（MSL など）を一度だけ読み、モデルの検査を繰り返す検査器。
///
/// Rumoca の `Session` を `Arc<Mutex<_>>` で持つ（salsa の外の値。ADR-0005）。
/// - ライブラリは [`Checker::new`] で 1 回だけ読む（DurableExternal）。
/// - [`Checker::check`] は、渡された文書を Session に足し（本文が変わったものだけ差し替え）、
///   渡されなかった文書を取り除いてからコンパイルする。文書を変えなければ、Rumoca は解決済みの
///   状態とモデルごとの結果を使い回す。
/// - [`Checker::check_retaining`] は、渡されなかった文書も残す（文書の和集合を持つ。S010）。
///   Rumoca は文書を 1 つでも足すか除くと、ライブラリ（MSL）ごと解決し直す（約 1.8 s）ので、
///   閉包の違うモデルへ切り替えるたびに組をそろえると、そのたびに解決し直すことになる。
///   残した文書の本文が変わったら（消えたら）、持ち主が [`Checker::document_changed`] で知らせる。
/// - 検査の途中で Rumoca が panic して Mutex が毒されたら、次の検査でライブラリを読んだ直後の
///   状態に戻して続ける（`catch_unwind` で包んで使うとき）。
///
/// `Clone` は同じ Session と、同じ文書の持ち主を共有する（持ち主を分けるなら [`Checker::new_handle`]）。
#[derive(Clone)]
pub struct Checker {
    state: Arc<Mutex<CheckerState>>,
    libraries: Arc<[PathBuf]>,
    /// [`Checker::check_retaining`] で残す文書の持ち主
    owner: u64,
    /// ライブラリのうち読み飛ばしたファイル（S066）。空なら全部読めた
    skipped: Arc<[SkippedFile]>,
    /// `skipped` を知らせる警告（`GM-W1001`）。検査のたびに結果の診断へ足す
    warnings: Arc<[Diagnostic]>,
}

/// ライブラリのうち、読めずに読み飛ばしたファイル（S066）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFile {
    pub path: PathBuf,
    /// 読めなかった理由（構文の誤りの最初の 1 行）
    pub reason: String,
}

/// 文書の持ち主の番号を配る（検査器の取っ手ごとに別の番号）。
static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);

fn next_owner() -> u64 {
    NEXT_OWNER.fetch_add(1, Ordering::Relaxed)
}

struct CheckerState {
    session: Session,
    /// ライブラリだけを読んだ直後の写し（Mutex が毒されたときに戻す先）
    pristine: Session,
    /// Session に足してある文書（名前 → 記録）
    documents: HashMap<String, DocumentRecord>,
    /// ライブラリのトップレベルのクラスの完全修飾名（残した文書と名前がぶつかるかを見る）
    library_classes: HashSet<String>,
    /// 分割読み込み（[`Checker::with_library_sources_split`]）のライブラリ。None なら全部を読んである
    split: Option<SplitState>,
}

/// 分割読み込みのライブラリと、Session に読んであるファイル（増えるだけで減らない。S037）。
struct SplitState {
    set_id: String,
    library: SplitLibrary,
    loaded: BTreeSet<usize>,
    /// 読んだファイルのうち構文の誤りで読み飛ばしたものの警告（`GM-W1001`。S071）
    warning: Option<Diagnostic>,
}

/// Session に足してある文書 1 つの記録。
struct DocumentRecord {
    text: String,
    /// [`Checker::check_retaining`] で足した持ち主。`check` で足したものは None（次に渡されなければ除く）
    owner: Option<u64>,
    /// トップレベルのクラスの完全修飾名（`within` を付けたもの）
    classes: Vec<String>,
}

impl std::fmt::Debug for Checker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let documents = self
            .state
            .lock()
            .map(|s| s.documents.len())
            .unwrap_or_default();
        f.debug_struct("Checker")
            .field("libraries", &self.libraries)
            .field("documents", &documents)
            .finish()
    }
}

/// DAE まで変換したモデル（S011）。実行系（`globe-mode-exec`）に渡す。
///
/// Rumoca の DAE を `Arc` で持つ（Session の結果と共有するので写さない）。中身に手が届くのは
/// [`CompiledModel::rumoca_dae`] だけで、使ってよいのは `globe-mode-exec` だけ（ADR-0002、ADR-0013）。
#[derive(Clone)]
pub struct CompiledModel {
    /// モデルの完全修飾名
    pub model: String,
    /// モデルの experiment annotation（根のクラスの本文を読み直した生の値。S010 の S10 と同じ）
    pub experiment: Option<Experiment>,
    dae: Arc<Dae>,
    /// 変数の名前 → その Enumeration 型（S224。flat モデルから取る。DAE は型の名前もリテラルの名前も持たない）
    enums: Arc<BTreeMap<String, EnumType>>,
    /// パラメータ宣言（S248。flat モデルから取る）
    params: Arc<Vec<ModelParameter>>,
}

/// Enumeration 型（S224）。リテラル `literals[i]` の ordinal は `i + 1`（FMI の `Item` の `value` と同じ）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumType {
    /// 型の完全修飾名（例 `Pkg.Model.Speed`）
    pub name: String,
    /// 完全修飾名（S298。`name` は Rumoca の flat が持つ書いた通りの名前で、`Speed` のように修飾が無いことがある。修飾に
    /// `型.リテラル` と書くのに使う。同じ末尾の名前の型が複数あれば先に見つかったもの。見つからなければ `name`）
    pub qualified: String,
    pub literals: Vec<String>,
}

impl CompiledModel {
    /// 変数 `name` の Enumeration 型。配列の要素 `v[1]` は `v` の型。Enumeration でなければ None。
    pub fn enum_type_of(&self, name: &str) -> Option<&EnumType> {
        self.enums.get(name.split('[').next().unwrap_or(name))
    }

    /// パラメータ宣言（`comp.k` の形の名前。宣言の修飾を反映した既定値。S248）。
    pub fn parameters(&self) -> &[ModelParameter] {
        &self.params
    }

    /// 文字列リテラルを start か束縛に持つスカラーの String パラメータ（名前, 値）。式や配列のものは含めない。
    pub fn string_parameters(&self) -> Vec<(String, String)> {
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.dae.inspect(|view| {
                let mut out = Vec::new();
                for (_, v) in view.variables() {
                    if v.role() != VariableRole::Parameter
                        || v.value_type().scalar_type() != ScalarType::String
                        || v.value_type().scalar_count() != Some(1)
                    {
                        continue;
                    }
                    let Some(e) = v
                        .start()
                        .or_else(|| v.binding())
                        .and_then(|e| view.expression(e))
                    else {
                        continue;
                    };
                    if let ExpressionOperation::Literal(DaeLiteral::String(t)) = e.operation() {
                        out.push((v.name().to_string(), t.clone()));
                    }
                }
                out
            })
        }));
        caught.unwrap_or_default()
    }

    /// 実行の結果の列の数の見積もり（パラメータと定数を除くスカラーの変数の数。出力の点数 × 列の上限の検査に使う。#174）。
    pub fn output_column_count(&self) -> usize {
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.dae.inspect(|view| {
                view.variables()
                    .filter(|(_, v)| {
                        !matches!(v.role(), VariableRole::Parameter | VariableRole::Constant)
                    })
                    .map(|(_, v)| v.value_type().scalar_count().unwrap_or(1))
                    .sum()
            })
        }));
        caught.unwrap_or(0)
    }

    /// S266: 方程式 × 未知数の構造と、方程式が参照する入力・パラメータ・`time`（FMU の `dependencies` 用）。
    pub fn dae_structure_with_knowns(
        &self,
    ) -> Result<(globe_mode_ir::DaeStructure, globe_mode_ir::KnownRefs), String> {
        crate::structure::extract_with_knowns(&self.dae)
    }

    /// Rumoca の DAE。`globe-mode-exec` だけが使う。
    #[doc(hidden)]
    pub fn rumoca_dae(&self) -> &Arc<Dae> {
        &self.dae
    }

    /// DAE の状態（`der()` の付く変数。状態選択の前の名前で、配列はスカラーごと）の名前。実行の結果では状態選択で
    /// `$state_coordinates[i]` に替わり、元の変数が代数に見えることがある。プロットの既定の選び方に使う（S190）。
    pub fn state_names(&self) -> Vec<String> {
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.dae.inspect(|view| {
                let mut names = Vec::new();
                for (_, v) in view.variables() {
                    if v.role() != VariableRole::State {
                        continue;
                    }
                    let count = v.value_type().scalar_count().unwrap_or(1);
                    names.extend(
                        (0..count)
                            .map(|i| v.scalar_name(i).unwrap_or_else(|| v.name().to_string())),
                    );
                }
                names
            })
        }));
        caught.unwrap_or_default()
    }
}

impl std::fmt::Debug for CompiledModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompiledModel")
            .field("model", &self.model)
            .field("experiment", &self.experiment)
            .finish_non_exhaustive()
    }
}

/// Rumoca 自身の構造解析（`phase_structural::analyze`）の数。自前の S6 との照合に使う。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReferenceStructure {
    pub n_equations: usize,
    pub n_unknowns: usize,
    /// 最大マッチングの大きさ
    pub matching: usize,
    /// 代数ループ（BLT の大きさ 2 以上のブロック）の大きさ（方程式の数、昇順）。自前の S9 との照合に使う（S010）
    pub loops: Vec<usize>,
}

/// ルート `lib` の `.mo` を 1 つずつ読み、読めたものだけを返す（S066）。Rumoca の `parse_source_root_with_cache` は、
/// 1 ファイルでも構文の誤りだと、あるいはパッケージ配置の検査（PKG-0xx）に合わないと、ルート全体を断る。
/// 読めなかったファイルは `skipped` に、知らせる警告は `warnings` に足す。読めるファイルが 1 つも無ければ Err（理由）。
///
/// shortcut: Rumoca の配置の検査は呼べない（非公開）。`package.mo` の無いディレクトリや `within` の綴りの合わない
/// ファイルも、そのまま文書として入れる（名前は `within` で決まるので解決には効かない）。
fn read_tolerant(
    lib: &Path,
    reasons: &[String],
    warnings: &mut Vec<Diagnostic>,
    skipped: &mut Vec<SkippedFile>,
) -> Result<Vec<(String, ast::StoredDefinition)>, Vec<String>> {
    let mut files = Vec::new();
    collect_mo_files(lib, &mut files).map_err(|e| vec![format!("{}: {e}", lib.display())])?;
    files.sort();
    if files.is_empty() {
        return Err(reasons.to_vec());
    }
    let (documents, failures) = rumoca_compile::parsing::parse_files_parallel_lenient(&files);
    // lenient の失敗は「Failed to parse file: パス」だけなので、理由は構文の誤りの最初の 1 件を読み直して得る
    let failures: Vec<(String, String)> = failures
        .into_iter()
        .map(|(f, m)| {
            let reason = std::fs::read_to_string(&f)
                .ok()
                .and_then(|text| syntax_reason(&f, &text))
                .unwrap_or(m);
            (f, reason)
        })
        .collect();
    if documents.is_empty() {
        return Err(failures
            .iter()
            .map(|(f, m)| format!("{f}: {}", first_line(m)))
            .collect());
    }
    let d = if failures.is_empty() {
        // 構文は全部読めた。配置の検査だけが断っていた
        Diagnostic::warning(
            codes::LIBRARY_PARTIAL,
            Stage::S1,
            format!(
                "ライブラリ {} をパッケージ配置の検査を飛ばして読んだ",
                lib.display()
            ),
        )
        .note(first_line(reasons.first().map_or("", String::as_str)))
    } else {
        skipped_warning(&lib.display().to_string(), &failures)
    };
    warnings.push(d);
    skipped.extend(to_skipped(failures));
    Ok(documents)
}

/// 構文の誤りの最初の 1 件の文言。lenient の失敗は「Failed to parse file: パス」だけなので読み直して得る。
fn syntax_reason(name: &str, text: &str) -> Option<String> {
    let errors = rumoca_compile::parsing::parse_source_to_ast_with_errors(text, name).err()?;
    errors.first().map(|e| parse_diagnostic(name, e).message)
}

fn first_line(m: &str) -> String {
    m.lines().next().unwrap_or_default().to_string()
}

/// 読み飛ばしたファイル（名前, 理由）を知らせる S1 の警告（`GM-W1001`）。ディスクと in-memory で共有する（S071）。
fn skipped_warning(lib: &str, failures: &[(String, String)]) -> Diagnostic {
    let mut d = Diagnostic::warning(
        codes::LIBRARY_PARTIAL,
        Stage::S1,
        format!(
            "ライブラリ {lib} の {} ファイルを読めず、読み飛ばした",
            failures.len()
        ),
    );
    for (f, m) in failures.iter().take(5) {
        d = d.note(format!("{f}: {}", first_line(m)));
    }
    if failures.len() > 5 {
        d = d.note(format!("ほか {} ファイル", failures.len() - 5));
    }
    d
}

fn to_skipped(failures: Vec<(String, String)>) -> impl Iterator<Item = SkippedFile> {
    failures.into_iter().map(|(f, m)| SkippedFile {
        path: PathBuf::from(f),
        reason: first_line(&m),
    })
}

/// 本文の組を 1 つずつ読み、読めた文書と読めなかったもの（名前, 理由）に分ける（S071。in-memory の寛容な読み込み）。
fn parse_sources_lenient<'a>(
    sources: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> (
    Vec<rumoca_compile::compile::ParsedSourceDocument>,
    Vec<(String, String)>,
) {
    let mut documents = Vec::new();
    let mut failures = Vec::new();
    for (name, text) in sources {
        let text: &str = &crate::blank_bom(text);
        match rumoca_compile::compile::ParsedSourceDocument::parse(name, text) {
            Ok(doc) => documents.push(doc),
            Err(e) => failures.push((
                name.to_string(),
                syntax_reason(name, text).unwrap_or_else(|| e.to_string()),
            )),
        }
    }
    (documents, failures)
}

/// S238: `model` と `user_texts`（利用者のファイルの本文）が使うライブラリのファイル（分割読み込みと同じ閉包。
/// 外側の `package.mo` と、クラスの見つからないファイルを含む）の名前。FMU の `resources/lib` に入れるものを選ぶのに使う。
pub fn library_closure(library: &[Source<'_>], model: &str, user_texts: &[&str]) -> Vec<String> {
    let mut lib = SplitLibrary::new(
        library
            .iter()
            .map(|s| (s.name.to_string(), s.text.to_string())),
    );
    let mut need = lib.closure(model, user_texts.iter().copied());
    need.extend(lib.unindexed());
    need.into_iter()
        .map(|n| lib.file(n).0.to_string())
        .collect()
}

/// S301: ブラウザの分割配信（見出しだけのファイルを本文に替えながら閉包を求め直す）で、ファイルの走査の記憶を持ち越す
/// [`library_closure`]。`new` に渡すのは（名前, 本文か見出し）。本文を取ったら `set_text` で替える。
pub struct LibraryClosure(SplitLibrary);

impl std::fmt::Debug for LibraryClosure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryClosure")
            .field("files", &self.0.len())
            .finish()
    }
}

impl LibraryClosure {
    pub fn new(sources: impl IntoIterator<Item = (String, String)>) -> Self {
        LibraryClosure(SplitLibrary::new(sources))
    }

    /// ファイル `name` の本文を差し替える。無い名前は false。
    pub fn set_text(&mut self, name: &str, text: &str) -> bool {
        self.0.set_text(name, text)
    }

    /// S308: ファイルごとの直接の依存（名前 → 名前の配列。依存の無いファイルは載せない）。pack が塊の依存を作る。
    pub fn direct_deps(&mut self) -> std::collections::BTreeMap<String, Vec<String>> {
        let mut out = std::collections::BTreeMap::new();
        for n in 0..self.0.len() {
            let deps: Vec<String> = self
                .0
                .direct_deps(n)
                .into_iter()
                .filter(|&d| d != n)
                .map(|d| self.0.file(d).0.to_string())
                .collect();
            if !deps.is_empty() {
                out.insert(self.0.file(n).0.to_string(), deps);
            }
        }
        out
    }

    /// [`library_closure`] と同じ（外側の `package.mo` と、クラスの見つからないファイルを含む）。`bases_only` なら、
    /// `extends` の基底だけをたどる（アイコンなど、クラス 1 つの `extends` の鎖だけが要るとき）。
    pub fn closure(&mut self, model: &str, user_texts: &[&str], bases_only: bool) -> Vec<String> {
        let mut need = self
            .0
            .closure_within(model, user_texts.iter().copied(), bases_only);
        need.extend(self.0.unindexed());
        need.into_iter()
            .map(|n| self.0.file(n).0.to_string())
            .collect()
    }
}

/// S243: [`library_closure`] のファイルから、使わない入れ子のクラスも落とした（名前, 本文）。
/// クラスを落とすと、それだけから参照されていたファイルも要らなくなるので、変わらなくなるまで閉包を取り直す。
/// 字句に分けられない利用者の本文なら、クラスは落とさない（ファイルだけの閉包を返す）。
pub fn library_slice(
    library: &[Source<'_>],
    model: &str,
    user_texts: &[&str],
) -> Vec<(String, String)> {
    let names = library_closure(library, model, user_texts);
    let mut keep: Vec<(String, String)> = library
        .iter()
        .filter(|s| names.iter().any(|n| n == s.name))
        .map(|s| (s.name.to_string(), s.text.to_string()))
        .collect();
    let mut seed: HashSet<String> = model.split('.').map(str::to_string).collect();
    for t in user_texts {
        let Ok(toks) = globe_mode_fmt::lex(t) else {
            return keep;
        };
        seed.extend(
            toks.iter()
                .filter(|t| t.kind == globe_mode_fmt::Kind::Ident)
                .map(|t| t.text.to_string()),
        );
    }
    loop {
        let texts: Vec<&str> = keep.iter().map(|(_, t)| t.as_str()).collect();
        let pruned: Vec<(String, String)> = keep
            .iter()
            .zip(globe_mode_fmt::prune_classes(&texts, &seed))
            .map(|((n, _), t)| (n.clone(), t))
            .collect();
        let sources: Vec<Source> = pruned
            .iter()
            .map(|(n, t)| Source { name: n, text: t })
            .collect();
        let next = library_closure(&sources, model, user_texts);
        if next.len() == pruned.len() {
            return pruned;
        }
        keep = pruned
            .into_iter()
            .filter(|(n, _)| next.contains(n))
            .collect();
    }
}

/// `dir` の下の `.mo`（`.` で始まる名前は飛ばす）。ディレクトリの読み込み（全部読む・分割とも）、facade、db が共有する走査（#31）。
pub fn collect_mo_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if dir.is_file() {
        out.push(dir.to_path_buf());
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        {
            continue;
        }
        if path.is_dir() {
            // `X.mo` と `X/`（`package.mo` 無し）が並ぶ配置（AixLib の `RadiatorTypes`。PKG-008）は、両方を読むと
            // 同じクラスが二重になり（EM001）全モデルが断られる。`X.mo` を正とし、`X/` は読まない（S068）
            if !path.join("package.mo").exists() && path.with_extension("mo").is_file() {
                continue;
            }
            collect_mo_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "mo") {
            out.push(path);
        }
    }
    Ok(())
}

impl Checker {
    /// ライブラリのディレクトリを読み込む。読めなければ S1 の診断（`GM-E1003`）。
    ///
    /// 構文の誤りのファイルがあっても断らず、読めるファイルだけで読む（S066）。読み飛ばしたファイルは
    /// [`Checker::skipped_library_files`] と、検査の結果の S1 の警告（`GM-W1001`）で知らせる。
    pub fn new(libraries: &[&Path]) -> Result<Checker, Vec<Diagnostic>> {
        let mut session = Session::new(SessionConfig::default());
        // ライブラリ（MSL など）。めったに変わらないので DurableExternal として読む。
        let fail = |lib: &Path, notes: &[String]| {
            let mut d = Diagnostic::error(
                codes::LIBRARY,
                Stage::S1,
                format!("ライブラリ {} を読み込めない", lib.display()),
            );
            for msg in notes.iter().take(5) {
                d = d.note(msg.clone());
            }
            vec![d]
        };
        let mut skipped = Vec::new();
        let mut warnings = Vec::new();
        // 読み込めたファイルの組。None なら `load_source_root_tolerant` が Session に入れた（ルート 1 つで全部読めた）
        let mut pending = None;
        if let [lib] = libraries {
            let load = session.load_source_root_tolerant(
                &format!("library:{}", lib.display()),
                SourceRootKind::DurableExternal,
                lib,
                None,
            );
            if !load.diagnostics.is_empty() {
                // 構文の誤りのファイルがあると全体を断られる。読めるファイルだけで読み直す（S066）
                let docs = read_tolerant(lib, &load.diagnostics, &mut warnings, &mut skipped)
                    .map_err(|notes| fail(lib, &notes))?;
                pending = Some(docs);
            } else if load.parsed_file_count == 0 {
                return Err(fail(lib, &[]));
            }
        } else if !libraries.is_empty() {
            // 2 つ以上のルートは 1 つの組にまとめて Session に入れる。ルートごとに `load_source_root_tolerant` すると、
            // Rumoca がルートごとに作る意味の要約（SourceRootSemanticSummary）が、そのルートの中だけで名前を引いた
            // 結果になり、別のルートの名前（MSL の `Modelica.Units.SI`）を引くライブラリが ER002 になる（S063）
            let mut documents = Vec::new();
            for lib in libraries {
                match parse_source_root_with_cache(lib) {
                    Ok(parsed) if parsed.file_count > 0 => documents.extend(parsed.documents),
                    Ok(_) => return Err(fail(lib, &[])),
                    Err(e) => {
                        let reason = [format!("Failed to load source root: {e:#}")];
                        let docs = read_tolerant(lib, &reason, &mut warnings, &mut skipped)
                            .map_err(|notes| fail(lib, &notes))?;
                        documents.extend(docs);
                    }
                }
            }
            pending = Some(documents);
        }
        if let Some(documents) = pending {
            let name: Vec<String> = libraries.iter().map(|p| p.display().to_string()).collect();
            session.replace_parsed_source_set(
                &format!("library:{}", name.join(",")),
                SourceRootKind::DurableExternal,
                documents,
                None,
            );
        }
        let library_classes = session
            .document_uris()
            .into_iter()
            .filter_map(|uri| session.get_document(uri).and_then(|d| d.parsed()))
            .flat_map(top_level_classes)
            .collect();
        Ok(Checker {
            state: Arc::new(Mutex::new(CheckerState {
                pristine: session.clone(),
                session,
                documents: HashMap::new(),
                library_classes,
                split: None,
            })),
            libraries: libraries.iter().map(|p| p.to_path_buf()).collect(),
            owner: next_owner(),
            skipped: skipped.into(),
            warnings: warnings.into(),
        })
    }

    /// ライブラリを、ディレクトリの代わりにファイルの組（名前 → 本文）で読み込む（S012。wasm32 には
    /// ファイルシステムが無い）。[`Checker::new`] と同じく DurableExternal の組として Session に入れるので、
    /// ライブラリの文書は検査のたびに渡し直さない。構文の誤りのあるファイルは [`Checker::new`] と同じく読み飛ばし、
    /// `GM-W1001` で知らせる（S071）。読めるファイルが 1 つも無ければ S1 の診断（`GM-E1003`）。
    ///
    /// `name` は組の名前（診断に出す）。[`Checker::libraries`] は組の名前 `library:<name>` を 1 つだけ返す
    /// （ディレクトリではない。ライブラリがあることを示し、モデルの事前確認をライブラリのあるときと同じにする）。
    pub fn with_library_sources(
        name: &str,
        sources: &[Source<'_>],
    ) -> Result<Checker, Vec<Diagnostic>> {
        let mut session = Session::new(SessionConfig::default());
        let (documents, failures) = parse_sources_lenient(sources.iter().map(|s| (s.name, s.text)));
        if documents.is_empty() {
            let errors: Vec<String> = failures
                .iter()
                .map(|(f, m)| format!("{f}: {}", first_line(m)))
                .collect();
            let mut d = library_error(name, &errors);
            if errors.is_empty() {
                d = d.note("ファイルが 1 つも無い");
            }
            return Err(vec![d]);
        }
        let warnings: Vec<Diagnostic> = (!failures.is_empty())
            .then(|| skipped_warning(name, &failures))
            .into_iter()
            .collect();
        let set_id = format!("library:{name}");
        session.replace_in_memory_source_set(
            &set_id,
            SourceRootKind::DurableExternal,
            documents,
            None,
        );
        let library_classes = session
            .document_uris()
            .into_iter()
            .filter_map(|uri| session.get_document(uri).and_then(|d| d.parsed()))
            .flat_map(top_level_classes)
            .collect();
        Ok(Checker {
            state: Arc::new(Mutex::new(CheckerState {
                pristine: session.clone(),
                session,
                documents: HashMap::new(),
                library_classes,
                split: None,
            })),
            libraries: Arc::from(vec![PathBuf::from(set_id)]),
            owner: next_owner(),
            skipped: to_skipped(failures).collect(),
            warnings: warnings.into(),
        })
    }

    /// [`Checker::with_library_sources`] と同じ入力で、ライブラリを分割して読む（S037）。ファイルは本文のまま持ち、
    /// 検査のたびにモデルと文書が使うファイルだけを（足りなければ）Session に足す。読んだものは外さない。
    ///
    /// MSL を全部読むと wasm の線形メモリが 262 MiB（`ChuaCircuit` の後 513 MiB）になる。使うファイルだけなら
    /// 292 / 2556 ファイルで済む。選び方は [`crate::split_library`]。足すたびに Rumoca はライブラリを解決し直す。
    ///
    /// 構文の誤りのファイルは、そのファイルを読むときに読み飛ばし、以降の検査の結果に `GM-W1001` を付ける（S071）。
    /// 索引に載らないファイル（クラスが見つからない）は、ここですぐ読んで確かめる。読めるファイルが 1 つも無ければ
    /// S1 の診断（`GM-E1003`）。
    ///
    /// shortcut: 読み飛ばしは読んだファイルの分しか分からないので、[`Checker::skipped_library_files`] と
    /// [`Checker::library_warnings`] には出ない（検査の結果にだけ出る）。要るなら作るときに全部の構文を確かめる。
    pub fn with_library_sources_split(
        name: &str,
        sources: &[Source<'_>],
    ) -> Result<Checker, Vec<Diagnostic>> {
        let library = SplitLibrary::new(
            sources
                .iter()
                .map(|s| (s.name.to_string(), s.text.to_string())),
        );
        if library.len() == 0 {
            return Err(vec![library_error(name, &[]).note("ファイルが 1 つも無い")]);
        }
        let set_id = format!("library:{name}");
        let library_classes = library.class_names().map(str::to_string).collect();
        let loaded: BTreeSet<usize> = library.unindexed().iter().copied().collect();
        let (session, failures) = library_session(&set_id, &library, &loaded);
        if failures.len() == library.len() {
            let errors: Vec<String> = failures
                .iter()
                .map(|(f, m)| format!("{f}: {}", first_line(m)))
                .collect();
            return Err(vec![library_error(name, &errors)]);
        }
        Ok(Checker {
            state: Arc::new(Mutex::new(CheckerState {
                pristine: session.clone(),
                session,
                documents: HashMap::new(),
                library_classes,
                split: Some(SplitState {
                    warning: (!failures.is_empty()).then(|| skipped_warning(name, &failures)),
                    set_id: set_id.clone(),
                    library,
                    loaded,
                }),
            })),
            libraries: Arc::from(vec![PathBuf::from(set_id)]),
            owner: next_owner(),
            skipped: Arc::default(),
            warnings: Arc::default(),
        })
    }

    /// 同じ Session を共有し、文書の持ち主だけを分けた取っ手。
    ///
    /// [`Checker::check_retaining`] は、自分の取っ手が足した文書だけを残す（ほかの取っ手が足した文書は、
    /// 渡されなければ取り除く）。ワークスペースの違う DB が 1 つの Session を共有しても、互いの文書を
    /// 見ないようにするため。
    pub fn new_handle(&self) -> Checker {
        Checker {
            owner: next_owner(),
            ..self.clone()
        }
    }

    /// 読み込んだライブラリのディレクトリ。
    pub fn libraries(&self) -> &[PathBuf] {
        &self.libraries
    }

    /// ライブラリを一部だけ読んだことを知らせる警告（`GM-W1001`）。全部読めたなら空。検査の結果の診断にも足される。
    pub fn library_warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }

    /// ライブラリのうち、読めずに読み飛ばしたファイル（構文の誤り。S066）。検査の結果にも警告
    /// （`GM-W1001`、S1）として出る。そのファイルのクラスを使うモデルは、名前が解決できず失敗する。
    pub fn skipped_library_files(&self) -> &[SkippedFile] {
        &self.skipped
    }

    /// ライブラリの文書のアウトライン（S079。connect グラフの索引に足す）と、その世代（分割読み込みで読んだ
    /// ファイルの数。全部読みなら 0）。分割読み込みなら、先に `model` と `sources` が使うファイルを Session に読む
    /// （検査と同じ閉包。S081）。世代が `cached` と同じなら None（呼び手が前の結果を使う）。
    /// 作業中の文書（検査で渡したもの）は含めない。
    pub fn library_outlines(
        &self,
        sources: &[Source<'_>],
        model: &str,
        cached: Option<usize>,
    ) -> Option<(usize, Vec<Outline>)> {
        let mut state = self.lock();
        ensure_library(&mut state, sources, model);
        let generation = state.split.as_ref().map_or(0, |s| s.loaded.len());
        if cached == Some(generation) {
            return None;
        }
        let session = &state.session;
        let outlines = session
            .document_uris()
            .into_iter()
            .filter(|uri| !state.documents.contains_key(*uri))
            .filter_map(|uri| session.get_document(uri).and_then(|d| d.parsed()))
            .map(|def| Outline {
                within: def.within.as_ref().map(ToString::to_string),
                classes: def.classes.values().map(class_outline).collect(),
            })
            .collect();
        Some((generation, outlines))
    }

    /// `sources` を文書として渡し、`model` を DAE まで変換して検査する（S0〜S5 と、S6 の入力）。
    ///
    /// 前の呼び出しで渡して今回渡さなかった文書は、Session から取り除く。
    pub fn check(&self, sources: &[Source<'_>], model: &str) -> CheckReport {
        // S0: 先にファイルごとに構文を見る。誤りがあればそこで止める（段階ごとに止める約束）。
        let syntax = syntax_diagnostics(sources);
        if !syntax.is_empty() {
            let mut report = CheckReport::new(model);
            report.diagnostics = syntax;
            return report;
        }
        self.check_parsed(sources, model)
    }

    /// [`Checker::check`] と同じ検査。ただし、前の呼び出しで渡して今回渡さなかった文書を残す（和集合）。
    ///
    /// 閉包の違うモデルへ切り替えても文書の組が変わらないので、Rumoca が解決し直さない。
    /// 結果は「`sources` だけを渡した `check`」と同じになるように、次のものは残さない:
    /// - ほかの取っ手（[`Checker::new_handle`]）か `check` が足した文書
    /// - 本文が変わったか消えたと [`Checker::document_changed`] で知らされた文書（知らされた時に除く）
    /// - トップレベルのクラスの完全修飾名が、ほかの文書かライブラリのクラスとぶつかる文書
    ///   （同じクラスを別のファイルへ移したときに、古い定義が残らないように）
    ///
    /// 前提: `sources` は、モデルが使うファイルをすべて含む（globe-mode-db の `deps_closure`）。
    /// 残した文書は、モデルから参照されない名前しか定義しないので、結果を変えない。
    pub fn check_retaining(&self, sources: &[Source<'_>], model: &str) -> CheckReport {
        let syntax = syntax_diagnostics(sources);
        if !syntax.is_empty() {
            let mut report = CheckReport::new(model);
            report.diagnostics = syntax;
            return report;
        }
        self.check_synced(sources, model, Some(self.owner))
    }

    /// `sources` を文書として渡し、`model` を DAE まで変換して返す（S011。実行系に渡す）。
    ///
    /// 文書の扱いは [`Checker::check_retaining`] と同じ（和集合を持つ）。同じ文書の組で検査した直後なら、
    /// Rumoca はモデルごとのキャッシュから返す。失敗したら [`Checker::check`] と同じ診断（S0〜S5）を返す。
    pub fn compile_retaining(
        &self,
        sources: &[Source<'_>],
        model: &str,
    ) -> Result<CompiledModel, Vec<Diagnostic>> {
        let syntax = syntax_diagnostics(sources);
        if !syntax.is_empty() {
            return Err(syntax);
        }
        let mut state = self.lock();
        sync_documents(&mut state, sources, model, Some(self.owner)).map_err(|d| vec![d])?;
        compile_strict(&mut state.session, model)
    }

    /// [`Checker::compile_retaining`] と同じ。ただし `overrides`（パラメータ名 → 値）を、ソースの修飾を直したのと同じに
    /// 構造へ反映してから変換する（Rumoca の構造的な上書き）。空なら `compile_retaining` そのもの。
    ///
    /// 実行時の上書き（`SimOptions::param_overrides`）は、インスタンス化で同名の修飾が展開済みの束縛
    /// （`SineVoltage V(f = 1)` の中の `signalSource(final f = f)`）や、静的に畳んだ時間イベントに届かない。
    /// こちらは束縛そのものを書き換える。ライブラリだけを読んだ写し（`pristine`）に `sources` を足して変換するので、
    /// 既定のモデルを変換済みの Session には触れない（変換済みの Session に上書きを足すと ED020）。
    ///
    /// 型は既定のモデル（`compile_retaining`、検査の直後ならキャッシュから返る）の DAE から読む。見つからない名前
    /// と数値でない型は渡さない（名前の誤りは実行時の上書きが GM-E10006 で断る）。`final` などで失敗したら、
    /// その診断（`compile_retaining` と同じ形）を返す。
    pub fn compile_retaining_with_overrides(
        &self,
        sources: &[Source<'_>],
        model: &str,
        overrides: &BTreeMap<String, f64>,
    ) -> Result<CompiledModel, Vec<Diagnostic>> {
        let default = self.compile_retaining(sources, model)?;
        if overrides.is_empty() {
            return Ok(default);
        }
        let (types, names): (HashMap<String, ScalarType>, HashSet<String>) =
            default.dae.inspect(|view| {
                let names = view
                    .variables()
                    .map(|(_, v)| v.name().to_string())
                    .collect();
                let types = view
                    .variables()
                    // 配列の名前（`a`）は渡さない。Rumoca は配列の束縛をスカラのリテラルで置き換えて ED020 になる。
                    // 実行時の上書きが GM-E10006 で断る（要素 `a[2]` は実行時の上書きで届く）
                    .filter(|(_, v)| v.scalar_name(0).is_some_and(|n| n == v.name().as_str()))
                    .map(|(_, v)| (v.name().to_string(), v.value_type().scalar_type()))
                    .collect();
                (types, names)
            });
        // 配列の要素は構造的な上書きに渡せない（Rumoca の上書きはスカラだけ）ので、実行時の上書きは同じ名前の修飾
        // （`Inner i(final k = k)`）で写された内側の配列に届かず、黙って誤る。その形のものは断る。
        // shortcut: 名前で見分けるだけで、違う名前の修飾（`final kk = k`）は見逃す。Rumoca が配列の構造的な上書きを持ったら外す
        let mut rejected: Vec<Diagnostic> = overrides
            .keys()
            .filter_map(|name| {
                let array = name.split_once('[')?.0;
                names.contains(array).then_some(())?;
                let (prefix, last) = array.rsplit_once('.').unwrap_or(("", array));
                // 一つ内側の部品の同じ名前（`src.k` なら `src.<部品>.k`）
                let inner = names.iter().find(|n| {
                    let rest = match prefix {
                        "" => Some(n.as_str()),
                        _ => n.strip_prefix(prefix).and_then(|r| r.strip_prefix('.')),
                    };
                    rest.and_then(|r| r.strip_suffix(last)?.strip_suffix('.'))
                        .is_some_and(|seg| !seg.is_empty() && !seg.contains('.'))
                })?;
                Some(Diagnostic::error(
                    codes::PARAMETER_OVERRIDE_INVALID,
                    Stage::S10,
                    format!(
                        "配列の要素 {name} は、同じ名前の修飾で写された {inner} に届かないので、実行の前に変えられない。\
                         値を変えるには、モデルを書き換えて再コンパイルする"
                    ),
                ))
            })
            .collect();
        // #38: 丸めて黙って別の値にしない（実行時の上書きには素の値が渡るので、埋め込みと食い違う）
        rejected.extend(overrides.iter().filter_map(|(name, &value)| {
            let what = match types.get(name)? {
                ScalarType::Integer if value.is_finite() && value.fract() != 0.0 => "Integer",
                ScalarType::Boolean if value.is_finite() && value != 0.0 && value != 1.0 => {
                    "Boolean"
                }
                _ => return None,
            };
            Some(Diagnostic::error(
                codes::PARAMETER_OVERRIDE_INVALID,
                Stage::S10,
                format!("{what} の {name} に {value} は使えない（{what} は整数 / 0 か 1 だけ）"),
            ))
        }));
        if !rejected.is_empty() {
            return Err(rejected);
        }
        let typed: Vec<(String, StructuralOverride)> = overrides
            .iter()
            .filter_map(|(name, &value)| {
                // 有限でない値は実行時の上書きが断る（GM-E10006）
                let typed = match types.get(name).filter(|_| value.is_finite())? {
                    ScalarType::Real => StructuralOverride::Real(value),
                    ScalarType::Integer => StructuralOverride::Int(value.round() as i64),
                    ScalarType::Boolean => StructuralOverride::Bool(value != 0.0),
                    _ => return None,
                };
                Some((name.clone(), typed))
            })
            .collect();
        if typed.is_empty() {
            return Ok(default);
        }
        let mut session = self.lock().pristine.clone();
        for s in sources {
            session.add_document(s.name, s.text).map_err(|e| {
                vec![Diagnostic::error(codes::RESOLVE, Stage::S1, e.to_string()).at(s.name, None)]
            })?;
        }
        session.set_structural_overrides(&typed);
        compile_strict(&mut session, model)
    }

    /// この取っ手が [`Checker::check_retaining`] で足し、いま Session に残してある文書なら true。
    pub fn retains(&self, name: &str) -> bool {
        self.lock()
            .documents
            .get(name)
            .is_some_and(|d| d.owner == Some(self.owner))
    }

    /// 残してある文書の本文が変わった（`Some`、渡すのと同じ形の本文）か、消えた（`None`）ことを知らせる。
    ///
    /// この取っ手の文書で本文が違えば、すぐに Session から取り除く（次に渡されたときに足し直す）。
    /// 取り除いても、解決し直すのは次のコンパイルのとき（Rumoca の解決は遅延）。
    pub fn document_changed(&self, name: &str, text: Option<&str>) {
        let mut state = self.lock();
        let stale = state
            .documents
            .get(name)
            .is_some_and(|d| d.owner == Some(self.owner) && text != Some(d.text.as_str()));
        if stale {
            state.session.remove_document(name);
            state.documents.remove(name);
        }
    }

    /// Session に足してある文書の名前（昇順。ライブラリの文書は含まない）。
    pub fn document_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.lock().documents.keys().cloned().collect();
        names.sort();
        names
    }

    /// Rumoca 自身の構造解析の数（照合用）。DAE まで変換できなければ None。
    pub fn reference_structure(
        &self,
        sources: &[Source<'_>],
        model: &str,
    ) -> Option<ReferenceStructure> {
        let mut state = self.lock();
        sync_documents(&mut state, sources, model, None).ok()?;
        let compilation = state.session.compile_model_strict(model).ok()?;
        let r = compilation
            .result()
            .dae
            .inspect(rumoca_compile::phase_structural::analyze);
        // v0.10.2 の `analyze` は `algebraic_loops` を埋めず、ループを ES002 の警告（"algebraic loop detected:
        // {n} equations must be solved simultaneously"）として diagnostics に積むだけなので、文言から n を読む
        let mut loops: Vec<usize> = r
            .diagnostics
            .iter()
            .filter(|d| d.code.as_deref() == Some("ES002"))
            .filter_map(|d| {
                d.message
                    .strip_prefix("algebraic loop detected: ")?
                    .split(' ')
                    .next()?
                    .parse()
                    .ok()
            })
            .collect();
        loops.sort_unstable();
        Some(ReferenceStructure {
            n_equations: r.n_equations,
            n_unknowns: r.n_unknowns,
            matching: r.matching_size,
            loops,
        })
    }

    /// Session を、ライブラリを読んだ直後の状態に戻す（文書と、モデルごとのキャッシュを捨てる）。
    ///
    /// 同じ Session で多くのモデルを続けて検査すると、Rumoca のキャッシュで大きくなる
    /// （MSL の例題 566 本で 7.8 GB）。ときどき呼んで小さく保つ。ライブラリは読み直さない。
    pub fn reset(&self) {
        let mut state = self.lock();
        state.session = state.pristine.clone();
        state.documents.clear();
    }

    fn lock(&self) -> MutexGuard<'_, CheckerState> {
        match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => {
                // 前の検査が panic した。Session の中身は信用できないので、ライブラリを読んだ直後に戻す
                let mut guard = poisoned.into_inner();
                guard.session = guard.pristine.clone();
                guard.documents.clear();
                self.state.clear_poison();
                guard
            }
        }
    }

    /// S0 を通った後の検査。
    fn check_parsed(&self, sources: &[Source<'_>], model: &str) -> CheckReport {
        self.check_synced(sources, model, None)
    }

    /// 文書をそろえてから検査する。`owner` が Some なら、その持ち主の文書を残す（[`Checker::check_retaining`]）。
    fn check_synced(&self, sources: &[Source<'_>], model: &str, owner: Option<u64>) -> CheckReport {
        let mut report = self.check_synced_inner(sources, model, owner);
        report.diagnostics.extend(self.warnings.iter().cloned());
        if let Some(d) = self.lock().split.as_ref().and_then(|s| s.warning.clone()) {
            report.diagnostics.push(d);
        }
        report
    }

    fn check_synced_inner(
        &self,
        sources: &[Source<'_>],
        model: &str,
        owner: Option<u64>,
    ) -> CheckReport {
        let mut report = CheckReport::new(model);
        let mut state = self.lock();
        if let Err(d) = sync_documents(&mut state, sources, model, owner) {
            report.diagnostics.push(d);
            return report;
        }
        let CheckerState { session, split, .. } = &mut *state;

        // 候補を出すための事前確認。ユーザーのファイルだけのときに限る。
        // 名前は渡した文書の構文木から集める（S010。Session の model_names() は残した文書のモデルも
        // 数え、解決に失敗すると Err を返すので使わない）
        let names = if self.libraries.is_empty() {
            passed_model_names(session, sources)
        } else {
            Vec::new()
        };
        if self.libraries.is_empty() && !names.iter().any(|n| n == model) {
            let mut d = Diagnostic::error(
                codes::MODEL_NOT_FOUND,
                Stage::S1,
                format!("モデル `{model}` が見つからない"),
            );
            if !names.is_empty() {
                d = d.note(format!("候補: {}", names.join(", ")));
            }
            report.diagnostics.push(d);
            return report;
        }

        // Rumoca の CLI と同じ strict-reachable のコンパイル。MSL を解決したときの警告では失敗しない。
        match session.compile_model_strict(model) {
            Ok(compilation) => {
                let result = compilation.result();
                let b = &result.balance_detail;
                let balance = BalanceCount {
                    equations: b.equations(),
                    unknowns: b.unknowns(),
                    states: b.state_unknowns,
                    algebraics: b.algebraic_unknowns,
                    outputs: b.output_unknowns,
                    discrete: b.discrete_real_unknowns + b.discrete_value_unknowns,
                };
                let flat = flat_summary(&result.flat);
                if !balance.is_balanced() {
                    let d = Diagnostic::error(
                        codes::UNBALANCED,
                        Stage::S5,
                        format!(
                            "方程式が {} 個、変数が {} 個で、数が合わない",
                            balance.equations, balance.unknowns
                        ),
                    );
                    report.diagnostics.push(with_component_notes(d, &flat));
                }
                report.balance = Some(balance);
                report.dae = Some(dae_counts(&result.dae));
                report.flat = Some(flat);
                match crate::structure::extract(&result.dae) {
                    Ok(structure) => report.structure = Some(structure),
                    Err(reason) => report.notes.push(format!(
                        "S6 の入力（方程式 × 未知数）を作れなかった: {reason}"
                    )),
                }
                match crate::init::extract(&result.dae) {
                    Ok(init) => report.init = Some(init),
                    Err(reason) => report
                        .notes
                        .push(format!("S8 の入力（初期化系）を作れなかった: {reason}")),
                }
                match crate::preflight::extract_for_model(result, model) {
                    Ok(preflight) => report.preflight = Some(preflight),
                    Err(reason) => report.notes.push(format!(
                        "S10 の入力（プリフライト）を作れなかった: {reason}"
                    )),
                }
            }
            Err(strict) => {
                // ライブラリを使うとき、モデルの名前の誤りは Rumoca が名前を出さずに失敗する（英語の原文だけ）。
                // クラスの索引にも無いときだけ「見つからない」と言い、候補を出す（S180）
                if strict.requested_result.is_none()
                    && strict.failures.is_empty()
                    && let Some(d) =
                        library_model_not_found(session, split.as_ref(), &self.libraries, model)
                {
                    report.diagnostics.push(d);
                    return report;
                }
                let (d, rumoca_code) = strict_failure_diagnostic(&strict);
                let mut d = match rumoca_code
                    .as_deref()
                    .and_then(|c| crate::unsupported::classify(model, c))
                {
                    // コンパイラが未対応（GM-U）。重さと段階はそのまま（実行は Error と同じく拒む）
                    Some(u) => {
                        let mut d = d.note(u.reason);
                        d.code = u.code;
                        d
                    }
                    None => d,
                };
                // DAE への変換（S5）で止まったときも、flat モデルだけは取っておく。
                // 数が合わない（ED001）ときは、部品ごとの方程式数を補足に出す
                if d.stage == Stage::S5
                    && let Ok(flat) =
                        session.compile_model_flat_strict_reachable_uncached_with_recovery(model)
                {
                    let flat = flat_summary(&flat);
                    if rumoca_code.as_deref() == Some("ED001") {
                        d = with_component_notes(d, &flat);
                    }
                    report.flat = Some(flat);
                }
                if d.code == codes::RESOLVE
                    && let Some(hint) = library_root_hint(&self.libraries)
                {
                    d = d.note(hint);
                }
                report.diagnostics.push(d);
            }
        }
        report
    }
}

/// ライブラリを使うときに、モデル `model` が Session のどのクラスとも違えば「見つからない」の診断（`GM-E1002`）。
/// 完全修飾名の末尾が一致するもの、綴りの近いものを上位 5 件、候補にする。索引にあれば None（別の理由の失敗）。
///
/// 名前は、ライブラリのファイルの字句の索引（[`LibraryTree`]。入れ子のクラスも持つ。MSL で約 0.1 s）と Session の文書から集める。
/// Rumoca の文書は入れ子のクラスを読み込みの途中までしか持たない（MSL の `PID_Controller` は 1 つ目の検査では無い）ため、
/// Session の文書だけでは足りない。失敗のときだけ呼ぶので、ライブラリのファイルをここで読み直す。
/// shortcut: 索引を作れない（ファイルを持たない組のライブラリ）ときは Session の文書だけで判定する。
fn library_model_not_found(
    session: &Session,
    split: Option<&SplitState>,
    libraries: &[PathBuf],
    model: &str,
) -> Option<Diagnostic> {
    let mut owned: Vec<(String, String)> = Vec::new();
    if split.is_none() {
        for lib in libraries {
            let mut files = Vec::new();
            if collect_mo_files(lib, &mut files).is_ok() {
                owned.extend(files.into_iter().filter_map(|f| {
                    Some((f.display().to_string(), std::fs::read_to_string(&f).ok()?))
                }));
            }
        }
    }
    let mut pairs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    if let Some(s) = split {
        pairs.extend((0..s.library.len()).map(|n| s.library.file(n)));
    }
    let tree = LibraryTree::new(pairs);
    let mut all: HashSet<String> = HashSet::new();
    let mut models: Vec<String> = Vec::new();
    let mut packages: HashSet<String> = HashSet::new();
    // ライブラリの索引に無い、開いている文書（ワークスペース）のモデル。候補で先に出す
    let mut local: HashSet<String> = HashSet::new();
    for (path, kind) in tree.classes() {
        all.insert(path.to_string());
        if matches!(kind, "model" | "block" | "class") {
            models.push(path.to_string());
        } else if kind == "package" {
            packages.insert(path.to_string());
        }
    }
    for uri in session.document_uris() {
        let Some(def) = session.get_document(uri).and_then(|d| d.parsed()) else {
            continue;
        };
        let prefix = def
            .within
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default();
        let outline = Outline {
            within: None,
            classes: def.classes.values().map(class_outline).collect(),
        };
        for (name, c) in outline.qualified_classes() {
            let name = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}.{name}")
            };
            let is_model = matches!(
                c.kind,
                ClassKind::Model | ClassKind::Block | ClassKind::Class
            );
            if all.insert(name.clone()) {
                if is_model {
                    local.insert(name.clone());
                    models.push(name);
                } else if c.kind == ClassKind::Package {
                    packages.insert(name);
                }
            }
        }
    }
    // パッケージ名は検査も実行もできない。Rumoca は理由を言わず失敗するので、直下のモデルを案内する（S187）
    if packages.contains(model) {
        let prefix = format!("{model}.");
        let direct = |names: &mut dyn Iterator<Item = &String>| -> Vec<String> {
            let mut v: Vec<String> = names
                .filter(|n| n.strip_prefix(&prefix).is_some_and(|r| !r.contains('.')))
                .cloned()
                .collect();
            v.sort_unstable();
            v
        };
        let mut inside = direct(&mut models.iter());
        let what = if inside.is_empty() {
            // モデルが無ければ、直下のパッケージを案内する
            inside = direct(&mut packages.iter());
            "パッケージ"
        } else {
            "モデル"
        };
        let mut d = Diagnostic::error(
            codes::MODEL_NOT_FOUND,
            Stage::S1,
            format!("`{model}` はパッケージで、モデルではないので検査も実行もできない"),
        );
        if inside.is_empty() {
            d = d.note("パッケージの中のモデルを、完全修飾名で渡す");
        } else {
            let more = match inside.len().saturating_sub(3) {
                0 => String::new(),
                n => format!("（ほか {n} 件）"),
            };
            let shown = inside
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            d = d.note(format!(
                "直下の{what}: {shown}{more}。中のモデルを完全修飾名で渡す"
            ));
        }
        return Some(d);
    }
    // 名前を 1 つも集められなかったときは、見つからないとは言えない
    if all.is_empty() || all.contains(model) {
        return None;
    }
    // `-m Foo.mo` のようにファイル名を渡したときも、`Foo` の候補を出す
    let query = model.strip_suffix(".mo").unwrap_or(model);
    let last = query.rsplit('.').next().unwrap_or(query).to_lowercase();
    let len = last.chars().count();
    let limit = (len / 4).max(2);
    let dotted = format!(".{query}");
    // 編集距離は長さの積の時間がかかる。これを超える名前は綴りの誤りではない（100 KB の `-m` で数十秒かかりうる。S199）
    let spell_check = len <= 64;
    // 開いている文書のモデルが少ないとき（3 つ以下）は、名前が遠くても候補にする（リネームの直後など）
    let few_local = local.len() <= 3;
    let mut scored: Vec<(usize, bool, usize, usize, &String)> = models
        .iter()
        .filter_map(|n| {
            let nl = n.rsplit('.').next().unwrap_or(n).to_lowercase();
            // 0: 完全修飾名の末尾が一致（`Examples.PID_Controller`）、1: 末尾の名前が（大文字小文字を除いて）同じ、
            // 2: 綴りが近い（編集距離が長さの 1/4 まで・最低 2、かつ半分より少ない。4 文字以上）か、前方一致（3 文字以上）、
            // 3: 開いている文書のモデル（遠くても）
            let (tier, dist) = if n.ends_with(&dotted) {
                (0, 0)
            } else if nl == last {
                (1, 0)
            } else {
                let d = if spell_check {
                    edit_distance(&nl, &last)
                } else {
                    usize::MAX
                };
                if (len >= 4 && d <= limit && d * 2 < len) || (len >= 3 && nl.starts_with(&last)) {
                    (2, d)
                } else if few_local && local.contains(n) {
                    (3, d)
                } else {
                    return None;
                }
            };
            // 前からの名前の一致が長いものを先に（`Modelica.Blocks.…` を `Modelica.Electrical.…` より）
            let shared = n
                .split('.')
                .zip(query.split('.'))
                .take_while(|(a, b)| a == b)
                .count();
            // 段が先（遠い開いている文書のモデルを、ライブラリの近い一致より先に出さない。S199）、同じ段では開いている文書が先
            Some((tier, !local.contains(n), dist, usize::MAX - shared, n))
        })
        .collect();
    scored.sort();
    let mut d = Diagnostic::error(
        codes::MODEL_NOT_FOUND,
        Stage::S1,
        format!("モデル `{model}` が見つからない"),
    );
    if scored.is_empty() {
        d = d.note("ライブラリのモデルは、パッケージ名から始まる完全修飾名で渡す（例: Modelica.Blocks.Examples.PID_Controller）");
    } else {
        let names: Vec<&str> = scored.iter().take(5).map(|s| s.4.as_str()).collect();
        d = d.note(format!("候補: {}", names.join(", ")));
    }
    Some(d)
}

/// 文字単位の編集距離（挿入・削除・置換）。クラス名のような短い文字列用。
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (diag + usize::from(ca != *cb)).min(up + 1).min(row[j] + 1);
            diag = up;
        }
    }
    row[b.len()]
}

/// `-L` に渡したフォルダが、MSL のルートの中の 1 つのパッケージ（`package.mo` があり、同じ親に
/// `ModelicaServices` か `Complex` が並ぶ）なら、親を渡すよう案内する文（S180）。親を黙って足すことはしない。
fn library_root_hint(libraries: &[PathBuf]) -> Option<String> {
    // 組で読んだライブラリ（CLI の既定の道）は `library:<パス>[,<パス>…]` という名前で持つ。パスに戻す
    // shortcut: パスに `,` を含むと戻せず、案内が出ない
    let paths: Vec<PathBuf> = libraries
        .iter()
        .flat_map(
            |lib| match lib.to_str().and_then(|s| s.strip_prefix("library:")) {
                Some(names) => names.split(',').map(PathBuf::from).collect(),
                None => vec![lib.clone()],
            },
        )
        .collect();
    paths.iter().find_map(|lib| {
        if !lib.join("package.mo").is_file() {
            return None;
        }
        let abs = std::path::absolute(lib).ok()?;
        let parent = abs.parent()?;
        let siblings = std::fs::read_dir(parent).ok()?;
        let has_services = siblings.flatten().any(|e| {
            let n = e.file_name();
            let n = n.to_string_lossy();
            n.starts_with("ModelicaServices") || n.starts_with("Complex")
        });
        has_services.then(|| {
            format!(
                "ライブラリ {} は 1 つのパッケージで、同じ親のフォルダに ModelicaServices などが並んでいる。\
                 親のフォルダ（{}）を -L に渡す（自動では足さない）",
                lib.display(),
                // 相対パスで渡されたなら相対のまま案内する
                lib.parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(parent)
                    .display()
            )
        })
    })
}

/// S0: ファイルごとの構文の誤り。
fn syntax_diagnostics(sources: &[Source<'_>]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for s in sources {
        if let Err(errors) =
            rumoca_compile::parsing::parse_source_to_ast_with_errors(s.text, s.name)
        {
            out.extend(errors.iter().map(|e| parse_diagnostic(s.name, e)));
        }
    }
    out
}

/// `model` を DAE まで変換する。失敗は [`Checker::check`] と同じ診断（S0〜S5、GM-U）にする。
fn compile_strict(session: &mut Session, model: &str) -> Result<CompiledModel, Vec<Diagnostic>> {
    match session.compile_model_strict(model) {
        Ok(compilation) => {
            let result = compilation.result();
            Ok(CompiledModel {
                model: model.to_string(),
                experiment: crate::preflight::experiment_for_model(result, model),
                // MSL 4.0.0 の `external "builtin"`（Modelica.Math.sin など）を組み込み演算にする（S068）
                dae: crate::external_builtin::lower_builtin_externals(&result.dae),
                enums: Arc::new(enum_types(&result.flat)),
                params: Arc::new(model_parameters(&result.flat)),
            })
        }
        Err(strict) => {
            let (d, rumoca_code) = strict_failure_diagnostic(&strict);
            let d = match rumoca_code
                .as_deref()
                .and_then(|c| crate::unsupported::classify(model, c))
            {
                Some(u) => {
                    let mut d = d.note(u.reason);
                    d.code = u.code;
                    d
                }
                None => d,
            };
            Err(vec![d])
        }
    }
}

/// flat モデルの変数のうち Enumeration 型のもの（変数の名前 → 型）。リテラルは `enum_literal_ordinals`
/// （`型.リテラル` → ordinal。引用符つきの別名も入るので、ordinal ごとに最初の 1 つを引用符を外して取る）から集める。
fn enum_types(flat: &FlatModel) -> BTreeMap<String, EnumType> {
    let mut by_type: HashMap<&str, Option<EnumType>> = HashMap::new();
    let mut out = BTreeMap::new();
    for (var, ty) in &flat.variable_type_names {
        let found = by_type.entry(ty.as_str()).or_insert_with(|| {
            let prefix = format!("{ty}.");
            let mut lits = BTreeMap::new();
            for (k, &o) in &flat.enum_literal_ordinals {
                if let Some(l) = k.strip_prefix(&prefix).filter(|l| !l.contains('.')) {
                    lits.entry(o)
                        .or_insert_with(|| l.trim_matches('\'').to_string());
                }
            }
            let lits: Vec<String> = lits.into_values().collect();
            // ordinal 1 のリテラルの別名のうち、`…<型>.<リテラル>` の形でいちばん長い（修飾の深い）もの
            let qualified = flat
                .enum_literal_ordinals
                .iter()
                .filter(|&(_, &o)| o == 1)
                .filter_map(|(k, _)| k.rsplit_once('.'))
                .filter(|(q, l)| {
                    l.trim_matches('\'') == lits.first().map_or("", String::as_str)
                        && (q == ty || q.ends_with(&format!(".{ty}")))
                })
                .map(|(q, _)| q)
                .max_by_key(|q| q.len())
                .unwrap_or(ty);
            (!lits.is_empty()).then(|| EnumType {
                name: ty.clone(),
                qualified: qualified.to_string(),
                literals: lits,
            })
        });
        if let Some(t) = found {
            out.insert(var.to_string(), t.clone());
        }
    }
    out
}

/// flat モデルのパラメータ宣言（S248）。既定値は束縛、無ければ start。リテラルは値にし、それ以外は式の字面にする
/// （評価はしない。`globe-mode-exec` の tunable な値があれば、呼び出し側が `value` を補う）。
fn model_parameters(flat: &FlatModel) -> Vec<ModelParameter> {
    let enums = enum_types(flat);
    let mut out = Vec::new();
    for (vn, v) in &flat.variables {
        if !matches!(v.variability, rumoca_core::Variability::Parameter(_)) || !v.is_primitive {
            continue;
        }
        let name = vn.to_string();
        let ty = flat
            .variable_type_names
            .get(vn)
            .map_or("Real", String::as_str);
        let en = enums.get(&name);
        let ty = match ty {
            _ if en.is_some() => "Enumeration",
            "Integer" | "Boolean" | "String" => ty,
            _ => "Real",
        };
        let e = v.binding.as_ref().or(v.start.as_ref());
        let lits = en.map(|t| t.literals.clone()).unwrap_or_default();
        let enum_type = en.map(|t| t.qualified.clone());
        let (default, value) = match e {
            None => (None, None),
            Some(e) => {
                let text = render(e);
                let value = number(e).or_else(|| {
                    // Enumeration は参照の最後の部分がリテラル名
                    let last = text.rsplit('.').next()?.trim_matches('\'');
                    lits.iter().position(|l| l == last).map(|i| (i + 1) as f64)
                });
                (Some(text), value)
            }
        };
        out.push(ModelParameter {
            name,
            ty: ty.to_string(),
            dims: v.dims.clone(),
            default,
            value,
            literals: lits,
            enum_type,
            unit: v.unit.clone().filter(|u| !u.is_empty()),
            description: v.description.clone().filter(|d| !d.is_empty()),
            min: v.min.as_ref().and_then(number),
            max: v.max.as_ref().and_then(number),
            fixed: v.fixed_uniform(),
        });
    }
    out
}

/// 数のリテラル（符号つきを含む）の値。Boolean は 0/1。
fn number(e: &rumoca_core::Expression) -> Option<f64> {
    use rumoca_core::{Expression as E, Literal, OpUnary};
    match e {
        E::Literal {
            value: Literal::Real(x),
            ..
        } => Some(*x),
        E::Literal {
            value: Literal::Integer(n),
            ..
        } => Some(*n as f64),
        E::Literal {
            value: Literal::Boolean(b),
            ..
        } => Some(f64::from(u8::from(*b))),
        E::Unary {
            op: OpUnary::Minus,
            rhs,
            ..
        } => number(rhs).map(|x| -x),
        E::Unary {
            op: OpUnary::Plus,
            rhs,
            ..
        } => number(rhs),
        _ => None,
    }
}

/// 式の字面（簡易。評価器ではない）。-5 は `Unary(Minus, 5)` なのでリテラルに畳む。
fn render(e: &rumoca_core::Expression) -> String {
    use rumoca_core::Expression as E;
    match e {
        E::Literal { value, .. } => value.to_string(),
        E::VarRef { name, .. } => name.to_string(),
        E::Unary { op, rhs, .. } => format!("{op}{}", render(rhs)),
        E::Binary { op, lhs, rhs, .. } => format!("{} {op} {}", render(lhs), render(rhs)),
        E::FunctionCall { name, args, .. } => {
            let a: Vec<String> = args.iter().map(render).collect();
            format!("{name}({})", a.join(", "))
        }
        _ => "…".to_string(),
    }
}

/// ライブラリを読めない診断（`GM-E1003`）。
fn library_error(name: &str, errors: &[String]) -> Diagnostic {
    let mut d = Diagnostic::error(
        codes::LIBRARY,
        Stage::S1,
        format!("ライブラリ {name} を読み込めない"),
    );
    for msg in errors.iter().take(5) {
        d = d.note(msg.clone());
    }
    d
}

/// 分割したライブラリの `loaded` のファイルだけを in-memory の組として読んだ Session と、構文の誤りで
/// 読み飛ばしたファイル（名前, 理由）。
fn library_session(
    set_id: &str,
    library: &SplitLibrary,
    loaded: &BTreeSet<usize>,
) -> (Session, Vec<(String, String)>) {
    let (documents, failures) = parse_sources_lenient(loaded.iter().map(|&n| library.file(n)));
    let mut session = Session::new(SessionConfig::default());
    if !documents.is_empty() {
        session.replace_in_memory_source_set(
            set_id,
            SourceRootKind::DurableExternal,
            documents,
            None,
        );
    }
    (session, failures)
}

/// 分割したライブラリで、`model` と `sources` が使うファイルが Session に無ければ読み直す（Session を作り直す）。
///
/// 作り直すと文書は Session から消えるので、記録してある文書を足し直す（Rumoca は解決し直す）。
/// 全部を読んである（`split` が None）か、足りているときは何もしない。
fn ensure_library(state: &mut CheckerState, sources: &[Source<'_>], model: &str) {
    let Some(split) = state.split.as_mut() else {
        return;
    };
    let need = split.library.closure(model, sources.iter().map(|s| s.text));
    if need.is_subset(&split.loaded) {
        return;
    }
    let mut loaded = split.loaded.clone();
    loaded.extend(need);
    let (session, failures) = library_session(&split.set_id, &split.library, &loaded);
    let name = split
        .set_id
        .strip_prefix("library:")
        .unwrap_or(&split.set_id);
    split.warning = (!failures.is_empty()).then(|| skipped_warning(name, &failures));
    split.loaded = loaded;
    state.pristine = session.clone();
    state.session = session;
    let records: Vec<(String, String)> = state
        .documents
        .iter()
        .map(|(name, d)| (name.clone(), d.text.clone()))
        .collect();
    for (name, text) in records {
        if state.session.add_document(&name, &text).is_err() {
            state.session.remove_document(&name);
            state.documents.remove(&name);
        }
    }
}

/// Session の文書を `sources` にそろえる（分割したライブラリなら、`model` と `sources` が使うファイルも読む）。
/// 本文が変わっていない文書は触らない
/// （差し替えると Rumoca が解決済みの状態を捨てるため）。
///
/// `owner` が None なら、渡されなかった文書をすべて取り除く（組を `sources` にそろえる）。
/// Some なら、その持ち主が足した文書は残す。ただし、トップレベルのクラスの完全修飾名がほかの文書か
/// ライブラリとぶつかるものは取り除く（[`Checker::check_retaining`]）。
fn sync_documents(
    state: &mut CheckerState,
    sources: &[Source<'_>],
    model: &str,
    owner: Option<u64>,
) -> Result<(), Diagnostic> {
    ensure_library(state, sources, model);
    let wanted: HashSet<&str> = sources.iter().map(|s| s.name).collect();
    let stale: Vec<String> = state
        .documents
        .iter()
        .filter(|(name, d)| {
            !wanted.contains(name.as_str()) && (owner.is_none() || d.owner != owner)
        })
        .map(|(name, _)| name.clone())
        .collect();
    for name in stale {
        state.session.remove_document(&name);
        state.documents.remove(&name);
    }
    for s in sources {
        if let Some(d) = state.documents.get_mut(s.name)
            && d.text == s.text
        {
            d.owner = owner;
            continue;
        }
        if let Err(e) = state.session.add_document(s.name, s.text) {
            // 古い本文を残さない（Session と記録を一致させる）
            state.session.remove_document(s.name);
            state.documents.remove(s.name);
            return Err(
                Diagnostic::error(codes::RESOLVE, Stage::S1, e.to_string()).at(s.name, None)
            );
        }
        let classes = state
            .session
            .get_document(s.name)
            .and_then(|d| d.parsed())
            .map(top_level_classes)
            .unwrap_or_default();
        state.documents.insert(
            s.name.to_string(),
            DocumentRecord {
                text: s.text.to_string(),
                owner,
                classes,
            },
        );
    }
    if owner.is_some() {
        remove_colliding_documents(state, &wanted);
    }
    Ok(())
}

/// 残した文書（渡されなかったもの）のうち、トップレベルのクラスの完全修飾名がほかの文書か
/// ライブラリのクラスとぶつかるものを取り除く。
///
/// 同じクラスを別のファイルへ移した（改名した）ときに古い定義が残ると、渡した文書だけのときと
/// 違う結果になる（Rumoca が 2 つの定義をまとめるか、まとめられずに解決が止まる）ため。
fn remove_colliding_documents(state: &mut CheckerState, wanted: &HashSet<&str>) {
    let mut defined: HashMap<&str, usize> = HashMap::new();
    for d in state.documents.values() {
        for c in &d.classes {
            *defined.entry(c.as_str()).or_default() += 1;
        }
    }
    let colliding: Vec<String> = state
        .documents
        .iter()
        .filter(|(name, d)| {
            !wanted.contains(name.as_str())
                && d.classes.iter().any(|c| {
                    defined.get(c.as_str()).is_some_and(|&n| n > 1)
                        || state.library_classes.contains(c)
                })
        })
        .map(|(name, _)| name.clone())
        .collect();
    for name in colliding {
        state.session.remove_document(&name);
        state.documents.remove(&name);
    }
}

/// 文書のトップレベルのクラスの完全修飾名（`within A.B; model C` なら `A.B.C`）。
fn top_level_classes(def: &ast::StoredDefinition) -> Vec<String> {
    def.classes
        .keys()
        .map(|c| rumoca_compile::parsing::qualify_stored_definition_class_name(def, c))
        .collect()
}

/// 渡した文書のモデル・ブロック・クラスの完全修飾名（渡した順、文書の中では宣言の順）。
///
/// Rumoca の `collect_model_names`（`Session::model_names` が解決した木から集めるのと同じ規則）を、
/// Session の文書ごとの構文木に使う。解決しないので、ほかの文書の名前の誤りに左右されず、
/// [`Checker::check_retaining`] で残した文書のモデルも入らない。
fn passed_model_names(session: &Session, sources: &[Source<'_>]) -> Vec<String> {
    sources
        .iter()
        .filter_map(|s| session.get_document(s.name).and_then(|d| d.parsed()))
        .flat_map(rumoca_compile::parsing::collect_model_names)
        .collect()
}

/// strict のコンパイルの失敗を診断にする。2 つ目は Rumoca のエラーコード（GM-U の振り分けに使う）。
fn strict_failure_diagnostic(strict: &StrictCompileReport) -> (Diagnostic, Option<String>) {
    let (d, code) = match &strict.requested_result {
        Some(PhaseResult::NeedsInner { missing_inners, .. }) => (
            Diagnostic::error(
                codes::MISSING_INNER,
                Stage::S3,
                format!(
                    "outer に対応する inner が無い: {}",
                    missing_inners.join(", ")
                ),
            ),
            None,
        ),
        Some(PhaseResult::Failed {
            phase,
            error,
            error_code,
            ..
        }) => (
            phase_diagnostic(Some(*phase), error_code.as_deref(), error.clone()),
            error_code.clone(),
        ),
        // 要求したモデル自体ではなく、依存先のクラスで失敗したとき
        _ => match strict.failures.first() {
            Some(f) => (
                phase_diagnostic(f.phase, f.error_code.as_deref(), f.error.clone())
                    .note(format!("失敗したクラス: {}", f.model_name)),
                f.error_code.clone(),
            ),
            None => (
                Diagnostic::error(codes::RESOLVE, Stage::S1, strict.failure_summary(5)),
                None,
            ),
        },
    };
    let more = strict.failures.len().saturating_sub(1);
    let mut d = if more > 0 {
        d.note(format!("ほかに {more} 件の失敗がある"))
    } else {
        d
    };
    // 位置: 要求したモデルの失敗の記録（無ければ最初の記録）の主なラベル
    if d.file.is_none()
        && let Some(map) = &strict.source_map
        && let Some(f) = strict
            .failures
            .iter()
            .find(|f| f.model_name == strict.requested_model)
            .or_else(|| strict.failures.first())
        && let Some(label) = &f.primary_label
        && let (Some(file), range) = crate::structure::span_location(map, label.span)
    {
        d = d.at(file, range);
    }
    (d, code)
}

/// flat モデルの要約。部品ごとの方程式数は、Rumoca が方程式の持ち主を決める規則
/// （`rumoca-phase-flatten` の `equation_origin_scope`）に合わせる。
fn flat_summary(flat: &FlatModel) -> FlatSummary {
    let mut by_component: BTreeMap<String, usize> = BTreeMap::new();
    for eq in &flat.equations {
        let scope = origin_scope(
            eq.origin.component_name(),
            eq.origin.binding_variable(),
            &eq.origin.to_string(),
        );
        *by_component.entry(scope).or_default() += eq.scalar_count;
    }
    FlatSummary {
        variables: flat.variables.len(),
        variable_names: flat.variables.keys().map(ToString::to_string).collect(),
        equations: flat.equations.iter().map(|e| e.scalar_count).sum(),
        initial_equations: flat.initial_equations.iter().map(|e| e.scalar_count).sum(),
        partial: flat.is_partial,
        top_level_connectors: flat.top_level_connectors.iter().cloned().collect(),
        equations_by_component: by_component.into_iter().collect(),
        equation_origins: flat
            .equations
            .iter()
            .map(|e| (e.origin.to_string(), e.scalar_count))
            .collect(),
    }
}

/// 方程式の持ち主の部品（トップレベルは空文字列）。
///
/// rumoca の `EquationOrigin` の型は公開されていないので（型の名前を書けない）、
/// アクセサ（`component_name` / `binding_variable`）と `Display` の表記で見分ける。
fn origin_scope(component: Option<&str>, binding: Option<&str>, shown: &str) -> String {
    if let Some(component) = component {
        return component.to_string();
    }
    if let Some(variable) = binding {
        return parent_scope(variable);
    }
    if let Some(component) = shown.strip_prefix("algorithm from ") {
        return component.to_string();
    }
    for prefix in ["reinit equation for ", "when assignment for "] {
        if let Some(variable) = shown.strip_prefix(prefix) {
            return parent_scope(variable);
        }
    }
    if let Some(rest) = shown.strip_prefix("unconnected flow: ") {
        return parent_scope(rest.trim_end_matches(" = 0"));
    }
    // 接続の等式と flow の総和は、トップレベルに数える（Rumoca と同じ）
    String::new()
}

fn parent_scope(name: &str) -> String {
    rumoca_core::ComponentPath::from_flat_path(name)
        .parent()
        .unwrap_or_else(rumoca_core::ComponentPath::root)
        .to_flat_string()
}

/// S5 の診断に、方程式の多い部品を上から 5 つ補足として付ける。
fn with_component_notes(mut d: Diagnostic, flat: &FlatSummary) -> Diagnostic {
    let mut ranked: Vec<&(String, usize)> = flat.equations_by_component.iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if ranked.is_empty() {
        return d;
    }
    let shown: Vec<String> = ranked
        .iter()
        .take(5)
        .map(|(c, n)| {
            let c = if c.is_empty() {
                "（トップレベル）"
            } else {
                c
            };
            format!("{c} {n}")
        })
        .collect();
    d = d.note(format!(
        "flat の方程式 {} 個（部品ごと、多い順）: {}",
        flat.equations,
        shown.join("、")
    ));
    d
}

/// DAE の変数を役割ごとに数える（Rumoca の CLI の `dae_counts` と同じ数え方）。
fn dae_counts(dae: &Dae) -> DaeCounts {
    dae.inspect(|view| {
        let mut c = DaeCounts {
            continuous_equations: view.continuous_equation_count(),
            ..DaeCounts::default()
        };
        for (_, v) in view.variables() {
            match v.role() {
                VariableRole::State => c.states += 1,
                VariableRole::Algebraic => c.algebraics += 1,
                VariableRole::Output => c.outputs += 1,
                VariableRole::Input => c.inputs += 1,
                VariableRole::Parameter => c.parameters += 1,
                VariableRole::Constant
                | VariableRole::DiscreteReal
                | VariableRole::DiscreteValue => {}
            }
        }
        c
    })
}

/// Rumoca の失敗段階とエラーコードを、GlobeMode の検査段階と GM コードに対応づける（ADR-0002）。
fn phase_diagnostic(
    phase: Option<FailedPhase>,
    error_code: Option<&str>,
    error: String,
) -> Diagnostic {
    let (code, stage) = match (phase, error_code) {
        // rumoca の ED001 は「方程式数と変数数が合わない」
        (Some(FailedPhase::ToDae), Some("ED001")) => (codes::UNBALANCED, Stage::S5),
        (Some(FailedPhase::Instantiate), _) => (codes::INSTANTIATE, Stage::S3),
        (Some(FailedPhase::Typecheck), _) => (codes::TYPECHECK, Stage::S2),
        (Some(FailedPhase::Flatten), _) => (codes::FLATTEN, Stage::S4),
        (Some(FailedPhase::ToDae), _) => (codes::TO_DAE, Stage::S5),
        (None, _) => (codes::RESOLVE, Stage::S1),
    };
    let d = Diagnostic::error(code, stage, error);
    match error_code {
        Some(c) => d.note(format!("rumoca: {c}")),
        None => d,
    }
}

fn parse_diagnostic(file: &str, e: &ParseError) -> Diagnostic {
    let span = e.span();
    let range = (!span.is_dummy()).then(|| TextRange::new(span.start.0 as u32, span.end.0 as u32));
    let message = match e {
        ParseError::SyntaxError { message, .. } => message.clone(),
        ParseError::NoAstProduced { .. } => "構文木を作れなかった".to_string(),
        ParseError::IoError { path, message, .. } => format!("{path}: {message}"),
    };
    Diagnostic::error(codes::SYNTAX, Stage::S0, message).at(file, range)
}

fn class_outline(c: &ast::ClassDef) -> ClassOutline {
    /// `import` 文 1 つを、IR の書式（[`ClassOutline::imports`]）の名前に直す。
    /// 先頭の `.`（`import .A.B;` のグローバルスコープ）は落とす（どちらも完全修飾名なので）。
    fn import_paths(i: &ast::Import) -> Vec<String> {
        match i {
            ast::Import::Qualified { path, .. } => vec![path.to_string()],
            ast::Import::Renamed { alias, path, .. } => vec![format!("{}={path}", alias.text)],
            ast::Import::Unqualified { path, .. } => vec![format!("{path}.*")],
            ast::Import::Selective { path, names, .. } => {
                names.iter().map(|n| format!("{path}.{}", n.text)).collect()
            }
        }
    }

    let connects = c
        .equations
        .iter()
        .filter_map(|eq| match eq {
            ast::Equation::Connect { lhs, rhs } => Some(Connect {
                lhs: lhs.to_string(),
                rhs: rhs.to_string(),
                range: TextRange::new(lhs.span.start.0 as u32, rhs.span.end.0 as u32),
            }),
            _ => None,
        })
        .collect();

    ClassOutline {
        name: c.name.text.to_string(),
        kind: class_kind(c.class_type.as_str()),
        partial: c.partial,
        causality: causality(&c.causality),
        range: TextRange::new(c.location.start, c.location.end),
        extends: c.extends.iter().map(|e| e.base_name.to_string()).collect(),
        imports: c.imports.iter().flat_map(import_paths).collect(),
        components: c
            .components
            .values()
            .map(|comp| ComponentOutline {
                name: comp.name.clone(),
                type_name: comp.type_name.to_string(),
                prefix: match comp.connection {
                    ast::Connection::Flow(_) => ConnectPrefix::Flow,
                    ast::Connection::Stream(_) => ConnectPrefix::Stream,
                    ast::Connection::Empty => ConnectPrefix::Potential,
                },
                causality: causality(&comp.causality),
                range: TextRange::new(comp.name_token.location.start, comp.name_token.location.end),
            })
            .collect(),
        connects,
        classes: c.classes.values().map(class_outline).collect(),
    }
}

/// rumoca の Causality は公開されていないので、Debug の表記で見分ける（`Input(..)` / `Output(..)` / `Empty`）。
fn causality(c: &impl std::fmt::Debug) -> Causality {
    let s = format!("{c:?}");
    if s.starts_with("Input") {
        Causality::Input
    } else if s.starts_with("Output") {
        Causality::Output
    } else {
        Causality::None
    }
}

fn class_kind(keyword: &str) -> ClassKind {
    // rumoca の ClassType は公開されていないので、`as_str()` のキーワードで対応づける。
    match keyword {
        "class" => ClassKind::Class,
        "block" => ClassKind::Block,
        "connector" => ClassKind::Connector,
        "record" => ClassKind::Record,
        "type" => ClassKind::Type,
        "package" => ClassKind::Package,
        "function" => ClassKind::Function,
        "operator" => ClassKind::Operator,
        _ => ClassKind::Model,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poisoned_checker_recovers_the_pristine_session() {
        let checker = Checker::new(&[]).unwrap();
        let model = "model A\n  Real x;\nequation\n  x = 1;\nend A;\n";
        let sources = [Source {
            name: "A.mo",
            text: model,
        }];
        assert!(checker.check(&sources, "A").passed());
        // 検査の途中（Mutex を持ったまま）で panic したことにする
        let c = checker.clone();
        let caught = std::panic::catch_unwind(move || {
            let _guard = c.state.lock().unwrap();
            panic!("Rumoca の panic の代わり");
        });
        assert!(caught.is_err());
        assert!(checker.state.is_poisoned());
        // 次の検査で、ライブラリを読んだ直後の Session に戻してから続ける
        let r = checker.check(&sources, "A");
        assert!(r.passed(), "{:?}", r.diagnostics);
        assert!(!checker.state.is_poisoned());
        assert_eq!(checker.lock().documents.len(), 1);
    }

    #[test]
    fn checks_still_work_after_reset() {
        let checker = Checker::new(&[]).unwrap();
        let sources = [Source {
            name: "A.mo",
            text: "model A\n  Real x(start = 1);\nequation\n  der(x) = -x;\nend A;\n",
        }];
        let before = checker.check(&sources, "A");
        assert!(before.passed(), "{:?}", before.diagnostics);
        checker.reset();
        assert!(checker.lock().documents.is_empty());
        // 文書は次の検査で足し直す。結果は前と同じ
        let after = checker.check(&sources, "A");
        assert_eq!(after, before);
        assert_eq!(checker.lock().documents.len(), 1);
        // 足していない文書のモデルは、reset の後には見つからない
        checker.reset();
        let r = checker.check(&[], "A");
        assert_eq!(r.diagnostics[0].code, codes::MODEL_NOT_FOUND);
    }

    #[test]
    fn check_retaining_keeps_documents_until_check_or_a_change() {
        let checker = Checker::new(&[]).unwrap();
        let a = Source {
            name: "A.mo",
            text: "model A\n  Real x;\nequation\n  x = 1;\nend A;\n",
        };
        let b = Source {
            name: "B.mo",
            text: "model B\n  Real y;\nequation\n  y = 2;\nend B;\n",
        };
        assert!(checker.check_retaining(&[a], "A").passed());
        assert!(checker.check_retaining(&[b], "B").passed());
        // A.mo は渡していないが残る。候補には渡した文書のモデルだけを出す
        assert_eq!(checker.document_names(), ["A.mo", "B.mo"]);
        let r = checker.check_retaining(&[b], "A");
        assert_eq!(r.diagnostics[0].code, codes::MODEL_NOT_FOUND);
        assert_eq!(r.diagnostics[0].notes, ["候補: B"]);
        // 別の取っ手は、この取っ手の文書を残さない
        let other = checker.new_handle();
        assert!(!other.retains("B.mo"));
        assert!(other.check_retaining(&[a], "A").passed());
        assert_eq!(checker.document_names(), ["A.mo"]);
        // 本文が同じなら残し、違えば（消えれば）すぐに取り除く
        other.document_changed("A.mo", Some(a.text));
        assert!(other.retains("A.mo"));
        other.document_changed("A.mo", Some("model A\nend A;\n"));
        assert!(checker.document_names().is_empty());
        // check は組を渡した文書にそろえる（残さない）
        assert!(other.check_retaining(&[a], "A").passed());
        assert!(checker.check(&[b], "B").passed());
        assert_eq!(checker.document_names(), ["B.mo"]);
        assert!(!checker.retains("B.mo"));
    }

    #[test]
    fn origin_scope_follows_rumoca_rules() {
        assert_eq!(origin_scope(Some("r"), None, ""), "r");
        assert_eq!(origin_scope(None, Some("r.p.v"), ""), "r.p");
        assert_eq!(origin_scope(None, None, "algorithm from a.b"), "a.b");
        assert_eq!(
            origin_scope(None, None, "unconnected flow: c.n.i = 0"),
            "c.n"
        );
        assert_eq!(
            origin_scope(None, None, "connection equation: a.v = b.v"),
            ""
        );
        assert_eq!(
            origin_scope(None, None, "flow sum equation: a.i + b.i = 0"),
            ""
        );
    }
}

#[cfg(test)]
mod collect_tests {
    use super::collect_mo_files;

    /// `X.mo` と `package.mo` の無い `X/` が並ぶとき `X/` は読まない。`package.mo` のある `Y/` は読む
    #[test]
    fn sibling_file_wins_over_packageless_directory() {
        let root = std::env::temp_dir().join(format!("gm-collect-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in [
            ("X.mo", "within ; package X end X;"),
            ("X/A.mo", "within X; model A end A;"),
            ("Y/package.mo", "within ; package Y end Y;"),
            ("Y/B.mo", "within Y; model B end B;"),
        ] {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let mut files = Vec::new();
        collect_mo_files(&root, &mut files).unwrap();
        let mut names: Vec<_> = files
            .iter()
            .map(|f| {
                f.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        names.sort();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(names, ["X.mo", "Y/B.mo", "Y/package.mo"]);
    }
}
