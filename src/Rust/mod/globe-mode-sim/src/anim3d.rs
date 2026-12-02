//! S386（試作）・S395（wasm・LSP・UI へ接続）: MultiBody の 3D のアニメーションの口。結果の列の名前から
//! `Modelica.Mechanics.MultiBody.Visualizers.Advanced.Shape` の部品を探し、各時刻の位置・姿勢・大きさ・色を出す。
//! 描くのは UI（ADR-0043。描画の手段はユーザーの判断待ち）。`shapeType` は文字列の parameter で結果の列に無いので、
//! flat の束縛（`binding(名前)`）から引く（[`resolve_string`]）。部品の配列（`cylinders[2]`）は試作では拾わない。

use serde::Serialize;
use std::collections::HashMap;

/// 1 回の応答に載せる Shape の上限（MSL の MultiBody の例題は 12〜数十個。超えた分は数えて捨てる。S395）
pub const MAX_BODIES: usize = 256;

/// 1 つの Shape の、結果の列の番号（`names` の中の位置）。UI へは JSON で渡し、UI が結果の列から値を引く（S395）
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Body {
    /// Shape の部品の名前（`boxBody1.frameTranslation.shape`）
    pub name: String,
    /// `box`・`cylinder`・`cone`・`sphere` など。引けなければ空（UI は箱で描く）
    pub shape_type: String,
    r: [usize; 3],
    r_shape: [usize; 3],
    length_direction: [usize; 3],
    width_direction: [usize; 3],
    size: [usize; 3],
    color: [usize; 3],
    /// `R.T[i,j]`（世界 → 部品の座標の回転）
    t: [[usize; 3]; 3],
}

/// 1 つの時刻の Shape。`axes` は形の長さ・幅・高さの向き（世界の座標の単位ベクトル）、`pos` は形の始点（世界の座標）
#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
    pub pos: [f64; 3],
    pub axes: [[f64; 3]; 3],
    /// 長さ・幅・高さ
    pub size: [f64; 3],
    /// 0〜255
    pub color: [f64; 3],
}

/// 結果の列の名前から Shape を探す。目印は `<名前>.r_shape[1]`、要る列が 1 つでも無ければ飛ばす。
pub fn bodies(names: &[String], binding: &dyn Fn(&str) -> Option<String>) -> (Vec<Body>, usize) {
    let mut all = find(names, binding);
    let skipped = all.len().saturating_sub(MAX_BODIES);
    all.truncate(MAX_BODIES);
    (all, skipped)
}

fn find(names: &[String], binding: &dyn Fn(&str) -> Option<String>) -> Vec<Body> {
    let at: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), i))
        .collect();
    names
        .iter()
        .filter_map(|n| n.strip_suffix(".r_shape[1]"))
        .filter_map(|p| {
            let one = |s: &str| at.get(format!("{p}.{s}").as_str()).copied();
            let three = |s: &str| {
                Some([
                    one(&format!("{s}[1]"))?,
                    one(&format!("{s}[2]"))?,
                    one(&format!("{s}[3]"))?,
                ])
            };
            let row = |i: usize| {
                Some([
                    one(&format!("R.T[{i},1]"))?,
                    one(&format!("R.T[{i},2]"))?,
                    one(&format!("R.T[{i},3]"))?,
                ])
            };
            Some(Body {
                name: p.to_string(),
                shape_type: resolve_string(&format!("{p}.shapeType"), binding).unwrap_or_default(),
                r: three("r")?,
                r_shape: three("r_shape")?,
                length_direction: three("lengthDirection")?,
                width_direction: three("widthDirection")?,
                size: [one("length")?, one("width")?, one("height")?],
                color: three("color")?,
                t: [row(1)?, row(2)?, row(3)?],
            })
        })
        .collect()
}

/// 文字列の parameter の値。束縛が文字列のリテラルならその中身、別の変数の名前ならたどる（8 段まで）
pub fn resolve_string(name: &str, binding: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut n = name.to_string();
    for _ in 0..8 {
        let b = binding(&n)?;
        let b = b.trim();
        if let Some(s) = b.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            return Some(s.to_string());
        }
        n = b.to_string();
    }
    None
}

