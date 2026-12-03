//! GlobeMode の Modelica 整形と lint を HTTP で使えるようにした loco のアプリ（S053）。
//! 計算は crate `globe-mode-fmt` にあり、ここは契約（doc/web-apps.md）どおりに JSON を組むだけ。

use async_trait::async_trait;
use axum::{
    Json,
    extract::DefaultBodyLimit,
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use globe_mode_fmt::{LintOptions, Options};
use loco_rs::{
    Result,
    app::{AppContext, Hooks},
    bgworker::Queue,
    boot::{BootResult, StartMode},
    config::Config,
    controller::{AppRoutes, Routes},
    environment::Environment,
    task::Tasks,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const INDEX_HTML: &str = include_str!("index.html");

/// インデントの上限。大きすぎる値で長い空白を作らせない（入力の信頼境界）。
const MAX_INDENT: usize = 16;
/// 幅の範囲。0 や巨大な値は整形器の計算を壊す（Phoenix・Gleam 版と同じ 1〜1000）
const WIDTH_RANGE: std::ops::RangeInclusive<usize> = 1..=1000;
/// 本文の上限（doc/web-apps.md §3.1。超えたら 413）。loco の `limit_payload` の既定は 2 MB
const MAX_BODY: usize = 1 << 20;

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        loco_rs::boot::create_app::<Self>(mode, environment, config).await
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::empty().add_route(
            Routes::new()
                .add("/", get(index))
                .add("/gm-logo.svg", get(logo))
                .add("/healthz", get(healthz))
                .add("/api/format", post(format))
                .add("/api/lint", post(lint))
                .layer(DefaultBodyLimit::max(MAX_BODY)),
        )
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(_tasks: &mut Tasks) {}
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

/// S400: 利用条件を確かめていない公式ロゴ（`mise run logos:fetch` が data/logos/ に置く。コミットも配布もしない）。
/// 無ければ 404 で、画面は自作のアイコンのまま。場所は `GLOBE_LOGOS_DIR`（既定はリポジトリの data/logos）
fn logo_in(dir: &std::path::Path) -> Response {
    match std::fs::read(dir.join("loco.svg")) {
        Ok(svg) => (
            [
                (header::CONTENT_TYPE, "image/svg+xml"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (
                    header::CONTENT_SECURITY_POLICY,
                    "default-src 'none'; sandbox",
                ),
            ],
            svg,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn logo() -> Response {
    let dir = std::env::var_os("GLOBE_LOGOS_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../data/logos")
        });
    logo_in(&dir)
}

async fn healthz() -> Json<Value> {
    Json(json!({"ok": true}))
}

#[derive(Deserialize)]
pub struct FormatRequest {
    text: String,
    indent: Option<usize>,
    width: Option<usize>,
    insert_origin: Option<bool>,
}

#[derive(Serialize)]
pub struct FormatReply {
    ok: bool,
    text: Option<String>,
    error: Option<String>,
}

/// 整形の失敗（文法が壊れている等）は HTTP 200 で `ok: false` を返す。
async fn format(Json(req): Json<FormatRequest>) -> Json<FormatReply> {
    let defaults = Options::default();
    let indent = req.indent.unwrap_or(defaults.indent);
    let width = req.width.unwrap_or(defaults.width);
    if indent > MAX_INDENT || !WIDTH_RANGE.contains(&width) {
        return Json(FormatReply {
            ok: false,
            text: None,
            error: Some(format!(
                "indent は 0〜{MAX_INDENT}、width は 1〜1000 の整数にする"
            )),
        });
    }
    let options = Options {
        indent,
        width,
        insert_origin: req.insert_origin.unwrap_or(defaults.insert_origin),
        ..defaults
    };
    Json(match globe_mode_fmt::format(&req.text, &options) {
        Ok(text) => FormatReply {
            ok: true,
            text: Some(text),
            error: None,
        },
        Err(e) => FormatReply {
            ok: false,
            text: None,
            error: Some(e.to_string()),
        },
    })
}

#[derive(Deserialize)]
pub struct LintRequest {
    text: String,
    #[serde(default)]
    disable: Vec<String>,
}

#[derive(Serialize)]
pub struct LintItem {
    rule: &'static str,
    line: usize,
    column: usize,
    message: String,
}

#[derive(Serialize)]
pub struct LintReply {
    messages: Vec<LintItem>,
}

async fn lint(Json(req): Json<LintRequest>) -> Result<Json<LintReply>, (StatusCode, Json<Value>)> {
    // 知らない規則名は 400（CLI の終了コード 2 と同じ。doc/web-apps.md §3.1）
    if let Some(r) = req
        .disable
        .iter()
        .find(|r| globe_mode_fmt::rule_name(r) != Some(r))
    {
        let error = format!("disable の {r} は知らない規則");
        return Err((StatusCode::BAD_REQUEST, Json(json!({ "error": error }))));
    }
    let options = LintOptions {
        disabled: req.disable,
        ..LintOptions::default()
    };
    let messages = globe_mode_fmt::lint(&req.text, &options)
        .into_iter()
        .map(|m| LintItem {
            rule: m.rule,
            line: m.line,
            column: m.column,
            message: m.message,
        })
        .collect();
    Ok(Json(LintReply { messages }))
}

#[cfg(test)]
mod tests {
    // S400: ロゴは data/logos にあるときだけ返る（無ければ 404。CI と同じ）
    #[test]
    fn logo_only_when_present() {
        let dir = std::env::temp_dir().join(format!("web_loco_logos_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(super::logo_in(&dir).status(), 404);
        std::fs::write(
            dir.join("loco.svg"),
            "<svg xmlns='http://www.w3.org/2000/svg'/>",
        )
        .unwrap();
        let res = super::logo_in(&dir);
        assert_eq!(res.status(), 200);
        assert!(
            res.headers()[axum::http::header::CONTENT_SECURITY_POLICY]
                .to_str()
                .unwrap()
                .contains("sandbox")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // S388: 画面にテーマの切り替え（明・暗・OS）とフレームワークの表示がある
    #[test]
    fn page_has_theme_switch_and_framework_badge() {
        assert!(
            super::INDEX_HTML.contains("id='gm-theme'")
                && super::INDEX_HTML.contains("class='gm-fw'")
        );
    }
}
