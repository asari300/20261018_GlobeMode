//! GlobeMode の Modelica の整形と lint の Web アプリ（Rocket）。画面と API の形は `doc/web-apps.md` の契約に従う。
//! 計算はすべて `globe-mode-fmt` にある。ここは JSON と HTML を運ぶだけ。

use globe_mode_fmt::{LintOptions, Options};
use rocket::config::Config;
use rocket::http::{ContentType, Header};
use rocket::request::Request;
use rocket::response::content::RawHtml;
use rocket::response::status::BadRequest;
use rocket::response::{self, Responder, Response};
use rocket::serde::json::{Json, Value, json};
use rocket::{Build, Rocket, get, post, routes};
use serde::{Deserialize, Serialize};

const PAGE: &str = include_str!("index.html");
/// インデントの上限。大きな値は出力を膨らませるだけなので、外からの入力は 16 までにする
const MAX_INDENT: usize = 16;
/// 幅の範囲。0 や巨大な値は整形器の計算を壊す（Phoenix・Gleam 版と同じ 1〜1000）
const WIDTH_RANGE: std::ops::RangeInclusive<usize> = 1..=1000;

/// `POST /api/format` の要求。`text` 以外は省略できる（省略時は `Options::default()`）
#[derive(Deserialize)]
pub struct FormatRequest {
    text: String,
    indent: Option<usize>,
    width: Option<usize>,
    insert_origin: Option<bool>,
}

/// `POST /api/lint` の要求。`disable` は省略できる
#[derive(Deserialize)]
pub struct LintRequest {
    text: String,
    #[serde(default)]
    disable: Vec<String>,
}

#[derive(Serialize)]
pub struct FormatResponse {
    ok: bool,
    text: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
pub struct LintMessage {
    rule: String,
    line: usize,
    column: usize,
    message: String,
}

#[derive(Serialize)]
pub struct LintResponse {
    messages: Vec<LintMessage>,
}

#[derive(Serialize)]
pub struct Health {
    ok: bool,
}

/// アプリ本体。テストからもこれを呼ぶ。
/// `address` は既定で 127.0.0.1（外から見えないように）。`ROCKET_ADDRESS` で上書きできる。
/// 待ち受けの port は Rocket の `ROCKET_PORT`（既定 8000）。
pub fn app() -> Rocket<Build> {
    rocket::custom(Config::figment().join(("address", "127.0.0.1")))
        .mount("/", routes![index, logo, healthz, api_format, api_lint])
}

#[get("/")]
fn index() -> RawHtml<&'static str> {
    RawHtml(PAGE)
}

/// S400: 利用条件を確かめていない公式ロゴ（`mise run logos:fetch` が data/logos/ に置く。コミットも配布もしない）。
/// 無ければ 404 で、画面は自作のアイコンのまま。場所は `GLOBE_LOGOS_DIR`（既定はリポジトリの data/logos）
struct Logo(Vec<u8>);

impl<'r> Responder<'r, 'static> for Logo {
    fn respond_to(self, _: &'r Request<'_>) -> response::Result<'static> {
        Response::build()
            .header(ContentType::SVG)
            .header(Header::new("X-Content-Type-Options", "nosniff"))
            .header(Header::new(
                "Content-Security-Policy",
                "default-src 'none'; sandbox",
            ))
            .sized_body(self.0.len(), std::io::Cursor::new(self.0))
            .ok()
    }
}

fn logo_in(dir: &std::path::Path) -> Option<Logo> {
    std::fs::read(dir.join("rocket.svg")).ok().map(Logo)
}

#[get("/gm-logo.svg")]
fn logo() -> Option<Logo> {
    let dir = std::env::var_os("GLOBE_LOGOS_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../data/logos")
        });
    logo_in(&dir)
}

#[get("/healthz")]
fn healthz() -> Json<Health> {
    Json(Health { ok: true })
}

#[post("/api/format", data = "<req>")]
fn api_format(req: Json<FormatRequest>) -> Json<FormatResponse> {
    let req = req.into_inner();
    let defaults = Options::default();
    let indent = req.indent.unwrap_or(defaults.indent);
    let width = req.width.unwrap_or(defaults.width);
    let res = if indent > MAX_INDENT || !WIDTH_RANGE.contains(&width) {
        Err(format!(
            "indent は 0〜{MAX_INDENT}、width は 1〜1000 の整数で指定する"
        ))
    } else {
        let options = Options {
            indent,
            width,
            insert_origin: req.insert_origin.unwrap_or(defaults.insert_origin),
            ..defaults
        };
        globe_mode_fmt::format(&req.text, &options).map_err(|e| e.to_string())
    };
    Json(match res {
        Ok(text) => FormatResponse {
            ok: true,
            text: Some(text),
            error: None,
        },
        Err(error) => FormatResponse {
            ok: false,
            text: None,
            error: Some(error),
        },
    })
}

#[post("/api/lint", data = "<req>")]
fn api_lint(req: Json<LintRequest>) -> Result<Json<LintResponse>, BadRequest<Json<Value>>> {
    let req = req.into_inner();
    // 知らない規則名は 400（CLI の終了コード 2 と同じ。doc/web-apps.md §3.1）
    if let Some(r) = req
        .disable
        .iter()
        .find(|r| globe_mode_fmt::rule_name(r) != Some(r))
    {
        let error = format!("disable の {r} は知らない規則");
        return Err(BadRequest(Json(json!({ "error": error }))));
    }
    let options = LintOptions {
        disabled: req.disable,
        ..LintOptions::default()
    };
    let messages = globe_mode_fmt::lint(&req.text, &options)
        .into_iter()
        .map(|m| LintMessage {
            rule: m.rule.to_string(),
            line: m.line,
            column: m.column,
            message: m.message,
        })
        .collect();
    Ok(Json(LintResponse { messages }))
}

#[cfg(test)]
mod tests {
    // S400: ロゴは data/logos にあるときだけ返る（無ければ None で 404。CI と同じ）
    #[test]
    fn logo_only_when_present() {
        let dir = std::env::temp_dir().join(format!("web_rocket_logos_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(super::logo_in(&dir).is_none());
        std::fs::write(
            dir.join("rocket.svg"),
            "<svg xmlns='http://www.w3.org/2000/svg'/>",
        )
        .unwrap();
        assert!(super::logo_in(&dir).is_some());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
