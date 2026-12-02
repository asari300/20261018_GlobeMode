//! `DynamicSelect(静的な値, 動的な式)` の動的な式を、UI が実行の結果で評価できる小さな式の木にする（S386、ADR-0043）。
//! 解析は Rust、評価（結果の値を入れて四則・比較・if・min/max・String(…)）は UI（`src/Svelte/src/lib/dynamic.ts`）。
//! 読めない式（配列の添字に変数・知らない関数・`for` など）は None を返し、呼び出し側は静的な値に落として数える。

use crate::documentation::unescape;
use crate::lexer::{Kind, Token};

/// 式の木。変数は結果の列の名前（`a.b[1].c`）。部品の中の式は、UI が部品の名前を前置して引く。
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Bool(bool),
    Str(String),
    Var(String),
    Array(Vec<Expr>),
    /// 単項は `neg`・`not`、二項は `+ - * / ^ < <= > >= == <> and or`
    Op(&'static str, Vec<Expr>),
    /// `[条件, 値, 条件, 値, …, else の値]`
    If(Vec<Expr>),
    /// 関数の呼び出し（[`FUNCTIONS`] だけ）。名前つきの引数は `String(x, significantDigits = 3)` のため
    Call(&'static str, Vec<Expr>, Vec<(String, Expr)>),
}

/// UI が評価できる関数。これ以外の呼び出しは読めない式
pub const FUNCTIONS: &[&str] = &[
    "min", "max", "abs", "sign", "sqrt", "floor", "ceil", "integer", "noEvent", "smooth", "sin",
    "cos", "tan", "exp", "log", "String",
];

const MAX_DEPTH: usize = 64;
/// 式のトークンの上限。`1+1+…` の左に深い鎖は `MAX_DEPTH` に数えられず、木の clone・drop・JSON 化・UI の評価で
/// スタックが溢れるので、鎖の段数をここで抑える（鎖の 1 段は 2 トークン以上なので深さは 250 以下。
/// 監査の案は 2000 だったが、debug の 2 MB のスレッドと wasm の 1 MB のスタックで JSON 化が 900 段で溢れた。MSL の 106 個は 200 でも全部読める）
const MAX_TOKENS: usize = 500;

/// 動的な式のトークン（`DynamicSelect` の 2 番目の引数の全部）。全部を読み切れなければ None。
pub(crate) fn parse(tokens: &[Token<'_>]) -> Option<Expr> {
    let t: Vec<&Token<'_>> = tokens.iter().filter(|t| !t.is_comment()).collect();
    if t.len() > MAX_TOKENS {
        return None;
    }
    let mut p = P {
        t: &t,
        i: 0,
        depth: 0,
    };
    let e = p.expr()?;
    (p.i == t.len()).then_some(e)
}

struct P<'s, 't, 'a> {
    t: &'s [&'t Token<'a>],
    i: usize,
    depth: usize,
}

impl P<'_, '_, '_> {
    fn peek(&self, s: &str) -> bool {
        self.t.get(self.i).is_some_and(|t| t.is(s))
    }
    fn eat(&mut self, s: &str) -> bool {
        let ok = self.peek(s);
        self.i += usize::from(ok);
        ok
    }
    fn expr(&mut self) -> Option<Expr> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let e = if self.eat("if") {
            let mut v = vec![self.expr()?];
            self.eat("then").then_some(())?;
            v.push(self.expr()?);
            loop {
                if self.eat("elseif") {
                    v.push(self.expr()?);
                    self.eat("then").then_some(())?;
                    v.push(self.expr()?);
                } else {
                    self.eat("else").then_some(())?;
                    v.push(self.expr()?);
                    break;
                }
            }
            Some(Expr::If(v))
        } else {
            self.or()
        };
        self.depth -= 1;
        e
    }
    fn binary(
        &mut self,
        ops: &[&'static str],
        next: fn(&mut Self) -> Option<Expr>,
    ) -> Option<Expr> {
        let mut l = next(self)?;
        while let Some(op) = ops.iter().find(|o| self.peek(o)) {
            self.i += 1;
            l = Expr::Op(op, vec![l, next(self)?]);
        }
        Some(l)
    }
    fn or(&mut self) -> Option<Expr> {
        self.binary(&["or"], Self::and)
    }
    fn and(&mut self) -> Option<Expr> {
        self.binary(&["and"], Self::not)
    }
    fn not(&mut self) -> Option<Expr> {
        if self.eat("not") {
            return Some(Expr::Op("not", vec![self.rel()?]));
        }
        self.rel()
    }
    fn rel(&mut self) -> Option<Expr> {
        let l = self.add()?;
        match ["<", "<=", ">", ">=", "==", "<>"]
            .into_iter()
            .find(|o| self.peek(o))
        {
            Some(op) => {
                self.i += 1;
                Some(Expr::Op(op, vec![l, self.add()?]))
            }
            None => Some(l),
        }
    }
    fn add(&mut self) -> Option<Expr> {
        // 先頭の単項の - は項全体にかかる（`-a*b` は `-(a*b)`）
        let neg = self.eat("-");
        if !neg {
            self.eat("+");
        }
        let first = self.mul()?;
        let mut l = match first {
            Expr::Num(n) if neg => Expr::Num(-n),
            e if neg => Expr::Op("neg", vec![e]),
            e => e,
        };
        while let Some(op) = ["+", "-"].into_iter().find(|o| self.peek(o)) {
            self.i += 1;
            l = Expr::Op(op, vec![l, self.mul()?]);
        }
        Some(l)
    }
    fn mul(&mut self) -> Option<Expr> {
        self.binary(&["*", "/"], Self::pow)
    }
    fn pow(&mut self) -> Option<Expr> {
        let b = self.primary()?;
        if self.eat("^") {
            return Some(Expr::Op("^", vec![b, self.primary()?]));
        }
        Some(b)
    }
    fn primary(&mut self) -> Option<Expr> {
        let tok = *self.t.get(self.i)?;
        self.i += 1;
        match tok.kind {
            Kind::Number => tok
                .text
                .parse()
                .ok()
                .filter(|n: &f64| n.is_finite())
                .map(Expr::Num),
            Kind::Str | Kind::Html => Some(Expr::Str(unescape(tok.text))),
            Kind::Punct if tok.text == "(" => {
                let e = self.expr()?;
                self.eat(")").then_some(e)
            }
            Kind::Punct if tok.text == "{" => {
                let mut v = Vec::new();
                if !self.eat("}") {
                    loop {
                        v.push(self.expr()?);
                        if self.eat("}") {
                            break;
                        }
                        self.eat(",").then_some(())?;
                    }
                }
                Some(Expr::Array(v))
            }
            Kind::Ident if tok.text == "true" || tok.text == "false" => {
                Some(Expr::Bool(tok.text == "true"))
            }
            Kind::Ident if KEYWORDS.contains(&tok.text) => None,
            Kind::Ident => {
                if self.peek("(") {
                    self.i += 1;
                    return self.call(tok.text);
                }
                self.name(tok.text).map(Expr::Var)
            }
            _ => None,
        }
    }
    /// `a.b[1].c`。添字は整数のリテラルだけ（`x[i]` は読めない式）
    fn name(&mut self, first: &str) -> Option<String> {
        let mut n = first.to_string();
        loop {
            if self.eat("[") {
                let mut subs = Vec::new();
                loop {
                    let t = self.t.get(self.i)?;
                    (t.kind == Kind::Number && t.text.parse::<u32>().is_ok()).then_some(())?;
                    subs.push(t.text);
                    self.i += 1;
                    if self.eat("]") {
                        break;
                    }
                    self.eat(",").then_some(())?;
                }
                n.push_str(&format!("[{}]", subs.join(",")));
            } else if self.peek(".")
                && self
                    .t
                    .get(self.i + 1)
                    .is_some_and(|t| t.kind == Kind::Ident)
            {
                n.push('.');
                n.push_str(self.t[self.i + 1].text);
                self.i += 2;
            } else {
                return Some(n);
            }
        }
    }
    fn call(&mut self, f: &str) -> Option<Expr> {
        let f = *FUNCTIONS.iter().find(|n| **n == f)?;
        let (mut pos, mut named) = (Vec::new(), Vec::new());
        if !self.eat(")") {
            loop {
                let t = self.t.get(self.i)?;
                if t.kind == Kind::Ident && self.t.get(self.i + 1).is_some_and(|e| e.is("=")) {
                    let k = t.text.to_string();
                    self.i += 2;
                    named.push((k, self.expr()?));
                } else {
                    pos.push(self.expr()?);
                }
                if self.eat(")") {
                    break;
                }
                self.eat(",").then_some(())?;
            }
        }
        Some(Expr::Call(f, pos, named))
    }
}

