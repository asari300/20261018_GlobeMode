//! UI 向けのアイコン（S244。wasm の `icon` と `globe/icon` が使う）。クラスの `annotation(Icon(…))` を形のデータ（JSON）で返す。
//! 描く（SVG の要素にする）のは UI。`documentation` と同じ探し方（文書のクラスを先に、無ければライブラリのクラス）。

use serde_json::{Value, json};

/// `class` のアイコンを `{class, extent, shapes}` で返す（`class` が空なら `at` のカーソルのクラス）。引けなければ null。
/// `library(名前)` はそのクラスを定義するライブラリのファイルの本文（`extends` 先も引く）。
pub fn icon(
    class: &str,
    at: Option<(&str, u32, u32)>,
    library: &dyn Fn(&str) -> Option<String>,
) -> Value {
    let Some(class) = crate::documentation::target(class, at) else {
        return Value::Null;
    };
    let found = at
        .and_then(|(text, ..)| globe_mode_fmt::icon(text, &class, library))
        .or_else(|| library(&class).and_then(|s| globe_mode_fmt::icon(&s, &class, library)));
    match found {
        Some(i) => json!({
            "class": i.class,
            "extent": i.extent,
            "shapes": i.shapes.iter().map(shape).collect::<Vec<_>>(),
        }),
        None => Value::Null,
    }
}

pub(crate) fn shape(s: &globe_mode_fmt::Shape) -> Value {
    json!({
        "kind": s.kind, "origin": s.origin, "rotation": s.rotation, "extent": s.extent, "points": s.points,
        "line": s.line, "fill": s.fill, "thickness": s.thickness, "dash": s.dash, "radius": s.radius,
        "text": s.text, "fontSize": s.font_size, "align": s.align, "arrows": s.arrows, "arrowSize": s.arrow_size,
        "hidden": s.hidden, "dynamicDropped": s.dynamic_dropped,
        "dynamic": s.dynamic.iter().map(|(k, e)| (k.to_string(), expr(e))).collect::<serde_json::Map<_, _>>(),
    })
}

/// S386: `DynamicSelect` の式の木を JSON に。数・真偽はそのまま、ほかは先頭が種類の配列
/// （`["var", 名前]`・`["str", 文字]`・`["array", …]`・`[演算子, …]`・`["if", 条件, 値, …, else]`・`["call", 名前, [引数], {名前つき}]`）。
/// 評価は UI（`src/Svelte/src/lib/dynamic.ts`）
pub(crate) fn expr(e: &globe_mode_fmt::Expr) -> Value {
    use globe_mode_fmt::Expr as E;
    let list = |head: &str, v: &[E]| {
        let mut a = vec![json!(head)];
        a.extend(v.iter().map(expr));
        Value::Array(a)
    };
    match e {
        E::Num(n) => json!(n),
        E::Bool(b) => json!(b),
        E::Str(s) => json!(["str", s]),
        E::Var(n) => json!(["var", n]),
        E::Array(v) => list("array", v),
        E::Op(op, v) => list(op, v),
        E::If(v) => list("if", v),
        E::Call(f, pos, named) => json!([
            "call",
            f,
            pos.iter().map(expr).collect::<Vec<_>>(),
            named
                .iter()
                .map(|(k, v)| (k.clone(), expr(v)))
                .collect::<serde_json::Map<_, _>>()
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_select_is_sent_as_a_tree() {
        let src = "model T\n Real level;\n annotation(Icon(graphics = {Rectangle(extent = {{0, 0}, {1, 1}}, fillColor = DynamicSelect({0, 0, 0}, if level > 1 then {1, 2, 3} else {0, 0, 0}), fillPattern = FillPattern.Solid), Text(extent = {{0, 0}, {1, 1}}, textString = DynamicSelect(\"0\", String(level, significantDigits = 2)))}));\nend T;\n";
        let v = icon("", Some((src, 2, 1)), &|_| None);
        assert_eq!(
            v["shapes"][0]["dynamic"]["fill"],
            json!([
                "if",
                [">", ["var", "level"], 1.0],
                ["array", 1.0, 2.0, 3.0],
                ["array", 0.0, 0.0, 0.0]
            ])
        );
        assert_eq!(
            v["shapes"][1]["dynamic"]["text"],
            json!(["call", "String", [["var", "level"]], {"significantDigits": 2.0}])
        );
        assert_eq!(
            (
                v["shapes"][0]["hidden"].clone(),
                v["shapes"][0]["dynamicDropped"].clone()
            ),
            (json!(false), json!(0))
        );
    }

    /// S392: `1+1+…+1` の長い鎖は静的な値に落とす（木の JSON 化でスタックを溢れさせない）。
    #[test]
    fn a_very_long_sum_is_dropped_to_the_static_value() {
        let dynamic = |n: usize| {
            let sum = vec!["1"; n].join("+");
            let src = format!(
                "model T\n annotation(Icon(graphics = {{Rectangle(extent = {{{{0, 0}}, {{1, 1}}}}, fillColor = DynamicSelect({{1, 2, 3}}, {{{sum}, 2, 3}}))}}));\nend T;\n"
            );
            let v = icon("", Some((&src, 2, 1)), &|_| None);
            (
                v["shapes"][0]["dynamic"].clone(),
                v["shapes"][0]["dynamicDropped"].clone(),
            )
        };
        assert_eq!(dynamic(200_000), (json!({}), json!(1)));
        let (d, dropped) = dynamic(200);
        assert_eq!((d["fill"].is_array(), dropped), (true, json!(0)));
    }
}