/// `value(列の番号)` はある時刻の値。MSL の `Shape` と同じく、長さの向きを x、幅の向きを直交化して y、z = x × y。
pub fn pose(b: &Body, value: &dyn Fn(usize) -> f64) -> Pose {
    let v3 = |c: [usize; 3]| c.map(value);
    let t = b.t.map(v3);
    // 部品の座標のベクトルを世界の座標へ（T の転置を掛ける）
    let world = |v: [f64; 3]| [0, 1, 2].map(|j| (0..3).map(|i| t[i][j] * v[i]).sum::<f64>());
    let ex = unit(v3(b.length_direction)).unwrap_or([1.0, 0.0, 0.0]);
    let w = v3(b.width_direction);
    let ez = unit(cross(ex, w))
        .or_else(|| unit(cross(ex, [0.0, 1.0, 0.0])))
        .or_else(|| unit(cross(ex, [0.0, 0.0, 1.0])))
        .unwrap_or([0.0, 0.0, 1.0]);
    let ey = cross(ez, ex);
    let r = v3(b.r);
    let rs = world(v3(b.r_shape));
    Pose {
        pos: [0, 1, 2].map(|k| r[k] + rs[k]),
        axes: [world(ex), world(ey), world(ez)],
        size: b.size.map(value),
        color: v3(b.color),
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (n > 1e-12 && n.is_finite()).then(|| v.map(|x| x / n))
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_box_rotated_about_z_is_posed_in_the_world() {
        // DoublePendulum の箱と同じ形の列（`globe simulate` の CSV の見出し）。部品の列が足りない物は拾わない
        let mut names: Vec<String> = FIELDS.iter().map(|f| format!("b.shape.{f}")).collect();
        names.extend(["time_like".to_string(), "c.r_shape[1]".to_string()]);
        let bind = |n: &str| match n {
            "b.shape.shapeType" => Some("b.shapeType".to_string()),
            "b.shapeType" => Some("\"box\"".to_string()),
            _ => None,
        };
        let (found, skipped) = bodies(&names, &bind);
        assert_eq!(skipped, 0);
        assert_eq!(found.len(), 1, "c は列が足りない");
        assert_eq!(
            (found[0].name.as_str(), found[0].shape_type.as_str()),
            ("b.shape", "box")
        );
        // 90 度（z 回り）。T は世界 → 部品なので、部品の x は世界の y
        let vals: HashMap<&str, f64> = [
            ("r[1]", 1.0),
            ("r_shape[1]", 0.5),
            ("lengthDirection[1]", 2.0),
            ("widthDirection[2]", 1.0),
            ("length", 0.5),
            ("width", 0.1),
            ("height", 0.2),
            ("color[1]", 255.0),
            ("R.T[1,2]", 1.0),
            ("R.T[2,1]", -1.0),
            ("R.T[3,3]", 1.0),
        ]
        .into_iter()
        .collect();
        let p = pose(&found[0], &|i| {
            *vals.get(&names[i]["b.shape.".len()..]).unwrap_or(&0.0)
        });
        let close = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12);
        assert!(close(p.pos, [1.0, 0.5, 0.0]), "{:?}", p.pos);
        assert!(close(p.axes[0], [0.0, 1.0, 0.0]), "{:?}", p.axes);
        assert!(close(p.axes[1], [-1.0, 0.0, 0.0]));
        assert!(close(p.axes[2], [0.0, 0.0, 1.0]));
        assert_eq!((p.size, p.color), ([0.5, 0.1, 0.2], [255.0, 0.0, 0.0]));
    }

    #[test]
    fn strings_that_never_reach_a_literal_are_none() {
        let loop_ = |n: &str| Some(if n == "a" { "b".into() } else { "a".into() });
        assert_eq!(resolve_string("a", &loop_), None);
        assert_eq!(resolve_string("a", &|_| None), None);
    }
}