const KEYWORDS: &[&str] = &[
    "then", "else", "elseif", "for", "in", "end", "and", "or", "not", "if",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    fn p(s: &str) -> Option<Expr> {
        parse(&lex(s).unwrap())
    }
    fn v(n: &str) -> Expr {
        Expr::Var(n.into())
    }

    #[test]
    fn msl_forms_become_trees() {
        use Expr::*;
        let c = |a: f64, b: f64, d: f64| Array(vec![Num(a), Num(b), Num(d)]);
        assert_eq!(
            p("if y then {0,255,0} else {235,235,235}"),
            Some(If(vec![v("y"), c(0., 255., 0.), c(235., 235., 235.)]))
        );
        assert_eq!(
            p("{{-100,-100},{100,(-100 + 200*level/height)}}"),
            Some(Array(vec![
                Array(vec![Num(-100.0), Num(-100.0)]),
                Array(vec![
                    Num(100.0),
                    Op(
                        "+",
                        vec![
                            Num(-100.0),
                            Op(
                                "/",
                                vec![Op("*", vec![Num(200.0), v("level")]), v("height")]
                            )
                        ]
                    )
                ])
            ]))
        );
        assert_eq!(
            p("String( y, minimumLength=1, significantDigits=0)"),
            Some(Call(
                "String",
                vec![v("y")],
                vec![
                    ("minimumLength".into(), Num(1.0)),
                    ("significantDigits".into(), Num(0.0))
                ]
            ))
        );
        assert_eq!(
            p("max(0.1, min(1, a.b[2]/x))"),
            Some(Call(
                "max",
                vec![
                    Num(0.1),
                    Call(
                        "min",
                        vec![Num(1.0), Op("/", vec![v("a.b[2]"), v("x")])],
                        vec![]
                    )
                ],
                vec![]
            ))
        );
        assert_eq!(
            p("not a and b > 1 or c == 2"),
            Some(Op(
                "or",
                vec![
                    Op(
                        "and",
                        vec![Op("not", vec![v("a")]), Op(">", vec![v("b"), Num(1.0)])]
                    ),
                    Op("==", vec![v("c"), Num(2.0)])
                ]
            ))
        );
        assert_eq!(
            p("if a then 1 elseif b then 2 else 3 /* c */"),
            Some(If(vec![v("a"), Num(1.0), v("b"), Num(2.0), Num(3.0)]))
        );
        assert_eq!(
            p("-a*b^2"),
            Some(Op(
                "neg",
                vec![Op("*", vec![v("a"), Op("^", vec![v("b"), Num(2.0)])])]
            ))
        );
    }

    #[test]
    fn unreadable_expressions_are_none() {
        for s in [
            "x[i]",
            "f(x)",
            "Modelica.Math.sin(x)",
            "{i for i in 1:3}",
            "a +",
            "(a",
            "a b",
            "if a then 1",
            "",
            "1:3",
        ] {
            assert_eq!(p(s), None, "{s}");
        }
        let deep = format!("{}1{}", "(".repeat(1000), ")".repeat(1000));
        assert_eq!(p(&deep), None, "深すぎる入れ子は読めない式（stack を守る）");
        // S392: 左に深い鎖（括弧も `if` も無い）も上限で守る
        for op in ["+", "*", " and "] {
            let n = 100_000;
            assert_eq!(p(&vec!["1"; n].join(op)), None, "{op} の鎖 {n} 項");
        }
        let ok = vec!["1"; 250].join("+");
        assert!(p(&ok).is_some(), "250 項（499 トークン）は読める");
        assert_eq!(
            p(&format!("{ok}+1+1")),
            None,
            "500 トークンを超えると読めない"
        );
    }
}
