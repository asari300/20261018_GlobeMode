//! `Workspace::anim3d`（S395）。`shapeType`（文字列の parameter）を束縛の参照をたどって引き、列の番号は渡した `names` の位置になる。

use globe_mode::Workspace;

const FIELDS: &[&str] = &[
    "r[1]",
    "r[2]",
    "r[3]",
    "r_shape[1]",
    "r_shape[2]",
    "r_shape[3]",
    "lengthDirection[1]",
    "lengthDirection[2]",
    "lengthDirection[3]",
    "widthDirection[1]",
    "widthDirection[2]",
    "widthDirection[3]",
    "length",
    "width",
    "height",
    "color[1]",
    "color[2]",
    "color[3]",
    "R.T[1,1]",
    "R.T[1,2]",
    "R.T[1,3]",
    "R.T[2,1]",
    "R.T[2,2]",
    "R.T[2,3]",
    "R.T[3,1]",
    "R.T[3,2]",
    "R.T[3,3]",
];

#[test]
fn shape_type_is_resolved_through_the_binding_chain() {
    let mut ws = Workspace::new();
    // MultiBody の Shape と同じく、部品の shapeType が外の parameter への参照で束縛される
    ws.set_file(
        "M.mo",
        "model S\n  parameter String shapeType = \"box\";\n  Real x(start = 0, fixed = true);\nequation\n  der(x) = 1;\nend S;\n\
         model M\n  parameter String kind = \"cylinder\";\n  S a(shapeType = kind);\n  S b;\nend M;\n",
    );
    let mut names = vec!["time".to_string()];
    for p in ["a", "b", "none"] {
        names.extend(FIELDS.iter().map(|f| format!("{p}.{f}")));
    }
    // none には要る列が足りない（r_shape[1] だけ）ものを混ぜる
    names.retain(|n| !n.starts_with("none.") || n == "none.r_shape[1]");
    let r = ws.anim3d("M", &names).unwrap();
    assert_eq!(r.skipped, 0);
    let got: Vec<(&str, &str)> = r
        .bodies
        .iter()
        .map(|b| (b.name.as_str(), b.shape_type.as_str()))
        .collect();
    assert_eq!(got, [("a", "cylinder"), ("b", "box")]);
    // 列の番号は names の位置（time が 0）
    let j = serde_json::to_value(&r.bodies[0]).unwrap();
    assert_eq!(j["r"], serde_json::json!([1, 2, 3]));
    assert_eq!(j["shapeType"], "cylinder");
}

#[test]
fn no_shape_columns_does_not_compile() {
    let mut ws = Workspace::new();
    // モデルが無くても、Shape の列が無ければ空で返す（コンパイルしない）
    let r = ws
        .anim3d("Missing", &["time".to_string(), "x".to_string()])
        .unwrap();
    assert!(r.bodies.is_empty());
}
