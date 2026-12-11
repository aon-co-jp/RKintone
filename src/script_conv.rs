//! ACCESS VBA と Kintone の JavaScript カスタマイズの単純な処理を、Rust・Python・Mojo へ変換する。
//! Converts simple ACCESS VBA and Kintone JavaScript customizations to Rust, Python and Mojo.
//!
//! 対象: 変数・If・For・While・Sub/Function・MsgBox/Debug.Print/console.log/alert・レコードの読み書き。
//! 値は「数・文字・真偽」の動的な型で表し(Kintone の値は文字で届くため)、変換先にも同じ小さな実行時を付ける。
//! 対象外の書き方は推測せず、行番号つきの誤りにする。

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub enum E {
    Num(f64),
    Str(String),
    Bool(bool),
    Var(String),
    Field(String),
    Bin(&'static str, Box<E>, Box<E>),
    Not(Box<E>),
    Neg(Box<E>),
    Call(String, Vec<E>),
    /// 配列の要素 / array element
    Index(String, Box<E>),
    /// 配列の要素の数 / array length
    Len(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum S {
    Assign(String, E),
    SetField(String, E),
    Print(E),
    If(Vec<(E, Vec<S>)>, Vec<S>),
    For { var: String, from: E, to: E, step: f64, body: Vec<S> },
    While(E, Vec<S>),
    Call(String, Vec<E>),
    Return(Option<E>),
    /// 配列を作り直す(要素の数・初期値)/ (re)create an array with a count and fill value
    ArrDim(String, E, E),
    /// 配列を値の並びで作る / create an array from a list
    ArrLit(String, Vec<E>),
    ArrSet(String, E, E),
    Push(String, E),
    /// On Error GoTo の範囲と、誤りのあとに続く処理 / protected body and the code from the error label on
    /// 3つ目が true なら誤りのときだけ後ろを実行(JS の catch)/ true: run the handler only on error (JS catch)
    Try(Vec<S>, Vec<S>, bool),
    /// Err.Raise 番号, , 説明 / raise an error
    Raise(E, E),
    /// 解析の途中だけの印 / parse-time markers only
    OnError(String),
    Label(String),
    /// Exit For / Exit Do / break
    Break,
}

#[derive(Clone, Debug)]
pub struct F {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<S>,
    pub returns: bool,
}

#[derive(Clone, Debug)]
pub struct Program {
    pub funcs: Vec<F>,
    pub entry: String,
}

const RET: &str = "ret_val";
const ERR_N: &str = "rk_err_n";
const ERR_D: &str = "rk_err_d";

/// ループの外の Exit For・Exit Do・break を断る / refuse a break outside a loop.
fn check_breaks(b: &[S], in_loop: bool) -> Result<(), String> {
    for s in b {
        match s {
            S::Break if !in_loop => return Err("Exit For / Exit Do / break outside a loop".into()),
            S::If(arms, e) => {
                for (_, x) in arms {
                    check_breaks(x, in_loop)?;
                }
                check_breaks(e, in_loop)?;
            }
            S::For { body, .. } | S::While(_, body) => check_breaks(body, true)?,
            S::Try(a, h, _) => {
                // 保護の中から外のループを抜けるのは未対応 / leaving an outer loop from inside a try is not supported
                check_breaks(a, false).map_err(|_| "break / Exit For inside try or On Error is not supported".to_string())?;
                check_breaks(h, in_loop)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// On Error GoTo L … L: … を Try にする(関数の一番外側に1組だけ)。
fn fold_on_error(body: Vec<S>) -> Result<Vec<S>, String> {
    fn nested(b: &[S]) -> bool {
        b.iter().any(|s| match s {
            S::OnError(_) | S::Label(_) => true,
            S::If(arms, e) => arms.iter().any(|(_, b)| nested(b)) || nested(e),
            S::For { body, .. } | S::While(_, body) => nested(body),
            _ => false,
        })
    }
    let mut pre = Vec::new();
    let mut it = body.into_iter();
    let label = loop {
        match it.next() {
            None => return Ok(pre),
            Some(S::OnError(l)) => break l,
            Some(S::Label(l)) => return Err(format!("label `{l}` comes before its On Error GoTo")),
            Some(x) => {
                if nested(std::slice::from_ref(&x)) {
                    return Err("On Error GoTo and its label must be at the top level of the procedure".into());
                }
                pre.push(x)
            }
        }
    };
    if label.is_empty() {
        // On Error Resume Next: 以降の文を1つずつ保護する / protect each following statement
        fn wrap(b: Vec<S>) -> Vec<S> {
            b.into_iter()
                .map(|s| match s {
                    S::Return(_) | S::Break => s,
                    S::If(arms, e) => S::If(arms.into_iter().map(|(c, b)| (c, wrap(b))).collect(), wrap(e)),
                    S::For { var, from, to, step, body } => S::For { var, from, to, step, body: wrap(body) },
                    S::While(c, b) => S::While(c, wrap(b)),
                    s => S::Try(vec![s], vec![], true),
                })
                .collect()
        }
        let rest: Vec<S> = it.collect();
        if nested(&rest) {
            return Err("only one On Error per procedure, at the top level".into());
        }
        pre.extend(wrap(rest));
        return Ok(pre);
    }
    let mut prot = Vec::new();
    let mut found = false;
    for x in it.by_ref() {
        match x {
            S::Label(l) if l == label => {
                found = true;
                break;
            }
            x => prot.push(x),
        }
    }
    if !found {
        return Err(format!("label `{label}:` for On Error GoTo is missing"));
    }
    let handler: Vec<S> = it.collect();
    if nested(&prot) || nested(&handler) {
        return Err("only one On Error GoTo per procedure, at the top level".into());
    }
    pre.push(S::Try(prot, handler, false));
    Ok(pre)
}
/// 組み込みの関数(変換後の名前)
const BUILTINS: [&str; 40] = ["len", "upper", "lower", "trim", "str", "num", "floor", "trunc", "abs", "sqrt", "left", "right", "mid1", "instr1", "replace_all", "replace1", "slice", "substring", "index0", "date_ser", "date_add", "date_diff", "date_part", "date_fmt", "today", "now", "num_fmt", "fixed", "locale", "round_even", "vmod", "idiv", "jround", "pint", "pfloat", "pow", "ceil", "max2", "min2", "sgn"];
/// JS の slice・substring で終わりを省いたとき / end of slice or substring when omitted
const TO_END: f64 = 1e15;

fn err(line: usize, msg: impl std::fmt::Display) -> String {
    format!("line {line}: {msg}")
}

// ---------------------------------------------------------------- 字句 / lexer

#[derive(Clone, Debug, PartialEq)]
enum T {
    Num(f64),
    Str(String),
    Id(String),
    Op(String),
    Nl,
}

fn lex(src: &str, vba: bool) -> Result<Vec<(T, usize)>, String> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let (mut i, mut line) = (0, 1);
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            out.push((T::Nl, line));
            line += 1;
            i += 1;
        } else if ch.is_whitespace() {
            i += 1;
        } else if vba && ch == '\'' || !vba && ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if !vba && ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                if c[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            i += 2;
        } else if vba && ch == '_' && c[i + 1..].iter().take_while(|x| **x != '\n').all(|x| x.is_whitespace()) && i > 0 && c[i - 1].is_whitespace() {
            // 行の継続
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            i += 1;
            line += 1;
        } else if ch.is_ascii_digit() || ch == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
            let s = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            let t: String = c[s..i].iter().collect();
            out.push((T::Num(t.parse().map_err(|_| err(line, format!("bad number {t}")))?), line));
        } else if ch == '"' || !vba && (ch == '\'' || ch == '`') {
            let q = ch;
            let mut s = String::new();
            i += 1;
            loop {
                match c.get(i) {
                    None | Some('\n') => return Err(err(line, "unterminated string")),
                    Some(&x) if x == q => {
                        if vba && c.get(i + 1) == Some(&'"') {
                            s.push('"');
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    }
                    Some('\\') if !vba => {
                        let e = *c.get(i + 1).ok_or_else(|| err(line, "bad escape"))?;
                        s.push(match e {
                            'n' => '\n',
                            't' => '\t',
                            other => other,
                        });
                        i += 2;
                    }
                    Some('$') if q == '`' => return Err(err(line, "template literals with ${} are not supported")),
                    Some(&x) => {
                        s.push(x);
                        i += 1;
                    }
                }
            }
            out.push((T::Str(s), line));
        } else if ch.is_alphabetic() || ch == '_' || ch == '$' {
            let s = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '$') {
                i += 1;
            }
            out.push((T::Id(c[s..i].iter().collect()), line));
        } else {
            let three: String = c[i..(i + 3).min(c.len())].iter().collect();
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            let op = if ["===", "!=="].contains(&three.as_str()) {
                three
            } else if ["<=", ">=", "<>", "==", "!=", "&&", "||", "++", "--", "+=", "-=", "*=", "/="].contains(&two.as_str()) {
                two
            } else {
                ch.to_string()
            };
            i += op.chars().count();
            out.push((T::Op(op), line));
        }
    }
    out.push((T::Nl, line));
    Ok(out)
}

struct P {
    t: Vec<(T, usize)>,
    i: usize,
    vba: bool,
    /// 関数の名前(小文字)→ 元の名前
    funcs: BTreeMap<String, String>,
    /// いま変換中の VBA Function の名前(戻り値の代入を見分ける)
    current: Option<String>,
    /// JavaScript でレコードを指す変数の名前
    rec_vars: BTreeSet<String>,
    /// VBA の With rs / With Me の中か
    in_with: bool,
    /// いまの関数の配列の名前 → VBA の下限 / arrays in the current function -> VBA lower bound
    arrays: BTreeMap<String, f64>,
    /// On Error GoTo の飛び先 / pending On Error label
    err_label: Option<String>,
    /// JS の catch (e) の名前 / the JS catch variable
    catch_var: Option<String>,
}

impl P {
    fn peek(&self) -> &T {
        &self.t[self.i.min(self.t.len() - 1)].0
    }
    fn line(&self) -> usize {
        self.t[self.i.min(self.t.len() - 1)].1
    }
    fn next(&mut self) -> T {
        let t = self.peek().clone();
        self.i += 1;
        t
    }
    fn is_op(&self, o: &str) -> bool {
        matches!(self.peek(), T::Op(x) if x == o)
    }
    fn is_kw(&self, k: &str) -> bool {
        matches!(self.peek(), T::Id(x) if x.eq_ignore_ascii_case(k))
    }
    fn kw_at(&self, n: usize, k: &str) -> bool {
        matches!(self.t.get(self.i + n), Some((T::Id(x), _)) if x.eq_ignore_ascii_case(k))
    }
    fn eat_op(&mut self, o: &str) -> bool {
        let y = self.is_op(o);
        if y {
            self.i += 1;
        }
        y
    }
    fn eat_kw(&mut self, k: &str) -> bool {
        let y = self.is_kw(k);
        if y {
            self.i += 1;
        }
        y
    }
    fn want_op(&mut self, o: &str) -> Result<(), String> {
        if self.eat_op(o) { Ok(()) } else { Err(err(self.line(), format!("expected `{o}`, found {:?}", self.peek()))) }
    }
    fn want_kw(&mut self, k: &str) -> Result<(), String> {
        if self.eat_kw(k) { Ok(()) } else { Err(err(self.line(), format!("expected `{k}`, found {:?}", self.peek()))) }
    }
    fn ident(&mut self) -> Result<String, String> {
        match self.next() {
            T::Id(x) => Ok(x),
            other => Err(err(self.line(), format!("expected a name, found {other:?}"))),
        }
    }
    fn skip_nl(&mut self) {
        while !self.at_end() && (matches!(self.peek(), T::Nl) || self.is_op(";") || self.vba && self.is_op(":")) {
            self.i += 1;
        }
    }
    fn end_stmt(&mut self) -> Result<(), String> {
        if matches!(self.peek(), T::Nl) || self.is_op(";") || self.vba && self.is_op(":") || !self.vba && self.is_op("}") {
            self.skip_nl();
            Ok(())
        } else {
            Err(err(self.line(), format!("unexpected {:?}", self.peek())))
        }
    }
    fn at_end(&self) -> bool {
        self.i >= self.t.len() - 1
    }

    // ----------------------------------------------------------- 式 / expressions
    fn expr(&mut self) -> Result<E, String> {
        self.or()
    }
    fn or(&mut self) -> Result<E, String> {
        let mut a = self.and()?;
        while self.vba && self.eat_kw("Or") || !self.vba && self.eat_op("||") {
            a = E::Bin("or", Box::new(a), Box::new(self.and()?));
        }
        Ok(a)
    }
    fn and(&mut self) -> Result<E, String> {
        let mut a = self.not()?;
        while self.vba && self.eat_kw("And") || !self.vba && self.eat_op("&&") {
            a = E::Bin("and", Box::new(a), Box::new(self.not()?));
        }
        Ok(a)
    }
    fn not(&mut self) -> Result<E, String> {
        if self.vba && self.eat_kw("Not") || !self.vba && self.eat_op("!") {
            return Ok(E::Not(Box::new(self.not()?)));
        }
        self.cmp()
    }
    fn cmp(&mut self) -> Result<E, String> {
        let a = self.concat()?;
        let ops: &[(&str, &'static str)] = if self.vba {
            &[("=", "=="), ("<>", "!="), ("<=", "<="), (">=", ">="), ("<", "<"), (">", ">")]
        } else {
            &[("===", "=="), ("!==", "!="), ("==", "=="), ("!=", "!="), ("<=", "<="), (">=", ">="), ("<", "<"), (">", ">")]
        };
        for (src, op) in ops {
            if self.eat_op(src) {
                return Ok(E::Bin(op, Box::new(a), Box::new(self.concat()?)));
            }
        }
        Ok(a)
    }
    fn concat(&mut self) -> Result<E, String> {
        let mut a = self.add()?;
        while self.vba && self.eat_op("&") {
            a = E::Bin("&", Box::new(a), Box::new(self.add()?));
        }
        Ok(a)
    }
    fn add(&mut self) -> Result<E, String> {
        let mut a = self.mul()?;
        loop {
            if self.eat_op("+") {
                a = E::Bin("+", Box::new(a), Box::new(self.mul()?));
            } else if self.eat_op("-") {
                a = E::Bin("-", Box::new(a), Box::new(self.mul()?));
            } else {
                return Ok(a);
            }
        }
    }
    fn mul(&mut self) -> Result<E, String> {
        let mut a = self.unary()?;
        loop {
            let op = if self.eat_op("*") {
                "*"
            } else if self.eat_op("/") {
                "/"
            } else if self.vba && self.eat_kw("Mod") {
                a = E::Call("vmod".into(), vec![a, self.unary()?]);
                continue;
            } else if self.vba && self.eat_op("\\") {
                a = E::Call("idiv".into(), vec![a, self.unary()?]);
                continue;
            } else if !self.vba && self.eat_op("%") {
                "%"
            } else {
                return Ok(a);
            };
            a = E::Bin(op, Box::new(a), Box::new(self.unary()?));
        }
    }
    fn unary(&mut self) -> Result<E, String> {
        if self.eat_op("-") {
            return Ok(E::Neg(Box::new(self.unary()?)));
        }
        if self.eat_op("+") {
            return Ok(E::Call("num".into(), vec![self.unary()?]));
        }
        self.power()
    }
    // VBA の ^ は単項の - より強く、左から結ぶ(-2^2 = -4、2^3^2 = 64)/ VBA ^ binds tighter than unary minus, left to right
    fn power(&mut self) -> Result<E, String> {
        let mut a = self.postfix()?;
        while self.vba && self.eat_op("^") {
            let b = if self.eat_op("-") { E::Neg(Box::new(self.postfix()?)) } else { self.postfix()? };
            a = E::Call("pow".into(), vec![a, b]);
        }
        Ok(a)
    }
    fn args(&mut self) -> Result<Vec<E>, String> {
        let mut v = Vec::new();
        if self.eat_op(")") {
            return Ok(v);
        }
        loop {
            v.push(self.expr()?);
            if self.eat_op(")") {
                return Ok(v);
            }
            self.want_op(",")?;
        }
    }
    fn postfix(&mut self) -> Result<E, String> {
        let mut e = self.primary()?;
        if !self.vba {
            // .length / .toUpperCase() / .toLowerCase() / .trim()
            while self.is_op(".") {
                let save = self.i;
                self.i += 1;
                let name = self.ident()?;
                let call = self.eat_op("(");
                if call && !self.is_op(")") {
                    // 引数つきの文字の関数 / string methods with arguments
                    let mut a = self.args()?;
                    let n = a.len();
                    let one = |f: &str, mut v: Vec<E>| E::Call(f.into(), { v.insert(0, e.clone()); v });
                    e = match (name.as_str(), n) {
                        ("slice", 1) | ("substring", 1) => one(&name, vec![a.remove(0), E::Num(TO_END)]),
                        ("slice", 2) | ("substring", 2) => one(&name, a),
                        ("indexOf", 1) => one("index0", a),
                        ("includes", 1) => E::Bin(">=", Box::new(one("index0", a)), Box::new(E::Num(0.0))),
                        ("startsWith", 1) => E::Bin("==", Box::new(one("index0", a)), Box::new(E::Num(0.0))),
                        ("charAt", 1) => {
                            let i = a.remove(0);
                            one("substring", vec![i.clone(), E::Bin("+", Box::new(i), Box::new(E::Num(1.0)))])
                        }
                        ("replace", 2) => one("replace1", a),
                        ("replaceAll", 2) => one("replace_all", a),
                        ("toFixed", 1) => one("fixed", a),
                        _ => return Err(err(self.line(), format!("unsupported `.{name}` with {n} arguments"))),
                    };
                    continue;
                }
                if call {
                    self.want_op(")")?;
                    if name == "toFixed" || name == "toLocaleString" {
                        e = if name == "toFixed" { E::Call("fixed".into(), vec![e, E::Num(0.0)]) } else { E::Call("locale".into(), vec![e]) };
                        continue;
                    }
                    let dp = match name.as_str() { "getFullYear" => "y", "getMonth" => "m", "getDate" => "d", "getDay" => "w", "getHours" => "h", "getMinutes" => "n", "getSeconds" => "s", _ => "" };
                    if !dp.is_empty() {
                        let c = E::Call("date_part".into(), vec![E::Str(dp.into()), e]);
                        e = if dp == "m" { E::Bin("-", Box::new(c), Box::new(E::Num(1.0))) } else { c };
                        continue;
                    }
                }
                let f = match (name.as_str(), call) {
                    ("length", false) => "len",
                    ("toUpperCase", true) => "upper",
                    ("toLowerCase", true) => "lower",
                    ("trim", true) => "trim",
                    ("toString", true) => "str",
                    _ => {
                        self.i = save;
                        return Err(err(self.line(), format!("unsupported member `.{name}`")));
                    }
                };
                e = E::Call(f.into(), vec![e]);
            }
        }
        Ok(e)
    }
    fn primary(&mut self) -> Result<E, String> {
        let line = self.line();
        match self.next() {
            T::Num(n) => Ok(E::Num(n)),
            T::Str(s) => Ok(E::Str(s)),
            T::Op(o) if o == "(" => {
                let e = self.expr()?;
                self.want_op(")")?;
                Ok(e)
            }
            // With rs ... .code ... End With
            T::Op(o) if self.vba && (o == "." || o == "!") && self.in_with => Ok(E::Field(self.ident()?)),
            T::Op(o) if self.vba && o == "!" => Err(err(line, "unexpected `!`")),
            T::Id(id) => {
                if self.vba {
                    self.vba_name(id, line)
                } else {
                    self.js_name(id, line)
                }
            }
            other => Err(err(line, format!("unexpected {other:?}"))),
        }
    }

    // VBA: rs!code / rs("code") / Me!code / Me.code / 関数 / 変数
    fn vba_name(&mut self, id: String, line: usize) -> Result<E, String> {
        let lower = id.to_ascii_lowercase();
        match lower.as_str() {
            "true" => return Ok(E::Bool(true)),
            "false" => return Ok(E::Bool(false)),
            _ => {}
        }
        if lower == "err" && self.eat_op(".") {
            let m = self.ident()?.to_ascii_lowercase();
            return match m.as_str() {
                "number" => Ok(E::Var(ERR_N.into())),
                "description" => Ok(E::Var(ERR_D.into())),
                _ => Err(err(line, format!("Err.{m} is not supported"))),
            };
        }
        if self.eat_op("!") {
            return Ok(E::Field(self.ident()?));
        }
        if lower == "me" && self.eat_op(".") {
            return Ok(E::Field(self.ident()?));
        }
        if (lower == "ubound" || lower == "lbound") && self.eat_op("(") {
            let a = self.ident()?.to_ascii_lowercase();
            self.want_op(")")?;
            let lo = *self.arrays.get(&a).ok_or_else(|| err(line, format!("`{a}` is not an array")))?;
            return Ok(if lower == "lbound" { E::Num(lo) } else { E::Bin("-", Box::new(E::Len(a)), Box::new(E::Num(1.0))) });
        }
        if self.arrays.contains_key(&lower) {
            self.want_op("(")?;
            let k = self.expr()?;
            self.want_op(")")?;
            return Ok(E::Index(lower, Box::new(k)));
        }
        if self.is_op("(") {
            self.i += 1;
            let args = self.args()?;
            let builtin = match lower.as_str() {
                "len" => Some("len"),
                "ucase" | "ucase$" => Some("upper"),
                "lcase" | "lcase$" => Some("lower"),
                "trim" | "trim$" => Some("trim"),
                "cstr" | "str" => Some("str"),
                "val" | "cdbl" | "clng" | "csng" | "ccur" => Some("num"),
                "int" => Some("floor"),
                "fix" => Some("trunc"),
                "abs" => Some("abs"),
                "sqr" => Some("sqrt"),
                _ => None,
            };
            if let Some(b) = builtin {
                return Ok(E::Call(b.into(), args));
            }
            let n = args.len();
            let strf = match (lower.as_str(), n) {
                ("left" | "left$", 2) => Some(E::Call("left".into(), args.clone())),
                ("right" | "right$", 2) => Some(E::Call("right".into(), args.clone())),
                ("mid" | "mid$", 2) => Some(E::Call("mid1".into(), vec![args[0].clone(), args[1].clone(), E::Num(-1.0)])),
                ("mid" | "mid$", 3) => Some(E::Call("mid1".into(), args.clone())),
                ("instr", 2) => Some(E::Call("instr1".into(), vec![E::Num(1.0), args[0].clone(), args[1].clone()])),
                ("instr", 3) => Some(E::Call("instr1".into(), args.clone())),
                ("replace", 3) => Some(E::Call("replace_all".into(), args.clone())),
                ("date", 0) => Some(E::Call("today".into(), vec![])),
                ("sgn", 1) => Some(E::Call("sgn".into(), args.clone())),
                ("round", 1) => Some(E::Call("round_even".into(), vec![args[0].clone(), E::Num(0.0)])),
                ("round", 2) => Some(E::Call("round_even".into(), args.clone())),
                ("now", 0) => Some(E::Call("now".into(), vec![])),
                ("hour" | "minute" | "second", 1) => Some(E::Call("date_part".into(), vec![E::Str(if lower == "minute" { "n".into() } else { lower[..1].into() }), args[0].clone()])),
                ("dateserial", 3) => Some(E::Call("date_ser".into(), args.clone())),
                ("dateadd", 3) => Some(E::Call("date_add".into(), args.clone())),
                ("datediff", 3) => Some(E::Call("date_diff".into(), args.clone())),
                ("datevalue" | "cdate", 1) => Some(E::Call("date_add".into(), vec![E::Str("d".into()), E::Num(0.0), args[0].clone()])),
                ("year" | "month" | "day", 1) => Some(E::Call("date_part".into(), vec![E::Str(lower[..1].into()), args[0].clone()])),
                ("weekday", 1) => Some(E::Bin("+", Box::new(E::Call("date_part".into(), vec![E::Str("w".into()), args[0].clone()])), Box::new(E::Num(1.0)))),
                ("format" | "format$", 2) => {
                    if let E::Str(f) = &args[1] {
                        let named = match f.to_ascii_lowercase().as_str() {
                            "currency" => Some("¥#,##0"),
                            "standard" => Some("#,##0.00"),
                            "fixed" => Some("0.00"),
                            "percent" => Some("0.00%"),
                            "short date" => Some("yyyy/mm/dd"),
                            "long time" => Some("h:nn:ss"),
                            "short time" => Some("hh:nn"),
                            _ => None,
                        };
                        if let Some(n) = named {
                            let fun = if n.contains(['#', '0']) { "num_fmt" } else { "date_fmt" };
                            return Ok(E::Call(fun.into(), vec![args[0].clone(), E::Str(n.into())]));
                        }
                        if f.contains(';') {
                            return Err(err(line, format!("Format with sections (`;`) is not supported: `{f}`")));
                        }
                        if f.contains(['#', '0']) {
                            return Ok(E::Call("num_fmt".into(), args.clone()));
                        }
                    }
                    Some(E::Call("date_fmt".into(), args.clone()))
                }
                ("left" | "left$" | "right" | "right$" | "mid" | "mid$" | "instr" | "replace" | "date" | "dateserial" | "dateadd" | "datediff" | "datevalue" | "cdate" | "year" | "month" | "day" | "weekday" | "now" | "hour" | "minute" | "second" | "round" | "sgn" | "format" | "format$", _) => {
                    return Err(err(line, format!("{id} with {n} arguments is not supported")));
                }
                _ => None,
            };
            if let Some(e) = strf {
                return Ok(e);
            }
            if let Some(f) = self.funcs.get(&lower) {
                return Ok(E::Call(f.clone(), args));
            }
            // rs("code") の形
            if let [E::Str(code)] = args.as_slice() {
                return Ok(E::Field(code.clone()));
            }
            return Err(err(line, format!("unknown function `{id}`")));
        }
        if lower == "date" || lower == "now" {
            return Ok(E::Call(if lower == "now" { "now" } else { "today" }.into(), vec![]));
        }
        if let Some(f) = self.funcs.get(&lower) {
            if self.current.as_deref() != Some(&lower) {
                return Ok(E::Call(f.clone(), vec![]));
            }
            return Ok(E::Var(RET.into()));
        }
        Ok(E::Var(lower))
    }

    // JS: record.code.value / record['code'].value / event.record.code.value / Number() / Math.x()
    fn js_name(&mut self, id: String, line: usize) -> Result<E, String> {
        if self.catch_var.as_deref() == Some(id.as_str()) {
            self.want_op(".")?;
            let m = self.ident()?;
            return if m == "message" { Ok(E::Var(ERR_D.into())) } else { Err(err(line, format!("only `{id}.message` is supported"))) };
        }
        if id == "new" {
            let cls = self.ident()?;
            if cls != "Date" {
                return Err(err(line, format!("`new {cls}` is not supported")));
            }
            self.want_op("(")?;
            let mut a = self.args()?;
            return match a.len() {
                0 => Ok(E::Call("now".into(), vec![])),
                1 => Ok(E::Call("date_fmt".into(), vec![a.remove(0), E::Str("yyyy-mm-dd hh:nn:ss".into())])),
                3 => {
                    let d = a.pop().unwrap();
                    let m = a.pop().unwrap();
                    let y = a.pop().unwrap();
                    Ok(E::Call("date_ser".into(), vec![y, E::Bin("+", Box::new(m), Box::new(E::Num(1.0))), d]))
                }
                n => Err(err(line, format!("`new Date` with {n} arguments is not supported (use 0, 1 or 3)"))),
            };
        }
        match id.as_str() {
            "true" => return Ok(E::Bool(true)),
            "false" => return Ok(E::Bool(false)),
            _ => {}
        }
        if let Some(code) = self.js_field(&id)? {
            return Ok(E::Field(code));
        }
        let lower = id.to_ascii_lowercase();
        if self.arrays.contains_key(&lower) {
            if self.eat_op("[") {
                let k = self.expr()?;
                self.want_op("]")?;
                return Ok(E::Index(lower, Box::new(k)));
            }
            if self.is_op(".") && matches!(self.t.get(self.i + 1), Some((T::Id(x), _)) if x == "length") {
                self.i += 2;
                return Ok(E::Len(lower));
            }
            return Err(err(line, format!("use `{id}[i]` or `{id}.length` (whole arrays cannot be passed or copied)")));
        }
        if id == "Math" && self.eat_op(".") {
            let f = self.ident()?;
            self.want_op("(")?;
            let args = self.args()?;
            let b = match f.as_str() {
                "floor" => "floor",
                "trunc" => "trunc",
                "abs" => "abs",
                "sqrt" => "sqrt",
                "round" => "jround",
                "ceil" => "ceil",
                "pow" if args.len() == 2 => "pow",
                "max" | "min" => {
                    // Math.max(a, b, c) → max2(max2(a, b), c)。引数なしは -Infinity / Infinity
                    let f2 = if f == "max" { "max2" } else { "min2" };
                    let mut it = args.into_iter();
                    let inf = E::Bin("/", Box::new(E::Num(1.0)), Box::new(E::Num(0.0)));
                    let first = it.next().unwrap_or(if f == "max" { E::Neg(Box::new(inf)) } else { inf });
                    let first = E::Call(f2.into(), vec![first.clone(), first]);
                    return Ok(it.fold(first, |a, b| E::Call(f2.into(), vec![a, b])));
                }
                _ => return Err(err(line, format!("unsupported Math.{f}"))),
            };
            return Ok(E::Call(b.into(), args));
        }
        if self.eat_op("(") {
            let args = self.args()?;
            let b = match id.as_str() {
                "Number" | "parseFloat" => Some("num"),
                "parseInt" => Some("trunc_num"),
                "String" => Some("str"),
                _ => None,
            };
            if id == "parseInt" || id == "parseFloat" {
                if args.len() == 2 && !matches!(args[1], E::Num(r) if r == 10.0) || args.len() > 2 || (id == "parseFloat" && args.len() != 1) || args.is_empty() {
                    return Err(err(line, format!("{id} is supported with one argument (parseInt also with radix 10)")));
                }
                return Ok(E::Call(if id == "parseInt" { "pint" } else { "pfloat" }.into(), vec![args[0].clone()]));
            }
            if let Some(b) = b {
                return Ok(E::Call(b.into(), args));
            }
            if let Some(f) = self.funcs.get(&id.to_ascii_lowercase()) {
                return Ok(E::Call(f.clone(), args));
            }
            return Err(err(line, format!("unknown function `{id}`")));
        }
        // 変数のあとの .length・.slice(…) などは呼び出し側で読む / members after a variable are read by the caller
        Ok(E::Var(id.to_ascii_lowercase()))
    }

    /// `record.code.value` のような形なら項目コードを返す(`id` は読んだ直後)
    fn js_field(&mut self, id: &str) -> Result<Option<String>, String> {
        let save = self.i;
        let mut is_rec = self.rec_vars.contains(id);
        if id == "event" && self.is_op(".") && matches!(self.t.get(self.i + 1), Some((T::Id(x), _)) if x == "record") {
            self.i += 2;
            is_rec = true;
        }
        if !is_rec {
            self.i = save;
            return Ok(None);
        }
        let code = if self.eat_op(".") {
            self.ident()?
        } else if self.eat_op("[") {
            let T::Str(s) = self.next() else { return Err(err(self.line(), "expected a quoted field code")) };
            self.want_op("]")?;
            s
        } else {
            self.i = save;
            return Ok(None);
        };
        self.want_op(".")?;
        let v = self.ident()?;
        if v != "value" {
            return Err(err(self.line(), "only `.value` of a field is supported"));
        }
        Ok(Some(code))
    }

    // ----------------------------------------------------------- VBA 文 / statements
    fn vba_block(&mut self, ends: &[&str]) -> Result<Vec<S>, String> {
        let mut out = Vec::new();
        loop {
            self.skip_nl();
            if self.at_end() {
                return Err(err(self.line(), format!("missing {}", ends.join("/"))));
            }
            if ends.iter().any(|e| {
                let mut words = e.split(' ');
                let first = words.next().unwrap();
                let second = words.next();
                self.is_kw(first) && second.is_none_or(|s| self.kw_at(1, s))
            }) {
                return Ok(out);
            }
            if let Some(s) = self.vba_stmt()? {
                out.push(s);
            }
        }
    }

    fn vba_stmt(&mut self) -> Result<Option<S>, String> {
        let line = self.line();
        // 誤りの飛び先の行 / the error label line
        if let (T::Id(x), Some((T::Op(o), _))) = (self.peek().clone(), self.t.get(self.i + 1)) {
            if o == ":" && self.err_label.as_deref() == Some(x.to_ascii_lowercase().as_str()) {
                self.i += 2;
                self.skip_nl();
                return Ok(Some(S::Label(x.to_ascii_lowercase())));
            }
        }
        if self.is_kw("Select") && self.kw_at(1, "Case") {
            // Select Case は一時変数と If の並びにする / lower Select Case to a temp variable and an If chain
            self.i += 2;
            let subject = self.expr()?;
            self.end_stmt()?;
            let tmp = format!("rk_sel{}", self.i);
            let t = || Box::new(E::Var(tmp.clone()));
            let mut arms = Vec::new();
            let mut otherwise = Vec::new();
            loop {
                self.skip_nl();
                if self.is_kw("End") && self.kw_at(1, "Select") {
                    self.i += 2;
                    self.end_stmt()?;
                    break;
                }
                self.want_kw("Case")?;
                if self.eat_kw("Else") {
                    self.end_stmt()?;
                    otherwise = self.vba_block(&["End Select"])?;
                    continue;
                }
                let mut cond: Option<E> = None;
                loop {
                    // Is は省略できる(VBA が補う)/ Is may be omitted (VBA inserts it)
                    let bare_cmp = ["<>", "<", "<=", ">", ">="].iter().any(|o| self.is_op(o));
                    let c = if self.eat_kw("Is") || bare_cmp {
                        let op = match self.next() {
                            T::Op(o) if ["=", "<>", "<", "<=", ">", ">="].contains(&o.as_str()) => o,
                            other => return Err(err(line, format!("expected a comparison after Case Is, found {other:?}"))),
                        };
                        let op: &'static str = match op.as_str() { "=" => "==", "<>" => "!=", "<" => "<", "<=" => "<=", ">" => ">", _ => ">=" };
                        E::Bin(op, t(), Box::new(self.expr()?))
                    } else {
                        let a = self.expr()?;
                        if self.eat_kw("To") {
                            let b = self.expr()?;
                            E::Bin("and", Box::new(E::Bin(">=", t(), Box::new(a))), Box::new(E::Bin("<=", t(), Box::new(b))))
                        } else {
                            E::Bin("==", t(), Box::new(a))
                        }
                    };
                    cond = Some(match cond { None => c, Some(p) => E::Bin("or", Box::new(p), Box::new(c)) });
                    if !self.eat_op(",") {
                        break;
                    }
                }
                self.end_stmt()?;
                let body = self.vba_block(&["Case", "End Select"])?;
                arms.push((cond.unwrap(), body));
            }
            let mut out = vec![S::Assign(tmp.clone(), subject)];
            if arms.is_empty() {
                out.extend(otherwise);
            } else {
                out.push(S::If(arms, otherwise));
            }
            return Ok(Some(S::If(vec![(E::Bool(true), out)], vec![])));
        }
        if self.is_kw("On") && self.kw_at(1, "Error") {
            self.i += 2;
            if self.eat_kw("Resume") {
                self.want_kw("Next")?;
                if self.err_label.is_some() {
                    return Err(err(line, "only one On Error per procedure"));
                }
                self.err_label = Some(String::new());
                self.end_stmt()?;
                return Ok(Some(S::OnError(String::new())));
            }
            self.want_kw("GoTo")?;
            if matches!(self.peek(), T::Num(_)) {
                return Err(err(line, "On Error GoTo 0 is not supported"));
            }
            let l = self.ident()?.to_ascii_lowercase();
            if self.err_label.is_some() {
                return Err(err(line, "only one On Error GoTo per procedure"));
            }
            self.err_label = Some(l.clone());
            self.end_stmt()?;
            return Ok(Some(S::OnError(l)));
        }
        if self.eat_kw("Resume") {
            return Err(err(line, "Resume is not supported (the handler runs to the end of the procedure)"));
        }
        if self.is_kw("Err") && matches!(self.t.get(self.i + 1), Some((T::Op(o), _)) if o == ".") {
            self.i += 2;
            if self.eat_kw("Clear") {
                self.end_stmt()?;
                return Ok(Some(S::If(vec![(E::Bool(true), vec![S::Assign(ERR_N.into(), E::Num(0.0)), S::Assign(ERR_D.into(), E::Str(String::new()))])], vec![])));
            }
            self.want_kw("Raise")?;
            let n = self.expr()?;
            let mut d = E::Str(String::new());
            if self.eat_op(",") {
                if !self.is_op(",") {
                    self.expr()?;
                }
                if self.eat_op(",") {
                    d = self.expr()?;
                }
            }
            self.end_stmt()?;
            return Ok(Some(S::Raise(n, d)));
        }
        if self.eat_kw("Dim") || self.eat_kw("Const") {
            let is_const = matches!(&self.t[self.i - 1].0, T::Id(x) if x.eq_ignore_ascii_case("Const"));
            let mut first = None;
            let mut strings: Vec<S> = Vec::new();
            loop {
                let name = self.ident()?.to_ascii_lowercase();
                if !is_const && self.eat_op("(") {
                    // Dim a(n) / Dim a(l To u) [As 型]
                    let (lo, hi) = self.vba_bounds(line)?;
                    let fill = self.vba_fill()?;
                    self.arrays.insert(name.clone(), lo);
                    let s = S::ArrDim(name, E::Num(hi + 1.0), fill);
                    if first.is_some() || !strings.is_empty() {
                        return Err(err(line, "declare an array on its own Dim line"));
                    }
                    first = Some(s);
                    if !self.eat_op(",") {
                        break;
                    }
                    continue;
                }
                let mut is_string = false;
                if self.eat_kw("As") {
                    self.eat_kw("New");
                    is_string = self.ident()?.eq_ignore_ascii_case("String");
                }
                if is_const || self.is_op("=") {
                    self.want_op("=")?;
                    strings.push(S::Assign(name, self.expr()?));
                } else if is_string {
                    // As String は空の文字で始まる / As String starts as ""
                    strings.push(S::Assign(name, E::Str(String::new())));
                }
                if !self.eat_op(",") {
                    break;
                }
            }
            self.end_stmt()?;
            if let Some(a) = first {
                if !strings.is_empty() {
                    return Err(err(line, "declare an array on its own Dim line"));
                }
                return Ok(Some(a));
            }
            return Ok(match strings.len() {
                0 => None,
                1 => strings.pop(),
                _ => Some(S::If(vec![(E::Bool(true), strings)], vec![])),
            });
        }
        if self.eat_kw("ReDim") {
            if self.eat_kw("Preserve") {
                return Err(err(line, "ReDim Preserve is not supported"));
            }
            let name = self.ident()?.to_ascii_lowercase();
            self.want_op("(")?;
            let (lo, hi) = self.vba_bounds(line)?;
            let fill = self.vba_fill()?;
            self.arrays.insert(name.clone(), lo);
            self.end_stmt()?;
            return Ok(Some(S::ArrDim(name, E::Num(hi + 1.0), fill)));
        }
        if self.eat_kw("With") {
            // レコードを指す With だけ(rs・Me などの名前)。入れ子は不可。
            self.ident()?;
            self.end_stmt()?;
            if self.in_with {
                return Err(err(line, "nested With is not supported"));
            }
            self.in_with = true;
            let body = self.vba_block(&["End With"]);
            self.in_with = false;
            let body = body?;
            self.i += 2;
            self.end_stmt()?;
            return Ok(Some(S::If(vec![(E::Bool(true), body)], vec![])));
        }
        if self.eat_kw("If") {
            return self.vba_if().map(Some);
        }
        if self.eat_kw("For") {
            let var = self.ident()?.to_ascii_lowercase();
            self.want_op("=")?;
            let from = self.expr()?;
            self.want_kw("To")?;
            let to = self.expr()?;
            let step = if self.eat_kw("Step") { const_num(&self.expr()?).ok_or_else(|| err(line, "Step must be a constant number"))? } else { 1.0 };
            self.end_stmt()?;
            let body = self.vba_block(&["Next"])?;
            self.want_kw("Next")?;
            if matches!(self.peek(), T::Id(_)) {
                self.i += 1;
            }
            self.end_stmt()?;
            return Ok(Some(S::For { var, from, to, step, body }));
        }
        if self.is_kw("Do") && self.kw_at(1, "While") {
            self.i += 2;
            let cond = self.expr()?;
            self.end_stmt()?;
            let body = self.vba_block(&["Loop"])?;
            self.want_kw("Loop")?;
            self.end_stmt()?;
            return Ok(Some(S::While(cond, body)));
        }
        if self.eat_kw("While") {
            let cond = self.expr()?;
            self.end_stmt()?;
            let body = self.vba_block(&["Wend"])?;
            self.want_kw("Wend")?;
            self.end_stmt()?;
            return Ok(Some(S::While(cond, body)));
        }
        if self.eat_kw("Exit") {
            let what = self.ident()?.to_ascii_lowercase();
            self.end_stmt()?;
            if what == "for" || what == "do" {
                return Ok(Some(S::Break));
            }
            return Ok(Some(S::Return(self.current.as_ref().map(|_| E::Var(RET.into())))));
        }
        if self.eat_kw("MsgBox") {
            let paren = self.eat_op("(");
            let e = self.expr()?;
            if self.eat_op(",") {
                return Err(err(line, "MsgBox with buttons or a title is not supported"));
            }
            if paren {
                self.want_op(")")?;
            }
            self.end_stmt()?;
            return Ok(Some(S::Print(e)));
        }
        if self.is_kw("Debug") && matches!(self.t.get(self.i + 1), Some((T::Op(o), _)) if o == ".") {
            self.i += 2;
            self.want_kw("Print")?;
            let e = self.expr()?;
            self.end_stmt()?;
            return Ok(Some(S::Print(e)));
        }
        if self.eat_kw("Call") {
            let name = self.ident()?;
            let f = self.funcs.get(&name.to_ascii_lowercase()).cloned().ok_or_else(|| err(line, format!("unknown procedure `{name}`")))?;
            let args = if self.eat_op("(") { self.args()? } else { vec![] };
            self.end_stmt()?;
            return Ok(Some(S::Call(f, args)));
        }
        if self.eat_kw("Set") {
            return Err(err(line, "object variables (Set) are not supported; use rs!code or Me!code for the current record"));
        }
        // rs.Edit / rs.Update は書き込みの区切りなので捨てる(書き込みは代入の時点で行う)
        if matches!(self.peek(), T::Id(_)) && matches!(self.t.get(self.i + 1), Some((T::Op(o), _)) if o == ".") && matches!(self.t.get(self.i + 2), Some((T::Id(m), _)) if ["edit", "update", "addnew"].contains(&m.to_ascii_lowercase().as_str())) {
            self.i += 3;
            self.end_stmt()?;
            return Ok(None);
        }
        // With の中の .Edit / .Update / .AddNew も捨てる
        if self.in_with && self.is_op(".") && matches!(self.t.get(self.i + 1), Some((T::Id(m), _)) if ["edit", "update", "addnew"].contains(&m.to_ascii_lowercase().as_str())) {
            self.i += 2;
            self.end_stmt()?;
            return Ok(None);
        }
        // 代入か手続きの呼び出し
        let target = self.primary()?;
        if self.eat_op("=") {
            let value = self.expr()?;
            self.end_stmt()?;
            return Ok(Some(match target {
                E::Var(v) => S::Assign(v, value),
                E::Field(c) => S::SetField(c, value),
                E::Index(a, k) => S::ArrSet(a, *k, value),
                _ => return Err(err(line, "cannot assign to this")),
            }));
        }
        let call = match target {
            E::Call(name, args) if self.funcs.values().any(|f| f == &name) => S::Call(name, args),
            E::Var(v) if self.funcs.contains_key(&v) => {
                let name = self.funcs[&v].clone();
                let mut args = Vec::new();
                if !matches!(self.peek(), T::Nl) {
                    loop {
                        args.push(self.expr()?);
                        if !self.eat_op(",") {
                            break;
                        }
                    }
                }
                S::Call(name, args)
            }
            other => return Err(err(line, format!("unsupported statement starting with {other:?}"))),
        };
        self.end_stmt()?;
        Ok(Some(call))
    }

    /// `n)` か `l To u)` を読む(定数だけ)/ read constant bounds
    fn vba_bounds(&mut self, line: usize) -> Result<(f64, f64), String> {
        let a = const_num(&self.expr()?).ok_or_else(|| err(line, "array bounds must be constant numbers"))?;
        let (lo, hi) = if self.eat_kw("To") { (a, const_num(&self.expr()?).ok_or_else(|| err(line, "array bounds must be constant numbers"))?) } else { (0.0, a) };
        self.want_op(")")?;
        if lo < 0.0 || hi < lo || hi > 100_000.0 || lo.fract() != 0.0 || hi.fract() != 0.0 {
            return Err(err(line, "array bounds must be whole numbers with 0 <= lower <= upper <= 100000"));
        }
        Ok((lo, hi))
    }
    /// `As String` なら "" を、それ以外は 0 を初期値にする
    fn vba_fill(&mut self) -> Result<E, String> {
        if self.eat_kw("As") {
            let t = self.ident()?;
            if t.eq_ignore_ascii_case("String") {
                return Ok(E::Str(String::new()));
            }
        }
        Ok(E::Num(0.0))
    }

    fn vba_if(&mut self) -> Result<S, String> {
        let mut arms = Vec::new();
        let cond = self.expr()?;
        self.want_kw("Then")?;
        if !matches!(self.peek(), T::Nl) {
            // 1行の If
            let s = self.vba_stmt()?.into_iter().collect();
            arms.push((cond, s));
            return Ok(S::If(arms, vec![]));
        }
        let body = self.vba_block(&["ElseIf", "Else", "End If"])?;
        arms.push((cond, body));
        loop {
            if self.eat_kw("ElseIf") {
                let c = self.expr()?;
                self.want_kw("Then")?;
                let b = self.vba_block(&["ElseIf", "Else", "End If"])?;
                arms.push((c, b));
            } else if self.eat_kw("Else") {
                let b = self.vba_block(&["End If"])?;
                self.i += 2;
                self.end_stmt()?;
                return Ok(S::If(arms, b));
            } else {
                self.i += 2;
                self.end_stmt()?;
                return Ok(S::If(arms, vec![]));
            }
        }
    }

    fn vba_program(&mut self, entry: Option<&str>) -> Result<Program, String> {
        // 先に手続きの名前を集める
        for k in 0..self.t.len().saturating_sub(1) {
            if let (T::Id(a), T::Id(b)) = (&self.t[k].0, &self.t[k + 1].0) {
                let prev_end = k > 0 && matches!(&self.t[k - 1].0, T::Id(x) if x.eq_ignore_ascii_case("End") || x.eq_ignore_ascii_case("Exit"));
                if (a.eq_ignore_ascii_case("Sub") || a.eq_ignore_ascii_case("Function")) && !prev_end {
                    self.funcs.insert(b.to_ascii_lowercase(), b.clone());
                }
            }
        }
        let mut funcs = Vec::new();
        loop {
            self.skip_nl();
            if self.at_end() {
                break;
            }
            if self.eat_kw("Option") {
                while !matches!(self.peek(), T::Nl) {
                    self.i += 1;
                }
                self.end_stmt()?;
                continue;
            }
            self.eat_kw("Public");
            self.eat_kw("Private");
            let returns = if self.eat_kw("Function") {
                true
            } else if self.eat_kw("Sub") {
                false
            } else {
                return Err(err(self.line(), "only Sub and Function are allowed at module level"));
            };
            let name = self.ident()?;
            self.want_op("(")?;
            let mut params = Vec::new();
            while !self.eat_op(")") {
                self.eat_kw("ByVal");
                self.eat_kw("ByRef");
                self.eat_kw("Optional");
                params.push(self.ident()?.to_ascii_lowercase());
                if self.eat_kw("As") {
                    self.ident()?;
                }
                self.eat_op(",");
            }
            if self.eat_kw("As") {
                self.ident()?;
            }
            self.end_stmt()?;
            self.current = returns.then(|| name.to_ascii_lowercase());
            self.arrays.clear();
            self.err_label = None;
            let body = self.vba_block(&["End Sub", "End Function"])?;
            let fline = self.line();
            let mut body = fold_on_error(body).map_err(|m| err(fline, m))?;
            self.i += 2;
            self.current = None;
            if returns {
                body.insert(0, S::Assign(RET.into(), E::Num(0.0)));
                body.push(S::Return(Some(E::Var(RET.into()))));
            }
            check_breaks(&body, false).map_err(|m| err(fline, m))?;
            funcs.push(F { name, params, body, returns });
        }
        let entry = match entry {
            Some(e) => funcs.iter().find(|f| f.name.eq_ignore_ascii_case(e)).ok_or_else(|| format!("entry `{e}` not found"))?.name.clone(),
            None => funcs.iter().find(|f| !f.returns && f.params.is_empty()).ok_or("no Sub without parameters to start from")?.name.clone(),
        };
        Ok(Program { funcs, entry })
    }

    // ----------------------------------------------------------- JS 文 / statements
    fn js_block(&mut self) -> Result<Vec<S>, String> {
        self.skip_nl();
        if !self.eat_op("{") {
            // 中かっこのない1文
            return Ok(self.js_stmt()?.into_iter().collect());
        }
        let mut out = Vec::new();
        loop {
            self.skip_nl();
            if self.eat_op("}") {
                return Ok(out);
            }
            if self.at_end() {
                return Err(err(self.line(), "missing `}`"));
            }
            if let Some(s) = self.js_stmt()? {
                out.push(s);
            }
        }
    }

    fn js_assign_tail(&mut self, target: E, line: usize) -> Result<S, String> {
        let make = |v: E| match &target {
            E::Var(n) => Ok(S::Assign(n.clone(), v)),
            E::Field(c) => Ok(S::SetField(c.clone(), v)),
            E::Index(a, k) => Ok(S::ArrSet(a.clone(), (**k).clone(), v)),
            _ => Err(err(line, "cannot assign to this")),
        };
        for (src, op) in [("+=", "+"), ("-=", "-"), ("*=", "*"), ("/=", "/")] {
            if self.eat_op(src) {
                let v = self.expr()?;
                return make(E::Bin(op, Box::new(target.clone()), Box::new(v)));
            }
        }
        if self.eat_op("++") {
            return make(E::Bin("+", Box::new(target.clone()), Box::new(E::Num(1.0))));
        }
        if self.eat_op("--") {
            return make(E::Bin("-", Box::new(target.clone()), Box::new(E::Num(1.0))));
        }
        self.want_op("=")?;
        let v = self.expr()?;
        make(v)
    }

    fn js_stmt(&mut self) -> Result<Option<S>, String> {
        let line = self.line();
        if self.eat_kw("break") {
            self.end_stmt()?;
            return Ok(Some(S::Break));
        }
        if self.eat_kw("var") || self.eat_kw("let") || self.eat_kw("const") {
            let name = self.ident()?;
            if self.eat_op("=") {
                // const record = event.record;
                if self.is_kw("event") && matches!(self.t.get(self.i + 2), Some((T::Id(x), _)) if x == "record") && !matches!(self.t.get(self.i + 3), Some((T::Op(o), _)) if o == "." || o == "[") {
                    self.i += 3;
                    self.rec_vars.insert(name);
                    self.end_stmt()?;
                    return Ok(None);
                }
                if self.eat_op("[") {
                    // const a = [1, 2, 3];
                    let mut items = Vec::new();
                    loop {
                        self.skip_nl();
                        if self.eat_op("]") {
                            break;
                        }
                        items.push(self.expr()?);
                        self.skip_nl();
                        if !self.eat_op(",") {
                            self.skip_nl();
                            self.want_op("]")?;
                            break;
                        }
                    }
                    let lower = name.to_ascii_lowercase();
                    self.arrays.insert(lower.clone(), 0.0);
                    self.end_stmt()?;
                    return Ok(Some(S::ArrLit(lower, items)));
                }
                let v = self.expr()?;
                self.end_stmt()?;
                return Ok(Some(S::Assign(name.to_ascii_lowercase(), v)));
            }
            self.end_stmt()?;
            return Ok(None);
        }
        if self.eat_kw("switch") {
            // switch は一時変数と if の並びにする。各 case は break か return で終える。
            // lower switch to a temp variable and an if chain; each case must end with break or return.
            self.want_op("(")?;
            let subject = self.expr()?;
            self.want_op(")")?;
            self.skip_nl();
            self.want_op("{")?;
            let tmp = format!("rk_sw{}", self.i);
            let mut arms: Vec<(E, Vec<S>)> = Vec::new();
            let mut otherwise: Option<Vec<S>> = None;
            loop {
                self.skip_nl();
                if self.eat_op("}") {
                    break;
                }
                let mut cond: Option<E> = None;
                let mut is_default = false;
                loop {
                    self.skip_nl();
                    if self.eat_kw("case") {
                        let v = self.expr()?;
                        self.want_op(":")?;
                        let c = E::Bin("==", Box::new(E::Var(tmp.clone())), Box::new(v));
                        cond = Some(match cond { None => c, Some(p) => E::Bin("or", Box::new(p), Box::new(c)) });
                    } else if self.eat_kw("default") {
                        self.want_op(":")?;
                        is_default = true;
                    } else {
                        break;
                    }
                }
                if cond.is_none() && !is_default {
                    return Err(err(self.line(), "expected case or default"));
                }
                let mut body = Vec::new();
                loop {
                    self.skip_nl();
                    if self.is_kw("case") || self.is_kw("default") || self.is_op("}") {
                        break;
                    }
                    if let Some(x) = self.js_stmt()? {
                        body.push(x);
                    }
                }
                let ends = matches!(body.last(), Some(S::Break) | Some(S::Return(_)));
                if matches!(body.last(), Some(S::Break)) {
                    body.pop();
                }
                if !ends && !self.is_op("}") {
                    return Err(err(self.line(), "each case must end with break or return (fall-through is not supported)"));
                }
                check_breaks(&body, false).map_err(|_| err(self.line(), "break inside a case must be the last statement"))?;
                if is_default {
                    if cond.is_some() {
                        return Err(err(self.line(), "case and default on the same body are not supported"));
                    }
                    otherwise = Some(body);
                } else {
                    arms.push((cond.unwrap(), body));
                }
            }
            let mut out = vec![S::Assign(tmp, subject)];
            let otherwise = otherwise.unwrap_or_default();
            if arms.is_empty() {
                out.extend(otherwise);
            } else {
                out.push(S::If(arms, otherwise));
            }
            return Ok(Some(S::If(vec![(E::Bool(true), out)], vec![])));
        }
        if self.eat_kw("try") {
            let body = self.js_block()?;
            self.skip_nl();
            self.want_kw("catch")?;
            let saved = self.catch_var.take();
            if self.eat_op("(") {
                self.catch_var = Some(self.ident()?);
                self.want_op(")")?;
            }
            let handler = self.js_block()?;
            self.catch_var = saved;
            if self.is_kw("finally") {
                return Err(err(line, "finally is not supported"));
            }
            return Ok(Some(S::Try(body, handler, true)));
        }
        if self.eat_kw("throw") {
            self.want_kw("new")?;
            self.ident()?;
            self.want_op("(")?;
            let m = if self.is_op(")") { E::Str(String::new()) } else { self.expr()? };
            self.want_op(")")?;
            self.end_stmt()?;
            return Ok(Some(S::Raise(E::Num(5.0), m)));
        }
        if self.eat_kw("if") {
            let mut arms = Vec::new();
            let mut otherwise = Vec::new();
            loop {
                self.want_op("(")?;
                let c = self.expr()?;
                self.want_op(")")?;
                arms.push((c, self.js_block()?));
                self.skip_nl();
                if self.is_kw("else") && self.kw_at(1, "if") {
                    self.i += 2;
                    continue;
                }
                if self.eat_kw("else") {
                    otherwise = self.js_block()?;
                }
                break;
            }
            return Ok(Some(S::If(arms, otherwise)));
        }
        if self.eat_kw("for") {
            // for (let i = a; i <= b; i++) だけを受け付ける
            self.want_op("(")?;
            // let・var なしは、外で宣言した変数を使う形 / without let or var the loop uses an outer variable
            let _ = self.eat_kw("let") || self.eat_kw("var");
            let var = self.ident()?.to_ascii_lowercase();
            self.want_op("=")?;
            let from = self.expr()?;
            self.want_op(";")?;
            let v2 = self.ident()?.to_ascii_lowercase();
            let (to, down) = if self.eat_op("<=") {
                (self.expr()?, false)
            } else if self.eat_op("<") {
                (E::Bin("-", Box::new(self.expr()?), Box::new(E::Num(1.0))), false)
            } else if self.eat_op(">=") {
                (self.expr()?, true)
            } else if self.eat_op(">") {
                (E::Bin("+", Box::new(self.expr()?), Box::new(E::Num(1.0))), true)
            } else {
                return Err(err(line, "for condition must be <, <=, > or >="));
            };
            self.want_op(";")?;
            let v3 = self.ident()?.to_ascii_lowercase();
            let step = if self.eat_op("++") {
                1.0
            } else if self.eat_op("--") {
                -1.0
            } else if self.eat_op("+=") {
                const_num(&self.expr()?).ok_or_else(|| err(line, "step must be a constant number"))?
            } else if self.eat_op("-=") {
                -const_num(&self.expr()?).ok_or_else(|| err(line, "step must be a constant number"))?
            } else {
                return Err(err(line, "for update must be ++, --, += or -="));
            };
            self.want_op(")")?;
            if v2 != var || v3 != var || (step < 0.0) != down {
                return Err(err(line, "unsupported for loop shape"));
            }
            let body = self.js_block()?;
            return Ok(Some(S::For { var, from, to, step, body }));
        }
        if self.eat_kw("while") {
            self.want_op("(")?;
            let c = self.expr()?;
            self.want_op(")")?;
            return Ok(Some(S::While(c, self.js_block()?)));
        }
        if self.eat_kw("return") {
            if self.is_kw("event") {
                self.i += 1;
                self.end_stmt()?;
                return Ok(Some(S::Return(None)));
            }
            let v = if matches!(self.peek(), T::Nl) || self.is_op(";") || self.is_op("}") { None } else { Some(self.expr()?) };
            self.end_stmt()?;
            return Ok(Some(S::Return(v)));
        }
        if self.is_kw("console") || self.is_kw("alert") || self.is_kw("window") {
            if self.eat_kw("console") {
                self.want_op(".")?;
                self.want_kw("log")?;
            } else {
                if self.eat_kw("window") {
                    self.want_op(".")?;
                }
                self.want_kw("alert")?;
            }
            self.want_op("(")?;
            let e = self.expr()?;
            if self.eat_op(",") {
                return Err(err(line, "console.log with several values is not supported; join them with +"));
            }
            self.want_op(")")?;
            self.end_stmt()?;
            return Ok(Some(S::Print(e)));
        }
        let T::Id(id) = self.next() else { return Err(err(line, format!("unexpected {:?}", self.t[self.i - 1].0))) };
        if let Some(code) = self.js_field(&id)? {
            let s = self.js_assign_tail(E::Field(code), line)?;
            self.end_stmt()?;
            return Ok(Some(s));
        }
        let lower = id.to_ascii_lowercase();
        if self.arrays.contains_key(&lower) {
            if self.is_op(".") && matches!(self.t.get(self.i + 1), Some((T::Id(x), _)) if x == "push") {
                self.i += 2;
                self.want_op("(")?;
                let v = self.expr()?;
                self.want_op(")")?;
                self.end_stmt()?;
                return Ok(Some(S::Push(lower, v)));
            }
            self.want_op("[")?;
            let k = self.expr()?;
            self.want_op("]")?;
            let s = self.js_assign_tail(E::Index(lower, Box::new(k)), line)?;
            self.end_stmt()?;
            return Ok(Some(s));
        }
        // d.setDate(x) / setMonth(x) / setFullYear(x): 日付を作り直して代入 / rebuild the date and assign
        if self.is_op(".") && matches!(self.t.get(self.i + 1), Some((T::Id(x), _)) if x.starts_with("set")) {
            self.i += 1;
            let m = self.ident()?;
            self.want_op("(")?;
            let a = self.expr()?;
            self.want_op(")")?;
            self.end_stmt()?;
            let v = id.to_ascii_lowercase();
            let part = |k: &str| E::Call("date_part".into(), vec![E::Str(k.into()), E::Var(v.clone())]);
            let one = E::Num(1.0);
            let (y, mo, d) = match m.as_str() {
                "setDate" => (part("y"), part("m"), a),
                "setMonth" => (part("y"), E::Bin("+", Box::new(a), Box::new(one)), part("d")),
                "setFullYear" => (a, part("m"), part("d")),
                _ => return Err(err(line, format!("`.{m}` is not supported (setDate, setMonth, setFullYear only)"))),
            };
            return Ok(Some(S::Assign(v.clone(), E::Call("date_ser".into(), vec![y, mo, d]))));
        }
        if self.eat_op("(") {
            let name = self.funcs.get(&id.to_ascii_lowercase()).cloned().ok_or_else(|| err(line, format!("unknown function `{id}`")))?;
            let args = self.args()?;
            self.end_stmt()?;
            return Ok(Some(S::Call(name, args)));
        }
        let s = self.js_assign_tail(E::Var(id.to_ascii_lowercase()), line)?;
        self.end_stmt()?;
        Ok(Some(s))
    }

    fn js_function(&mut self, name: String) -> Result<F, String> {
        self.want_op("(")?;
        let mut params = Vec::new();
        while !self.eat_op(")") {
            params.push(self.ident()?.to_ascii_lowercase());
            self.eat_op(",");
        }
        self.arrays.clear();
        let body = self.js_block()?;
        let returns = contains_value_return(&body);
        check_breaks(&body, false).map_err(|m| err(self.line(), m))?;
        Ok(F { name, params, body, returns })
    }

    fn js_program(&mut self, event: Option<&str>) -> Result<Program, String> {
        for k in 0..self.t.len().saturating_sub(1) {
            if let (T::Id(a), T::Id(b)) = (&self.t[k].0, &self.t[k + 1].0) {
                if a == "function" {
                    self.funcs.insert(b.to_ascii_lowercase(), b.clone());
                }
            }
        }
        let mut funcs = Vec::new();
        let mut handlers: Vec<(Vec<String>, F)> = Vec::new();
        loop {
            self.skip_nl();
            if self.at_end() {
                break;
            }
            // (function () { 'use strict'; ... })(); の包みを外す
            if self.is_op("(") && self.kw_at(1, "function") && matches!(self.t.get(self.i + 3), Some((T::Op(o), _)) if o == ")") {
                self.i += 6;
                continue;
            }
            if self.is_op("(") && self.kw_at(1, "function") {
                self.i += 2;
                self.want_op("(")?;
                self.want_op(")")?;
                self.want_op("{")?;
                continue;
            }
            if self.is_op("}") && matches!(self.t.get(self.i + 1), Some((T::Op(o), _)) if o == ")") {
                self.i += 2;
                if self.eat_op("(") {
                    self.want_op(")")?;
                } else {
                    self.want_op(")")?;
                    self.want_op("(")?;
                    self.want_op(")")?;
                }
                continue;
            }
            if matches!(self.peek(), T::Str(s) if s == "use strict") {
                self.i += 1;
                continue;
            }
            if self.eat_kw("function") {
                let name = self.ident()?;
                funcs.push(self.js_function(name)?);
                continue;
            }
            if self.eat_kw("kintone") {
                self.want_op(".")?;
                self.want_kw("events")?;
                self.want_op(".")?;
                self.want_kw("on")?;
                self.want_op("(")?;
                let mut names = Vec::new();
                if self.eat_op("[") {
                    while !self.eat_op("]") {
                        self.skip_nl();
                        let T::Str(s) = self.next() else { return Err(err(self.line(), "expected an event name")) };
                        names.push(s);
                        self.skip_nl();
                        self.eat_op(",");
                        self.skip_nl();
                    }
                } else {
                    let T::Str(s) = self.next() else { return Err(err(self.line(), "expected an event name")) };
                    names.push(s);
                }
                self.want_op(",")?;
                self.skip_nl();
                let line = self.line();
                let mut f = if self.eat_kw("function") {
                    self.js_function(String::new())?
                } else if self.eat_op("(") {
                    // (event) => { ... }
                    let p = self.ident()?;
                    self.want_op(")")?;
                    self.want_op("=")?;
                    self.want_op(">")?;
                    self.arrays.clear();
                    let body = self.js_block()?;
                    check_breaks(&body, false).map_err(|m| err(self.line(), m))?;
                    F { name: String::new(), params: vec![p], body, returns: false }
                } else {
                    return Err(err(line, "expected a function"));
                };
                if f.params.first().is_some_and(|p| p != "event") {
                    return Err(err(line, "name the handler's parameter `event`"));
                }
                f.params.clear();
                f.returns = false;
                f.name = format!("on_event_{}", handlers.len() + 1);
                self.skip_nl();
                self.want_op(")")?;
                self.end_stmt().ok();
                handlers.push((names, f));
                continue;
            }
            return Err(err(self.line(), format!("unsupported top-level {:?}", self.peek())));
        }
        let pick = match event {
            Some(e) => handlers.iter().position(|(n, _)| n.iter().any(|x| x == e)).ok_or_else(|| format!("no handler for event `{e}`"))?,
            None if handlers.is_empty() => return Err("no kintone.events.on handler".into()),
            None => 0,
        };
        let entry = handlers[pick].1.name.clone();
        funcs.extend(handlers.into_iter().map(|(_, f)| f));
        Ok(Program { funcs, entry })
    }
}

fn contains_value_return(body: &[S]) -> bool {
    body.iter().any(|s| match s {
        S::Return(Some(_)) => true,
        S::If(arms, e) => arms.iter().any(|(_, b)| contains_value_return(b)) || contains_value_return(e),
        S::For { body, .. } | S::While(_, body) => contains_value_return(body),
        _ => false,
    })
}

fn const_num(e: &E) -> Option<f64> {
    match e {
        E::Num(n) => Some(*n),
        E::Neg(x) => const_num(x).map(|n| -n),
        _ => None,
    }
}

/// ACCESS VBA を読む。`entry` は最初に動かす Sub(省略時は引数のない最初の Sub)。
pub fn parse_vba(src: &str, entry: Option<&str>) -> Result<Program, String> {
    let mut p = P { t: lex(src, true)?, i: 0, vba: true, funcs: BTreeMap::new(), current: None, rec_vars: BTreeSet::new(), in_with: false, arrays: BTreeMap::new(), err_label: None, catch_var: None };
    p.vba_program(entry)
}

/// Kintone の JavaScript カスタマイズを読む。`event` は動かすイベント名(省略時は最初の handler)。
pub fn parse_js(src: &str, event: Option<&str>) -> Result<Program, String> {
    let mut p = P { t: lex(src, false)?, i: 0, vba: false, funcs: BTreeMap::new(), current: None, rec_vars: BTreeSet::new(), in_with: false, arrays: BTreeMap::new(), err_label: None, catch_var: None };
    p.js_program(event)
}

// ---------------------------------------------------------------- 出力 / emit

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    Rust,
    Python,
    Mojo,
}

impl Lang {
    pub fn parse(s: &str) -> Option<Lang> {
        match s.to_ascii_lowercase().as_str() {
            "rust" => Some(Lang::Rust),
            "python" | "rmojo" => Some(Lang::Python),
            "mojo" => Some(Lang::Mojo),
            _ => None,
        }
    }
}

fn locals(f: &F) -> BTreeSet<String> {
    fn walk(b: &[S], out: &mut BTreeSet<String>) {
        for s in b {
            match s {
                S::Assign(v, _) => {
                    out.insert(v.clone());
                }
                S::For { var, body, .. } => {
                    out.insert(var.clone());
                    walk(body, out);
                }
                S::If(arms, e) => {
                    arms.iter().for_each(|(_, b)| walk(b, out));
                    walk(e, out);
                }
                S::While(_, b) => walk(b, out),
                S::Try(a, b, _) => {
                    out.insert(ERR_N.into());
                    out.insert(ERR_D.into());
                    walk(a, out);
                    walk(b, out);
                }
                _ => {}
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(&f.body, &mut out);
    for p in &f.params {
        out.remove(p);
    }
    out
}

fn arrays_of(f: &F) -> BTreeSet<String> {
    fn walk(b: &[S], out: &mut BTreeSet<String>) {
        for s in b {
            match s {
                S::ArrDim(a, _, _) | S::ArrLit(a, _) => {
                    out.insert(a.clone());
                }
                S::For { body, .. } => walk(body, out),
                S::If(arms, e) => {
                    arms.iter().for_each(|(_, b)| walk(b, out));
                    walk(e, out);
                }
                S::While(_, b) => walk(b, out),
                S::Try(a, b, _) => {
                    walk(a, out);
                    walk(b, out);
                }
                _ => {}
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(&f.body, &mut out);
    out
}

fn ident(name: &str) -> String {
    // 変換先の予約語と重ならないように
    let reserved = ["fn", "let", "mut", "type", "match", "loop", "move", "ref", "self", "def", "var", "from", "in", "is", "not", "and", "or", "pass", "lambda", "global", "print", "len", "str", "rec", "main", "struct", "trait", "impl", "use", "mod", "pub", "where", "async", "await", "yield", "with", "as", "del", "try", "raise"];
    let mut s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    if s.is_empty() || s.chars().next().unwrap().is_ascii_digit() || reserved.contains(&s.as_str()) {
        s = format!("v_{s}");
    }
    s
}

fn fname(name: &str) -> String {
    format!("u_{}", ident(name).to_ascii_lowercase())
}

fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn num_lit(n: f64) -> String {
    let s = format!("{n:?}");
    if s.contains('.') || s.contains('e') { s } else { format!("{s}.0") }
}

struct Em {
    in_try: bool,
    lang: Lang,
    out: String,
    funcs: BTreeMap<String, bool>,
}

impl Em {
    fn e(&self, e: &E) -> String {
        let l = self.lang;
        match e {
            E::Num(n) => match l {
                Lang::Python => format!("float({})", num_lit(*n)),
                _ => format!("vn({})", num_lit(*n)),
            },
            E::Str(s) => match l {
                Lang::Python => quote(s),
                Lang::Rust => format!("vs({})", quote(s)),
                Lang::Mojo => format!("vs(String({}))", quote(s)),
            },
            E::Bool(b) => match l {
                Lang::Python => if *b { "True".into() } else { "False".into() },
                Lang::Rust => format!("vb({b})"),
                Lang::Mojo => if *b { "vb(True)".into() } else { "vb(False)".into() },
            },
            E::Var(v) => match l {
                Lang::Rust => format!("{}.clone()", ident(v)),
                _ => ident(v),
            },
            E::Field(c) => format!("rget(rec, {})", quote(c)),
            E::Index(a, k) => match l {
                Lang::Rust => format!("aget(&{}, &{})", ident(a), self.e(k)),
                _ => format!("aget({}, {})", ident(a), self.e(k)),
            },
            E::Len(a) => match l {
                Lang::Rust => format!("vn({}.len() as f64)", ident(a)),
                Lang::Python => format!("float(len({}))", ident(a)),
                Lang::Mojo => format!("vn(Float64(len({})))", ident(a)),
            },
            E::Bin(op, a, b) => {
                let f = match *op {
                    "+" => "add",
                    "-" => "sub",
                    "*" => "mul",
                    "/" => "div",
                    "%" => "rem",
                    "&" => "cat",
                    "==" => "eq",
                    "!=" => "ne",
                    "<" => "lt",
                    "<=" => "le",
                    ">" => "gt",
                    ">=" => "ge",
                    "and" => "and_",
                    "or" => "or_",
                    _ => unreachable!(),
                };
                let (a, b) = (self.e(a), self.e(b));
                match l {
                    Lang::Rust => format!("{f}(&{a}, &{b})"),
                    _ => format!("{f}({a}, {b})"),
                }
            }
            E::Not(a) => match l {
                Lang::Rust => format!("not_(&{})", self.e(a)),
                _ => format!("not_({})", self.e(a)),
            },
            E::Neg(a) => match l {
                Lang::Rust => format!("neg(&{})", self.e(a)),
                _ => format!("neg({})", self.e(a)),
            },
            E::Call(name, args) => {
                if BUILTINS.contains(&name.as_str()) {
                    let a: Vec<String> = args.iter().map(|x| self.e(x)).collect();
                    match l {
                        Lang::Rust if a.is_empty() => format!("b_{name}()"),
                        Lang::Rust => format!("b_{name}(&{})", a.join(", &")),
                        _ => format!("b_{name}({})", a.join(", ")),
                    }
                } else {
                    if l == Lang::Rust {
                        // 引数を先に計算してから rec を渡す(借用が重ならないように)
                        let lets: String = args.iter().enumerate().map(|(k, x)| format!("let a{k} = {}; ", self.e(x))).collect();
                        let names: String = (0..args.len()).map(|k| format!(", a{k}")).collect();
                        return format!("{{ {lets}{}(rec{names}) }}", fname(name));
                    }
                    let mut a = vec!["rec".to_string()];
                    a.extend(args.iter().map(|x| self.e(x)));
                    format!("{}({})", fname(name), a.join(", "))
                }
            }
        }
    }

    fn line(&mut self, depth: usize, s: &str) {
        let pad = if self.lang == Lang::Rust { "    " } else { "    " };
        for _ in 0..depth {
            self.out.push_str(pad);
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn cond(&self, e: &E) -> String {
        match self.lang {
            Lang::Rust => format!("truth(&{})", self.e(e)),
            _ => format!("truth({})", self.e(e)),
        }
    }

    fn block(&mut self, b: &[S], d: usize, f: &F) {
        if b.is_empty() && self.lang != Lang::Rust {
            self.line(d, "pass");
        }
        for s in b {
            self.stmt(s, d, f);
        }
    }

    fn stmt(&mut self, s: &S, d: usize, f: &F) {
        let rust = self.lang == Lang::Rust;
        match s {
            S::Assign(v, e) => {
                let t = format!("{} = {}{}", ident(v), self.e(e), if rust { ";" } else { "" });
                self.line(d, &t);
            }
            S::SetField(c, e) => {
                let t = if rust { format!("{{ let v = {}; rset(rec, {}, v); }}", self.e(e), quote(c)) } else { format!("rset(rec, {}, {})", quote(c), self.e(e)) };
                self.line(d, &t);
            }
            S::Print(e) => {
                let t = if rust { format!("println!(\"{{}}\", b_str_s(&{}));", self.e(e)) } else { format!("print(b_str_s({}))", self.e(e)) };
                self.line(d, &t);
            }
            S::Call(n, a) => {
                let c = self.e(&E::Call(n.clone(), a.clone()));
                let t = if rust { format!("{c};") } else if self.funcs.get(n).copied().unwrap_or(false) { format!("_ = {c}") } else { c };
                self.line(d, &t);
            }
            S::Return(v) if rust && self.in_try => {
                let t = match (v, f.returns) {
                    (Some(e), true) => format!("return Some({});", self.e(e)),
                    _ => "return Some(vn(0.0));".to_string(),
                };
                self.line(d, &t);
            }
            S::Return(v) => {
                let t = match (v, f.returns) {
                    (Some(e), true) => format!("return {}{}", self.e(e), if rust { ";" } else { "" }),
                    (_, true) => format!("return {}{}", self.e(&E::Num(0.0)), if rust { ";" } else { "" }),
                    _ => format!("return{}", if rust { ";" } else { "" }),
                };
                self.line(d, &t);
            }
            S::If(arms, otherwise) => {
                for (k, (c, b)) in arms.iter().enumerate() {
                    let head = match (rust, k) {
                        (true, 0) => format!("if {} {{", self.cond(c)),
                        (true, _) => format!("}} else if {} {{", self.cond(c)),
                        (false, 0) => format!("if {}:", self.cond(c)),
                        (false, _) => format!("elif {}:", self.cond(c)),
                    };
                    self.line(d, &head);
                    self.block(b, d + 1, f);
                }
                if !otherwise.is_empty() {
                    self.line(d, if rust { "} else {" } else { "else:" });
                    self.block(otherwise, d + 1, f);
                }
                if rust {
                    self.line(d, "}");
                }
            }
            S::For { var, from, to, step, body } => {
                // 終わりの値は最初に1回だけ計算する(VBA と同じ)。JS は毎回比べるが、本体で変えない単純な形だけを受け付ける。
                let v = ident(var);
                let cmp = if *step >= 0.0 { "le" } else { "ge" };
                let st = num_lit(*step);
                if rust {
                    self.line(d, &format!("{v} = {};", self.e(from)));
                    self.line(d, &format!("let end_{v} = {};", self.e(to)));
                    self.line(d, &format!("while truth(&{cmp}(&{v}, &end_{v})) {{"));
                    self.block(body, d + 1, f);
                    self.line(d + 1, &format!("{v} = add(&{v}, &vn({st}));"));
                    self.line(d, "}");
                } else {
                    let vn_ = if self.lang == Lang::Python { format!("float({st})") } else { format!("vn({st})") };
                    self.line(d, &format!("{v} = {}", self.e(from)));
                    self.line(d, &format!("var end_{v} = {}", self.e(to)).replace("var ", if self.lang == Lang::Mojo { "var " } else { "" }));
                    self.line(d, &format!("while truth({cmp}({v}, end_{v})):"));
                    self.block(body, d + 1, f);
                    self.line(d + 1, &format!("{v} = add({v}, {vn_})"));
                }
            }
            S::OnError(_) | S::Label(_) => unreachable!("folded by fold_on_error"),
            S::Break => self.line(d, if rust { "break;" } else { "break" }),
            S::Raise(n, m) => {
                let t = if rust { format!("raise_(&{}, &{});", self.e(n), self.e(m)) } else { format!("raise_({}, {})", self.e(n), self.e(m)) };
                self.line(d, &t);
            }
            S::Try(body, handler, catch_only) => {
                let (en, ed) = (ident(ERR_N), ident(ERR_D));
                match self.lang {
                    Lang::Rust => {
                        self.line(d, "TRY.with(|t| t.set(t.get() + 1));");
                        self.line(d, "let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Option<V> {");
                        let outer = self.in_try;
                        self.in_try = true;
                        self.block(body, d + 1, f);
                        self.in_try = outer;
                        self.line(d + 1, "#[allow(unreachable_code)]");
                        self.line(d + 1, "None");
                        self.line(d, "}));");
                        self.line(d, "TRY.with(|t| t.set(t.get() - 1));");
                        self.line(d, "match r {");
                        self.line(d + 1, if self.in_try { "Ok(Some(v)) => return Some(v)," } else if f.returns { "Ok(Some(v)) => return v," } else { "Ok(Some(_)) => return," });
                        self.line(d + 1, "Ok(None) => {}");
                        self.line(d + 1, &format!("Err(p) => {{ let m = err_msg(p); {en} = err_num(&m); {ed} = err_desc(&m);"));
                        if *catch_only {
                            self.block(handler, d + 2, f);
                        }
                        self.line(d + 1, "}");
                        self.line(d, "}");
                    }
                    _ => {
                        self.line(d, "try:");
                        self.block(body, d + 1, f);
                        let py = self.lang == Lang::Python;
                        self.line(d, if py { "except Exception as rk_e:" } else { "except rk_e:" });
                        let m = if py { "str(rk_e)" } else { "String(rk_e)" };
                        self.line(d + 1, &format!("{en} = err_num({m})"));
                        self.line(d + 1, &format!("{ed} = err_desc({m})"));
                        if *catch_only {
                            for x in handler {
                                self.stmt(x, d + 1, f);
                            }
                        }
                    }
                }
                if !*catch_only {
                    for x in handler {
                        self.stmt(x, d, f);
                    }
                }
            }
            S::ArrDim(a, n, fill) => {
                let t = if rust { format!("{} = arr_new(&{}, &{});", ident(a), self.e(n), self.e(fill)) } else { format!("{} = arr_new({}, {})", ident(a), self.e(n), self.e(fill)) };
                self.line(d, &t);
            }
            S::ArrLit(a, items) => {
                let xs: Vec<String> = items.iter().map(|x| self.e(x)).collect();
                match self.lang {
                    Lang::Rust => self.line(d, &format!("{} = vec![{}];", ident(a), xs.join(", "))),
                    Lang::Python => self.line(d, &format!("{} = [{}]", ident(a), xs.join(", "))),
                    Lang::Mojo => {
                        self.line(d, &format!("{} = List[V]()", ident(a)));
                        for x in xs {
                            self.line(d, &format!("{}.append({x})", ident(a)));
                        }
                    }
                }
            }
            S::ArrSet(a, k, v) => {
                let t = if rust { format!("{{ let k = {}; let v = {}; aset(&mut {}, &k, v); }}", self.e(k), self.e(v), ident(a)) } else { format!("aset({}, {}, {})", ident(a), self.e(k), self.e(v)) };
                self.line(d, &t);
            }
            S::Push(a, v) => {
                let t = if rust { format!("{{ let v = {}; {}.push(v); }}", self.e(v), ident(a)) } else { format!("{}.append({})", ident(a), self.e(v)) };
                self.line(d, &t);
            }
            S::While(c, b) => {
                if rust {
                    self.line(d, &format!("while {} {{", self.cond(c)));
                    self.block(b, d + 1, f);
                    self.line(d, "}");
                } else {
                    self.line(d, &format!("while {}:", self.cond(c)));
                    self.block(b, d + 1, f);
                }
            }
        }
    }

    fn func(&mut self, f: &F) {
        let arrs = arrays_of(f);
        let ls: BTreeSet<String> = locals(f).difference(&arrs).cloned().collect();
        let name = fname(&f.name);
        match self.lang {
            Lang::Rust => {
                let mut ps = vec!["rec: &mut Rec".to_string()];
                ps.extend(f.params.iter().map(|p| format!("mut {}: V", ident(p))));
                let ret = if f.returns { " -> V" } else { "" };
                self.line(0, "#[allow(unused_mut, unused_variables, unused_assignments, non_snake_case)]");
                self.line(0, &format!("fn {name}({}){ret} {{", ps.join(", ")));
                for v in &ls {
                    self.line(1, &format!("let mut {} = vn(0.0);", ident(v)));
                }
                for a in &arrs {
                    self.line(1, &format!("let mut {}: Vec<V> = Vec::new();", ident(a)));
                }
                if ls.contains(ERR_D) {
                    self.line(1, &format!("{} = vs(\"\");", ident(ERR_D)));
                }
                self.block(&f.body, 1, f);
                if f.returns {
                    self.line(1, "#[allow(unreachable_code)]");
                    self.line(1, "vn(0.0)");
                }
                self.line(0, "}");
            }
            Lang::Python => {
                let mut ps = vec!["rec".to_string()];
                ps.extend(f.params.iter().map(|p| ident(p)));
                self.line(0, &format!("def {name}({}):", ps.join(", ")));
                for v in &ls {
                    self.line(1, &format!("{} = 0.0", ident(v)));
                }
                for a in &arrs {
                    self.line(1, &format!("{} = []", ident(a)));
                }
                if ls.contains(ERR_D) {
                    self.line(1, &format!("{} = \"\"", ident(ERR_D)));
                }
                self.block(&f.body, 1, f);
                if f.returns && !matches!(f.body.last(), Some(S::Return(_))) {
                    self.line(1, "return 0.0");
                }
            }
            Lang::Mojo => {
                let mut ps = vec!["mut rec: Dict[String, V]".to_string()];
                ps.extend(f.params.iter().map(|p| format!("var {}: V", ident(p))));
                let ret = if f.returns { " -> V" } else { "" };
                self.line(0, &format!("def {name}({}) raises{ret}:", ps.join(", ")));
                for v in &ls {
                    self.line(1, &format!("var {} = vn(0.0)", ident(v)));
                }
                for a in &arrs {
                    self.line(1, &format!("var {} = List[V]()", ident(a)));
                }
                if ls.contains(ERR_D) {
                    self.line(1, &format!("{} = vs(String(\"\"))", ident(ERR_D)));
                }
                self.block(&f.body, 1, f);
                if f.returns && !matches!(f.body.last(), Some(S::Return(_))) {
                    self.line(1, "return vn(0.0)");
                }
            }
        }
        self.out.push('\n');
    }
}

/// レコードの初期値(JSON の数・文字・真偽)を変換先の書き方にする。
fn record_init(lang: Lang, record: &serde_json::Map<String, serde_json::Value>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (k, v) in record {
        let e = match v {
            serde_json::Value::Number(n) => E::Num(n.as_f64().ok_or("bad number")?),
            serde_json::Value::String(s) => E::Str(s.clone()),
            serde_json::Value::Bool(b) => E::Bool(*b),
            _ => return Err(format!("record value for `{k}` must be a number, string or boolean")),
        };
        let em = Em { in_try: false, lang, out: String::new(), funcs: BTreeMap::new() };
        out.push(match lang {
            Lang::Rust => format!("rset(&mut rec, {}, {});", quote(k), em.e(&e)),
            _ => format!("rset(rec, {}, {})", quote(k), em.e(&e)),
        });
    }
    Ok(out)
}

/// 変換する。出力は単独で動くプログラムで、print の行のあとに `--- record` と `code=value` を名前順に出す。
pub fn emit(p: &Program, lang: Lang, record: &serde_json::Map<String, serde_json::Value>) -> Result<String, String> {
    let mut em = Em { in_try: false, lang, out: String::new(), funcs: p.funcs.iter().map(|f| (f.name.clone(), f.returns)).collect() };
    em.out.push_str(match lang {
        Lang::Rust => RUST_RT,
        Lang::Python => PY_RT,
        Lang::Mojo => MOJO_RT,
    });
    em.out.push('\n');
    for f in &p.funcs {
        em.func(f);
    }
    let init = record_init(lang, record)?;
    let entry = fname(&p.entry);
    match lang {
        Lang::Rust => {
            em.line(0, "fn main() {");
            em.line(1, "install_hook();");
            em.line(1, "let mut rec: Rec = Rec::new();");
            for i in &init {
                em.line(1, i);
            }
            em.line(1, &format!("{entry}(&mut rec);"));
            em.line(1, "dump(&rec);");
            em.line(0, "}");
        }
        Lang::Python => {
            em.line(0, "def main():");
            em.line(1, "rec = {}");
            for i in &init {
                em.line(1, i);
            }
            em.line(1, &format!("{entry}(rec)"));
            em.line(1, "dump(rec)");
            em.out.push_str("\n\nif __name__ == \"__main__\":\n    main()\n");
        }
        Lang::Mojo => {
            em.line(0, "def main() raises:");
            em.line(1, "var rec = Dict[String, V]()");
            for i in &init {
                em.line(1, i);
            }
            em.line(1, &format!("{entry}(rec)"));
            em.line(1, "dump(rec)");
        }
    }
    Ok(strip_today(em.out))
}

/// 今日の日付を使わないプログラムからは、時計と環境変数に触れる部分を外す(サンドボックスの検査に掛からないように)。
fn strip_today(out: String) -> String {
    if out.matches("b_today(").count() > 1 || out.matches("b_now(").count() > 2 {
        return out;
    }
    let mut o = String::with_capacity(out.len());
    let mut skip = false;
    for line in out.split_inclusive('\n') {
        let t = line.trim_end();
        if t.starts_with("#[allow(dead_code)] fn b_today") || t.starts_with("#[allow(dead_code)] fn b_now") || t == "from std.os import getenv" || t == "from std.python import Python" {
            continue;
        }
        if t.starts_with("def b_today(") || t.starts_with("def b_now(") {
            skip = true;
            continue;
        }
        if skip {
            if t.is_empty() || line.starts_with(' ') {
                continue;
            }
            skip = false;
        }
        o.push_str(line);
    }
    o
}

/// 元の言語の名前("vba" / "kintone-js")から読む。
pub fn convert(from: &str, source: &str, to: Lang, entry: Option<&str>, record: &serde_json::Map<String, serde_json::Value>) -> Result<String, String> {
    let p = match from.to_ascii_lowercase().as_str() {
        "vba" | "access-vba" => parse_vba(source, entry)?,
        "js" | "javascript" | "kintone-js" => parse_js(source, entry)?,
        other => return Err(format!("unknown source language `{other}` (vba or kintone-js)")),
    };
    emit(&p, to, record)
}

const RUST_RT: &str = r#"// RKintone script_conv で変換 / converted by RKintone script_conv
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
enum V { N(f64), S(String), B(bool) }
type Rec = BTreeMap<String, V>;
fn vn(n: f64) -> V { V::N(n) }
fn vs(s: &str) -> V { V::S(s.to_string()) }
fn vb(b: bool) -> V { V::B(b) }
fn fmt(n: f64) -> String { if n.is_nan() { return "NaN".into() } if n.is_infinite() { return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() } } if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{}", n) } }
fn num(v: &V) -> f64 { match v { V::N(n) => *n, V::S(s) => { let t = s.trim(); if t.is_empty() { 0.0 } else { t.parse().unwrap_or(f64::NAN) } }, V::B(b) => if *b { 1.0 } else { 0.0 } } }
fn b_str_s(v: &V) -> String { match v { V::N(n) => fmt(*n), V::S(s) => s.clone(), V::B(b) => if *b { "true".into() } else { "false".into() } } }
fn truth(v: &V) -> bool { match v { V::N(n) => *n != 0.0 && !n.is_nan(), V::S(s) => !s.is_empty(), V::B(b) => *b } }
fn is_s(v: &V) -> bool { matches!(v, V::S(_)) }
fn add(a: &V, b: &V) -> V { if is_s(a) || is_s(b) { V::S(b_str_s(a) + &b_str_s(b)) } else { V::N(num(a) + num(b)) } }
fn cat(a: &V, b: &V) -> V { V::S(b_str_s(a) + &b_str_s(b)) }
fn sub(a: &V, b: &V) -> V { V::N(num(a) - num(b)) }
fn mul(a: &V, b: &V) -> V { V::N(num(a) * num(b)) }
fn div(a: &V, b: &V) -> V { V::N(num(a) / num(b)) }
fn rem(a: &V, b: &V) -> V { V::N(num(a) % num(b)) }
fn neg(a: &V) -> V { V::N(-num(a)) }
fn not_(a: &V) -> V { V::B(!truth(a)) }
fn and_(a: &V, b: &V) -> V { V::B(truth(a) && truth(b)) }
fn or_(a: &V, b: &V) -> V { V::B(truth(a) || truth(b)) }
fn order(a: &V, b: &V) -> std::cmp::Ordering { if is_s(a) && is_s(b) { b_str_s(a).cmp(&b_str_s(b)) } else { num(a).partial_cmp(&num(b)).unwrap_or(std::cmp::Ordering::Less) } }
fn eq(a: &V, b: &V) -> V { V::B(order(a, b).is_eq()) }
fn ne(a: &V, b: &V) -> V { V::B(!order(a, b).is_eq()) }
fn lt(a: &V, b: &V) -> V { V::B(order(a, b).is_lt()) }
fn le(a: &V, b: &V) -> V { V::B(order(a, b).is_le()) }
fn gt(a: &V, b: &V) -> V { V::B(order(a, b).is_gt()) }
fn ge(a: &V, b: &V) -> V { V::B(order(a, b).is_ge()) }
#[allow(dead_code)] fn b_len(a: &V) -> V { V::N(b_str_s(a).chars().count() as f64) }
#[allow(dead_code)] fn b_upper(a: &V) -> V { V::S(b_str_s(a).to_uppercase()) }
#[allow(dead_code)] fn b_lower(a: &V) -> V { V::S(b_str_s(a).to_lowercase()) }
#[allow(dead_code)] fn b_trim(a: &V) -> V { V::S(b_str_s(a).trim().to_string()) }
#[allow(dead_code)] fn b_str(a: &V) -> V { V::S(b_str_s(a)) }
#[allow(dead_code)] fn b_num(a: &V) -> V { V::N(num(a)) }
#[allow(dead_code)] fn b_floor(a: &V) -> V { V::N(num(a).floor()) }
#[allow(dead_code)] fn b_trunc(a: &V) -> V { V::N(num(a).trunc()) }
#[allow(dead_code)] fn b_abs(a: &V) -> V { V::N(num(a).abs()) }
#[allow(dead_code)] fn b_sqrt(a: &V) -> V { V::N(num(a).sqrt()) }
#[allow(dead_code)] fn chars(v: &V) -> Vec<char> { b_str_s(v).chars().collect() }
#[allow(dead_code)] fn bad_arg() -> ! { std::panic::panic_any("5|Invalid procedure call or argument".to_string()) }
#[allow(dead_code)] fn b_left(s: &V, n: &V) -> V { let c = chars(s); let n = num(n).trunc(); if !(n >= 0.0) { bad_arg() } let k = (n as usize).min(c.len()); V::S(c[..k].iter().collect()) }
#[allow(dead_code)] fn b_right(s: &V, n: &V) -> V { let c = chars(s); let n = num(n).trunc(); if !(n >= 0.0) { bad_arg() } let k = (n as usize).min(c.len()); V::S(c[c.len() - k..].iter().collect()) }
#[allow(dead_code)] fn b_mid1(s: &V, a: &V, l: &V) -> V { let c = chars(s); let a = num(a).trunc(); if !(a >= 1.0) { bad_arg() } let st = (a as usize - 1).min(c.len()); let l = num(l).trunc(); let en = if l < 0.0 { c.len() } else { (st + l as usize).min(c.len()) }; V::S(c[st..en].iter().collect()) }
#[allow(dead_code)] fn b_instr1(st: &V, s: &V, t: &V) -> V { let c = chars(s); let t = chars(t); let st = num(st).trunc(); if !(st >= 1.0) { bad_arg() } let st = st as usize - 1; if st > c.len() { return V::N(0.0) } if t.is_empty() { return V::N((st + 1) as f64) } let mut i = st; while i + t.len() <= c.len() { if c[i..i + t.len()] == t[..] { return V::N((i + 1) as f64) } i += 1; } V::N(0.0) }
#[allow(dead_code)] fn b_index0(s: &V, t: &V) -> V { V::N(num(&b_instr1(&V::N(1.0), s, t)) - 1.0) }
#[allow(dead_code)] fn b_replace_all(s: &V, a: &V, b: &V) -> V { let a = b_str_s(a); if a.is_empty() { return V::S(b_str_s(s)) } V::S(b_str_s(s).replace(&a, &b_str_s(b))) }
#[allow(dead_code)] fn b_replace1(s: &V, a: &V, b: &V) -> V { V::S(b_str_s(s).replacen(&b_str_s(a), &b_str_s(b), 1)) }
#[allow(dead_code)] fn b_slice(s: &V, a: &V, b: &V) -> V { let c = chars(s); let n = c.len() as f64; let f = |x: f64| { let x = if x.is_nan() { 0.0 } else { x.trunc() }; (if x < 0.0 { (n + x).max(0.0) } else { x.min(n) }) as usize }; let (st, en) = (f(num(a)), f(num(b))); if st >= en { return V::S(String::new()) } V::S(c[st..en].iter().collect()) }
#[allow(dead_code)] fn b_substring(s: &V, a: &V, b: &V) -> V { let c = chars(s); let n = c.len() as f64; let f = |x: f64| { (if x.is_nan() || x < 0.0 { 0.0 } else { x.trunc().min(n) }) as usize }; let (mut st, mut en) = (f(num(a)), f(num(b))); if st > en { std::mem::swap(&mut st, &mut en) } V::S(c[st..en].iter().collect()) }
#[allow(dead_code)] fn bad_type() -> ! { std::panic::panic_any("13|Type mismatch".to_string()) }
#[allow(dead_code)] fn iarg(v: &V) -> i64 { let x = num(v); if !x.is_finite() { bad_arg() } x.trunc() as i64 }
#[allow(dead_code)] fn d_from(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let mp = (m + 9) % 12; let doy = (153 * mp + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
#[allow(dead_code)] fn d_civil(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d) }
#[allow(dead_code)] fn d_ser(y: i64, m: i64, d: i64) -> i64 { let t = m - 1; d_from(y + t.div_euclid(12), t.rem_euclid(12) + 1, 1) + d - 1 }
#[allow(dead_code)] fn d_mdays(y: i64, m: i64) -> i64 { d_ser(y, m + 1, 1) - d_from(y, m, 1) }
#[allow(dead_code)] fn d_show(z: i64) -> V { let (y, m, d) = d_civil(z); V::S(format!("{y:04}-{m:02}-{d:02}")) }
#[allow(dead_code)] fn dt_split(v: &V) -> (String, i64) { let s = b_str_s(v).replace('T', " "); let mut it = s.split_whitespace(); let d = it.next().unwrap_or("").replace('/', "-"); let t = it.next().unwrap_or(""); if it.next().is_some() { bad_type() } (d, t_secs(t)) }
#[allow(dead_code)] fn t_secs(t: &str) -> i64 { if t.is_empty() { return 0 } let p: Vec<i64> = t.split(':').map(|x| x.parse::<i64>().unwrap_or_else(|_| bad_type())).collect(); if p.len() < 2 || p.len() > 3 || !(0..24).contains(&p[0]) || !(0..60).contains(&p[1]) || (p.len() == 3 && !(0..60).contains(&p[2])) { bad_type() } p[0] * 3600 + p[1] * 60 + if p.len() == 3 { p[2] } else { 0 } }
#[allow(dead_code)] fn d_parse(v: &V) -> i64 { let (s, _) = dt_split(v); let p: Vec<i64> = s.split('-').map(|x| x.parse::<i64>().unwrap_or_else(|_| bad_type())).collect(); if p.len() != 3 || p[1] < 1 || p[1] > 12 || p[2] < 1 || p[2] > d_mdays(p[0], p[1]) { bad_type() } d_from(p[0], p[1], p[2]) }
#[allow(dead_code)] fn b_date_ser(y: &V, m: &V, d: &V) -> V { d_show(d_ser(iarg(y), iarg(m), iarg(d))) }
#[allow(dead_code)] fn b_date_add(u: &V, n: &V, d: &V) -> V { let z = d_parse(d); let n = iarg(n); let k = match b_str_s(u).to_lowercase().as_str() { w @ ("h" | "n" | "s") => { let t = z * 86400 + dt_split(d).1 + n * match w { "h" => 3600, "n" => 60, _ => 1 }; return dt_show(t.div_euclid(86400), t.rem_euclid(86400)) } "d" | "y" | "w" => return d_show(z + n), "ww" => return d_show(z + 7 * n), "m" => 1, "q" => 3, "yyyy" => 12, _ => bad_arg() }; let (y, m, dd) = d_civil(z); let t = m - 1 + n * k; let (ny, nm) = (y + t.div_euclid(12), t.rem_euclid(12) + 1); d_show(d_from(ny, nm, dd.min(d_mdays(ny, nm)))) }
#[allow(dead_code)] fn b_date_diff(u: &V, a: &V, b: &V) -> V { let (za, zb) = (d_parse(a), d_parse(b)); let ((y1, m1, _), (y2, m2, _)) = (d_civil(za), d_civil(zb)); V::N(match b_str_s(u).to_lowercase().as_str() { "d" | "y" => zb - za, "m" => (y2 * 12 + m2) - (y1 * 12 + m1), "q" => (y2 * 4 + (m2 - 1) / 3) - (y1 * 4 + (m1 - 1) / 3), "yyyy" => y2 - y1, _ => bad_arg() } as f64) }
#[allow(dead_code)] fn b_date_part(k: &V, d: &V) -> V { let z = d_parse(d); let sec = dt_split(d).1; let (y, m, dd) = d_civil(z); V::N(match b_str_s(k).as_str() { "y" => y, "m" => m, "d" => dd, "h" => sec / 3600, "n" => sec / 60 % 60, "s" => sec % 60, _ => (z + 4).rem_euclid(7) } as f64) }
#[allow(dead_code)] fn b_date_fmt(d: &V, f: &V) -> V { let (y, m, dd) = d_civil(d_parse(d)); let sec = dt_split(d).1; let (h, n, s) = (sec / 3600, sec / 60 % 60, sec % 60); let f: Vec<char> = b_str_s(f).chars().collect(); let mut o = String::new(); let mut i = 0; let at = |i: usize, t: &str| f[i..].iter().take(t.len()).collect::<String>().to_lowercase() == t; while i < f.len() { if at(i, "ddd") || at(i, "mmm") { bad_arg() } if at(i, "yyyy") { o += &format!("{y:04}"); i += 4 } else if at(i, "yy") { o += &format!("{:02}", y.rem_euclid(100)); i += 2 } else if at(i, "mm") { o += &format!("{m:02}"); i += 2 } else if at(i, "m") { o += &m.to_string(); i += 1 } else if at(i, "dd") { o += &format!("{dd:02}"); i += 2 } else if at(i, "d") { o += &dd.to_string(); i += 1 } else if at(i, "hh") { o += &format!("{h:02}"); i += 2 } else if at(i, "h") { o += &h.to_string(); i += 1 } else if at(i, "nn") { o += &format!("{n:02}"); i += 2 } else if at(i, "n") { o += &n.to_string(); i += 1 } else if at(i, "ss") { o += &format!("{s:02}"); i += 2 } else if at(i, "s") { o += &s.to_string(); i += 1 } else { o.push(f[i]); i += 1 } } V::S(o) }
#[allow(dead_code)] fn dt_show(z: i64, s: i64) -> V { V::S(format!("{} {:02}:{:02}:{:02}", b_str_s(&d_show(z)), s / 3600, s / 60 % 60, s % 60)) }
#[allow(dead_code)] fn group3(s: &str) -> String { let b: Vec<char> = s.chars().collect(); let mut o = String::new(); for (i, ch) in b.iter().enumerate() { if i > 0 && (b.len() - i) % 3 == 0 { o.push(',') } o.push(*ch) } o }
#[allow(dead_code)] fn b_num_fmt(x: &V, f: &V) -> V { let c: Vec<char> = b_str_s(f).chars().collect(); let core = |ch: &char| matches!(*ch, '\x23' | '0' | '.' | ','); let (Some(a), Some(b)) = (c.iter().position(core), c.iter().rposition(core)) else { bad_arg() }; let pre: String = c[..a].iter().collect(); let suf: String = c[b + 1..].iter().collect(); let mut x = num(x); if x.is_nan() { bad_type() } if suf.contains('%') { x *= 100.0 } let (mut mz, mut req, mut nd, mut dot, mut comma) = (0usize, 0usize, 0usize, false, false); for ch in &c[a..=b] { match (*ch, dot) { ('.', _) => dot = true, ('0', true) => { req += 1; nd += 1 } ('#', true) => nd += 1, ('0', false) => mz += 1, (',', false) => comma = true, _ => {} } } let p = 10f64.powi(nd as i32); let rf = (x.abs() * p + 0.5 + 1e-9).floor(); if !(rf < 1e15) { bad_arg() } let (r, p) = (rf as i64, p as i64); let ii = r / p; let mut ff = if nd > 0 { format!("{:0w$}", r % p, w = nd) } else { String::new() }; while ff.len() > req && ff.ends_with('0') { ff.pop(); } let mut s = if ii == 0 && mz == 0 { String::new() } else { format!("{:0w$}", ii, w = mz) }; if comma { s = group3(&s) } if dot { s.push('.'); s += &ff; } if x < 0.0 && r != 0 { s.insert(0, '-') } V::S(pre + &s + &suf) }
#[allow(dead_code)] fn b_fixed(x: &V, n: &V) -> V { let d = iarg(n); if !(0..=20).contains(&d) { bad_arg() } let x = num(x); if x.is_nan() { bad_type() } let p = 10f64.powi(d as i32); let rf = (x.abs() * p + 0.5).floor(); if !(rf < 1e15) { bad_arg() } let (r, p) = (rf as i64, p as i64); let mut s = (r / p).to_string(); if d > 0 { s += &format!(".{:0w$}", r % p, w = d as usize) } if x < 0.0 && r != 0 { s.insert(0, '-') } V::S(s) }
#[allow(dead_code)] fn b_locale(x: &V) -> V { let s = b_str_s(&b_num_fmt(x, &V::S("\x23,\x23\x230.\x23\x23\x23".into()))); V::S(s.strip_suffix('.').map(|t| t.to_string()).unwrap_or(s)) }
#[allow(dead_code)] fn even(v: f64) -> f64 { let f = v.floor(); let d = v - f; if d > 0.5 { f + 1.0 } else if d < 0.5 { f } else if f % 2.0 == 0.0 { f } else { f + 1.0 } }
#[allow(dead_code)] fn b_round_even(x: &V, n: &V) -> V { let (x, d) = (num(x), iarg(n)); if !(0..=15).contains(&d) { bad_arg() } let p = 10f64.powi(d as i32); V::N(even(x * p) / p) }
#[allow(dead_code)] fn int_ops(a: &V, b: &V) -> (f64, f64) { let (a, b) = (even(num(a)), even(num(b))); if a.is_nan() || b.is_nan() { bad_type() } if b == 0.0 { std::panic::panic_any("11|Division by zero".to_string()) } (a, b) }
#[allow(dead_code)] fn b_vmod(a: &V, b: &V) -> V { let (a, b) = int_ops(a, b); V::N(a - b * (a / b).trunc()) }
#[allow(dead_code)] fn b_idiv(a: &V, b: &V) -> V { let (a, b) = int_ops(a, b); V::N((a / b).trunc()) }
#[allow(dead_code)] fn b_jround(x: &V) -> V { V::N((num(x) + 0.5).floor()) }
#[allow(dead_code)] fn scan_num(v: &V, int_only: bool) -> f64 { let s = b_str_s(v); let s = s.trim_start(); let b = s.as_bytes(); let dig = |i: usize| i < b.len() && b[i].is_ascii_digit(); let mut i = 0; if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1 } if !int_only && s[i..].starts_with("Infinity") { return if b[0] == b'-' { f64::NEG_INFINITY } else { f64::INFINITY } } let st = i; while dig(i) { i += 1 } let ip = i > st; if int_only { return if ip { s[..i].parse().unwrap_or(f64::NAN) } else { f64::NAN } } let mut fp = false; if i < b.len() && b[i] == b'.' { let mut j = i + 1; while dig(j) { j += 1 } fp = j > i + 1; if ip || fp { i = j } } if !(ip || fp) { return f64::NAN } if i < b.len() && (b[i] == b'e' || b[i] == b'E') { let mut j = i + 1; if j < b.len() && (b[j] == b'+' || b[j] == b'-') { j += 1 } let k0 = j; while dig(j) { j += 1 } if j > k0 { i = j } } s[..i].parse().unwrap_or(f64::NAN) }
#[allow(dead_code)] fn b_pint(v: &V) -> V { V::N(scan_num(v, true)) }
#[allow(dead_code)] fn b_pfloat(v: &V) -> V { V::N(scan_num(v, false)) }
#[allow(dead_code)] fn b_pow(a: &V, b: &V) -> V { V::N(num(a).powf(num(b))) }
#[allow(dead_code)] fn b_ceil(a: &V) -> V { V::N(num(a).ceil()) }
#[allow(dead_code)] fn b_max2(a: &V, b: &V) -> V { let (x, y) = (num(a), num(b)); V::N(if x.is_nan() || y.is_nan() { f64::NAN } else { x.max(y) }) }
#[allow(dead_code)] fn b_min2(a: &V, b: &V) -> V { let (x, y) = (num(a), num(b)); V::N(if x.is_nan() || y.is_nan() { f64::NAN } else { x.min(y) }) }
#[allow(dead_code)] fn b_sgn(a: &V) -> V { let x = num(a); if x.is_nan() { bad_type() } V::N(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }) }
#[allow(dead_code)] fn b_now() -> V { if let Ok(t) = std::env::var("RK_NOW") { let v = V::S(t); return dt_show(d_parse(&v), dt_split(&v).1) } let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) + 9 * 3600; dt_show(s.div_euclid(86400), s.rem_euclid(86400)) }
#[allow(dead_code)] fn b_today() -> V { if let Ok(t) = std::env::var("RK_TODAY") { return d_show(d_parse(&V::S(t))) } d_show(d_parse(&b_now())) }
fn rget(rec: &Rec, k: &str) -> V { rec.get(k).cloned().unwrap_or(V::S(String::new())) }
fn rset(rec: &mut Rec, k: &str, v: V) { rec.insert(k.to_string(), v); }
#[allow(dead_code)] fn idx(a: &[V], k: &V) -> usize { let n = num(k); if !(n >= 0.0) || n.fract() != 0.0 || n >= a.len() as f64 { panic!("9|Subscript out of range"); } n as usize }
#[allow(dead_code)] fn arr_new(n: &V, fill: &V) -> Vec<V> { vec![fill.clone(); num(n) as usize] }
#[allow(dead_code)] fn aget(a: &[V], k: &V) -> V { a[idx(a, k)].clone() }
#[allow(dead_code)] fn aset(a: &mut Vec<V>, k: &V, v: V) { let i = idx(a, k); a[i] = v; }
thread_local!(static TRY: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
#[allow(dead_code)] fn raise_(n: &V, d: &V) -> ! { std::panic::panic_any(format!("{}|{}", fmt(num(n)), b_str_s(d))) }
#[allow(dead_code)] fn err_msg(p: Box<dyn std::any::Any + Send>) -> String { p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default() }
#[allow(dead_code)] fn err_num(m: &str) -> V { V::N(m.split_once('|').and_then(|(n, _)| n.parse().ok()).unwrap_or(5.0)) }
#[allow(dead_code)] fn err_desc(m: &str) -> V { V::S(m.split_once('|').map(|(_, d)| d.to_string()).unwrap_or_else(|| m.to_string())) }
fn install_hook() { std::panic::set_hook(Box::new(|i| { if TRY.with(|t| t.get()) == 0 { let m = i.payload().downcast_ref::<String>().cloned().or_else(|| i.payload().downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); eprintln!("error: {m}"); } })); }
fn dump(rec: &Rec) { println!("--- record"); for (k, v) in rec { println!("{}={}", k, b_str_s(v)); } }
"#;

const PY_RT: &str = r#"# RKintone script_conv で変換 / converted by RKintone script_conv
import math
import sys

# 日本語を出せるように / make sure non-ASCII text can be printed
if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")


def fmt(n):
    if n != n:
        return "NaN"
    if n in (math.inf, -math.inf):
        return "Infinity" if n > 0 else "-Infinity"
    if n == n and n not in (math.inf, -math.inf) and n == int(n) and abs(n) < 1e15:
        return str(int(n))
    return repr(float(n))


def num(v):
    if isinstance(v, bool):
        return 1.0 if v else 0.0
    if isinstance(v, str):
        t = v.strip()
        if t == "":
            return 0.0
        try:
            return float(t)
        except ValueError:
            return math.nan
    return float(v)


def b_str_s(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return v
    return fmt(v)


def truth(v):
    if isinstance(v, bool):
        return v
    if isinstance(v, str):
        return v != ""
    return v != 0 and v == v


def add(a, b):
    if isinstance(a, str) or isinstance(b, str):
        return b_str_s(a) + b_str_s(b)
    return num(a) + num(b)


def cat(a, b): return b_str_s(a) + b_str_s(b)
def sub(a, b): return num(a) - num(b)
def mul(a, b): return num(a) * num(b)


def div(a, b):
    x, y = num(a), num(b)
    if y == 0:
        return math.nan if x == 0 or x != x else math.copysign(math.inf, x)
    return x / y


def rem(a, b):
    x, y = num(a), num(b)
    return math.nan if y == 0 else math.fmod(x, y)


def neg(a): return -num(a)
def not_(a): return not truth(a)
def and_(a, b): return truth(a) and truth(b)
def or_(a, b): return truth(a) or truth(b)


def order(a, b):
    if isinstance(a, str) and isinstance(b, str):
        return (a > b) - (a < b)
    x, y = num(a), num(b)
    return 0 if x == y else (1 if x > y else -1)


def eq(a, b): return order(a, b) == 0
def ne(a, b): return order(a, b) != 0
def lt(a, b): return order(a, b) < 0
def le(a, b): return order(a, b) <= 0
def gt(a, b): return order(a, b) > 0
def ge(a, b): return order(a, b) >= 0
def b_len(a): return float(len(b_str_s(a)))
def b_upper(a): return b_str_s(a).upper()
def b_lower(a): return b_str_s(a).lower()
def b_trim(a): return b_str_s(a).strip()
def b_str(a): return b_str_s(a)
def b_num(a): return num(a)
def b_floor(a): return float(math.floor(num(a)))
def b_trunc(a): return float(math.trunc(num(a)))
def b_abs(a): return abs(num(a))
def b_sqrt(a): return math.sqrt(num(a))
def bad_arg(): raise ValueError("5|Invalid procedure call or argument")


def b_left(s, n):
    n = num(n)
    if not n >= 0:
        bad_arg()
    return b_str_s(s)[:int(n)]


def b_right(s, n):
    n = num(n)
    if not n >= 0:
        bad_arg()
    s = b_str_s(s)
    k = min(int(n), len(s))
    return s[len(s) - k:]


def b_mid1(s, a, l):
    a, l, s = num(a), num(l), b_str_s(s)
    if not a >= 1:
        bad_arg()
    st = min(int(a) - 1, len(s))
    return s[st:] if l < 0 else s[st:st + int(l)]


def b_instr1(st, s, t):
    st, s, t = num(st), b_str_s(s), b_str_s(t)
    if not st >= 1:
        bad_arg()
    st = int(st) - 1
    if st > len(s):
        return 0.0
    if t == "":
        return float(st + 1)
    return float(s.find(t, st) + 1)


def b_index0(s, t): return b_instr1(1.0, s, t) - 1.0


def b_replace_all(s, a, b):
    a = b_str_s(a)
    return b_str_s(s) if a == "" else b_str_s(s).replace(a, b_str_s(b))


def b_replace1(s, a, b): return b_str_s(s).replace(b_str_s(a), b_str_s(b), 1)


def _cut(x, n, neg):
    x = num(x)
    if x != x:
        return 0
    x = math.trunc(x) if abs(x) < 1e300 else x
    if x < 0:
        return max(n + x, 0) if neg else 0
    return int(min(x, n))


def b_slice(s, a, b):
    s = b_str_s(s)
    st, en = int(_cut(a, len(s), True)), int(_cut(b, len(s), True))
    return s[st:en] if st < en else ""


def b_substring(s, a, b):
    s = b_str_s(s)
    st, en = int(_cut(a, len(s), False)), int(_cut(b, len(s), False))
    if st > en:
        st, en = en, st
    return s[st:en]

def bad_type(): raise ValueError("13|Type mismatch")


def iarg(v):
    x = num(v)
    if x != x or abs(x) == math.inf:
        bad_arg()
    return math.trunc(x)


def d_from(y, m, d):
    y = y - 1 if m <= 2 else y
    era = y // 400
    yoe = y - era * 400
    doy = (153 * ((m + 9) % 12) + 2) // 5 + d - 1
    return era * 146097 + yoe * 365 + yoe // 4 - yoe // 100 + doy - 719468


def d_civil(z):
    z += 719468
    era = z // 146097
    doe = z - era * 146097
    yoe = (doe - doe // 1460 + doe // 36524 - doe // 146096) // 365
    doy = doe - (365 * yoe + yoe // 4 - yoe // 100)
    mp = (5 * doy + 2) // 153
    d = doy - (153 * mp + 2) // 5 + 1
    m = mp + 3 if mp < 10 else mp - 9
    return yoe + era * 400 + (1 if m <= 2 else 0), m, d


def d_ser(y, m, d):
    t = m - 1
    return d_from(y + t // 12, t % 12 + 1, 1) + d - 1


def d_mdays(y, m): return d_ser(y, m + 1, 1) - d_from(y, m, 1)


def d_show(z):
    y, m, d = d_civil(z)
    return "%04d-%02d-%02d" % (y, m, d)


def d_parse(v):
    p = dt_split(v)[0].split("-")
    try:
        p = [int(x) for x in p]
    except ValueError:
        bad_type()
    if len(p) != 3 or not 1 <= p[1] <= 12 or not 1 <= p[2] <= d_mdays(p[0], p[1]):
        bad_type()
    return d_from(*p)


def b_date_ser(y, m, d): return d_show(d_ser(iarg(y), iarg(m), iarg(d)))


def b_date_add(u, n, d):
    z, n, u = d_parse(d), iarg(n), b_str_s(u).lower()
    if u in ("h", "n", "s"):
        t = z * 86400 + dt_split(d)[1] + n * {"h": 3600, "n": 60, "s": 1}[u]
        return dt_show(t // 86400, t % 86400)
    if u in ("d", "y", "w"):
        return d_show(z + n)
    if u == "ww":
        return d_show(z + 7 * n)
    k = {"m": 1, "q": 3, "yyyy": 12}.get(u) or bad_arg()
    y, m, dd = d_civil(z)
    t = m - 1 + n * k
    ny, nm = y + t // 12, t % 12 + 1
    return d_show(d_from(ny, nm, min(dd, d_mdays(ny, nm))))


def b_date_diff(u, a, b):
    za, zb, u = d_parse(a), d_parse(b), b_str_s(u).lower()
    (y1, m1, _), (y2, m2, _) = d_civil(za), d_civil(zb)
    if u in ("d", "y"):
        return float(zb - za)
    if u == "m":
        return float((y2 * 12 + m2) - (y1 * 12 + m1))
    if u == "q":
        return float((y2 * 4 + (m2 - 1) // 3) - (y1 * 4 + (m1 - 1) // 3))
    if u == "yyyy":
        return float(y2 - y1)
    bad_arg()


def dt_split(v):
    p = b_str_s(v).replace("T", " ").split()
    if len(p) > 2:
        bad_type()
    return (p[0] if p else "").replace("/", "-"), t_secs(p[1] if len(p) > 1 else "")


def t_secs(t):
    if t == "":
        return 0
    try:
        p = [int(x) for x in t.split(":")]
    except ValueError:
        bad_type()
    if not 2 <= len(p) <= 3 or not 0 <= p[0] < 24 or not 0 <= p[1] < 60 or (len(p) == 3 and not 0 <= p[2] < 60):
        bad_type()
    return p[0] * 3600 + p[1] * 60 + (p[2] if len(p) == 3 else 0)


def b_date_part(k, d):
    z, sec = d_parse(d), dt_split(d)[1]
    y, m, dd = d_civil(z)
    return float({"y": y, "m": m, "d": dd, "h": sec // 3600, "n": sec // 60 % 60, "s": sec % 60}.get(b_str_s(k), (z + 4) % 7))


def b_date_fmt(d, f):
    y, m, dd = d_civil(d_parse(d))
    sec = dt_split(d)[1]
    h, n, s = sec // 3600, sec // 60 % 60, sec % 60
    f, o, i = b_str_s(f), "", 0
    toks = (("yyyy", "%04d" % y), ("yy", "%02d" % (y % 100)), ("mm", "%02d" % m), ("m", str(m)), ("dd", "%02d" % dd), ("d", str(dd)),
            ("hh", "%02d" % h), ("h", str(h)), ("nn", "%02d" % n), ("n", str(n)), ("ss", "%02d" % s), ("s", str(s)))
    while i < len(f):
        at = f[i:].lower().startswith
        if at("ddd") or at("mmm"):
            bad_arg()
        for t, v in toks:
            if at(t):
                o, i = o + v, i + len(t)
                break
        else:
            o, i = o + f[i], i + 1
    return o


def dt_show(z, s): return "%s %02d:%02d:%02d" % (d_show(z), s // 3600, s // 60 % 60, s % 60)


def group3(s):
    o = ""
    for i, ch in enumerate(s):
        if i > 0 and (len(s) - i) % 3 == 0:
            o += ","
        o += ch
    return o


def b_num_fmt(x, f):
    c = b_str_s(f)
    idx = [i for i, ch in enumerate(c) if ch in "\x230.,"]
    if not idx:
        bad_arg()
    a, b = idx[0], idx[-1]
    pre, suf = c[:a], c[b + 1:]
    x = num(x)
    if x != x:
        bad_type()
    if "%" in suf:
        x *= 100.0
    mz = req = nd = 0
    dot = comma = False
    for ch in c[a:b + 1]:
        if ch == ".":
            dot = True
        elif dot:
            if ch == "0":
                req, nd = req + 1, nd + 1
            elif ch == "\x23":
                nd += 1
        elif ch == "0":
            mz += 1
        elif ch == ",":
            comma = True
    p = float(10 ** nd)
    rf = math.floor(abs(x) * p + 0.5 + 1e-9)
    if not rf < 1e15:
        bad_arg()
    r, p = int(rf), int(p)
    ii = r // p
    ff = str(r % p).rjust(nd, "0") if nd > 0 else ""
    while len(ff) > req and ff.endswith("0"):
        ff = ff[:-1]
    s = "" if ii == 0 and mz == 0 else str(ii).rjust(mz, "0")
    if comma:
        s = group3(s)
    if dot:
        s += "." + ff
    if x < 0 and r != 0:
        s = "-" + s
    return pre + s + suf


def _even(v):
    f = math.floor(v)
    d = v - f
    return f + 1.0 if d > 0.5 else (f if d < 0.5 else (f if f % 2 == 0 else f + 1.0))


def b_round_even(x, n):
    x, d = num(x), iarg(n)
    if not 0 <= d <= 15:
        bad_arg()
    p = 10.0 ** d
    return float(_even(x * p)) / p


def _int_ops(a, b):
    a, b = num(a), num(b)
    if a != a or b != b:
        bad_type()
    a, b = float(_even(a)), float(_even(b))
    if b == 0:
        raise ValueError("11|Division by zero")
    return a, b


def b_vmod(a, b):
    a, b = _int_ops(a, b)
    return a - b * math.trunc(a / b)


def b_idiv(a, b):
    a, b = _int_ops(a, b)
    return float(math.trunc(a / b))


def b_jround(x):
    x = num(x)
    return x if x != x or abs(x) == math.inf else float(math.floor(x + 0.5))


def _scan_num(v, int_only):
    s = b_str_s(v).lstrip()
    n = len(s)
    i = 1 if n and s[0] in "+-" else 0
    if not int_only and s[i:].startswith("Infinity"):
        return -math.inf if s[0] == "-" else math.inf
    st = i
    while i < n and s[i].isdigit() and s[i].isascii():
        i += 1
    ip = i > st
    if int_only:
        return float(int(s[:i])) if ip else math.nan
    fp = False
    if i < n and s[i] == ".":
        j = i + 1
        while j < n and s[j].isdigit() and s[j].isascii():
            j += 1
        fp = j > i + 1
        if ip or fp:
            i = j
    if not (ip or fp):
        return math.nan
    if i < n and s[i] in "eE":
        j = i + 1
        if j < n and s[j] in "+-":
            j += 1
        k0 = j
        while j < n and s[j].isdigit() and s[j].isascii():
            j += 1
        if j > k0:
            i = j
    return float(s[:i])


def b_pint(v): return _scan_num(v, True)
def b_pfloat(v): return _scan_num(v, False)



def b_pow(a, b):
    try:
        return float(math.pow(num(a), num(b)))
    except (ValueError, OverflowError):
        x, y = num(a), num(b)
        return math.inf if x > 1 and y > 0 else math.nan


def b_ceil(a): return float(math.ceil(num(a))) if num(a) == num(a) and abs(num(a)) != math.inf else num(a)


def b_max2(a, b):
    x, y = num(a), num(b)
    return math.nan if x != x or y != y else max(x, y)


def b_min2(a, b):
    x, y = num(a), num(b)
    return math.nan if x != x or y != y else min(x, y)


def b_sgn(a):
    x = num(a)
    if x != x:
        bad_type()
    return 1.0 if x > 0 else (-1.0 if x < 0 else 0.0)


def b_fixed(x, n):
    d, x = iarg(n), num(x)
    if not 0 <= d <= 20:
        bad_arg()
    if x != x:
        bad_type()
    p = 10 ** d
    rf = math.floor(abs(x) * float(p) + 0.5)
    if not rf < 1e15:
        bad_arg()
    r = int(rf)
    s = str(r // p) + ("." + str(r % p).rjust(d, "0") if d > 0 else "")
    return "-" + s if x < 0 and r != 0 else s


def b_locale(x):
    s = b_num_fmt(x, "\x23,\x23\x230.\x23\x23\x23")
    return s[:-1] if s.endswith(".") else s


def b_now():
    import os
    import time
    t = os.environ.get("RK_NOW")
    if t is not None:
        return dt_show(d_parse(t), dt_split(t)[1])
    s = int(time.time()) + 9 * 3600
    return dt_show(s // 86400, s % 86400)


def b_today():
    import os
    t = os.environ.get("RK_TODAY")
    if t is not None:
        return d_show(d_parse(t))
    return d_show(d_parse(b_now()))


def rget(rec, k): return rec.get(k, "")
def rset(rec, k, v): rec[k] = v


def idx(a, k):
    n = num(k)
    if not (n >= 0) or n != int(n) or n >= len(a):
        raise IndexError("9|Subscript out of range")
    return int(n)


def arr_new(n, fill): return [fill] * int(num(n))


def raise_(n, d): raise RuntimeError(fmt(num(n)) + "|" + b_str_s(d))


def err_num(m):
    head, sep, _ = m.partition("|")
    try:
        return float(head) if sep else 5.0
    except ValueError:
        return 5.0


def err_desc(m):
    _, sep, tail = m.partition("|")
    return tail if sep else m
def aget(a, k): return a[idx(a, k)]
def aset(a, k, v): a[idx(a, k)] = v


def dump(rec):
    print("--- record")
    for k in sorted(rec):
        print(k + "=" + b_str_s(rec[k]))
"#;

const MOJO_RT: &str = r#"# RKintone script_conv で変換 / converted by RKintone script_conv
from std.collections import Dict
from std.os import getenv
from std.python import Python


@fieldwise_init
struct V(Copyable, Movable, ImplicitlyCopyable):
    var k: Int  # 0 = 数 / number, 1 = 文字 / string, 2 = 真偽 / boolean
    var n: Float64
    var s: String


def vn(n: Float64) -> V:
    return V(0, n, String(""))


def vs(s: String) -> V:
    return V(1, 0.0, s)


def vb(b: Bool) -> V:
    return V(2, 1.0 if b else 0.0, String(""))


def fmt(n: Float64) -> String:
    if n != n:
        return "NaN"
    if n > 1e308:
        return "Infinity"
    if n < -1e308:
        return "-Infinity"
    if n == n and abs(n) < 1e15 and n == Float64(Int(n)):
        return String(Int(n))
    return String(n)


def num(v: V) -> Float64:
    if v.k != 1:
        return v.n
    var t = String(v.s.strip())
    if t == "":
        return 0.0
    try:
        return atof(t)
    except:
        return Float64.MAX * 0.0 / 0.0


def b_str_s(v: V) -> String:
    if v.k == 1:
        return v.s
    if v.k == 2:
        return String("true") if v.n != 0.0 else String("false")
    return fmt(v.n)


def truth(v: V) -> Bool:
    if v.k == 1:
        return v.s != ""
    return v.n != 0.0 and v.n == v.n


def add(a: V, b: V) -> V:
    if a.k == 1 or b.k == 1:
        return vs(b_str_s(a) + b_str_s(b))
    return vn(num(a) + num(b))


def cat(a: V, b: V) -> V:
    return vs(b_str_s(a) + b_str_s(b))


def sub(a: V, b: V) -> V:
    return vn(num(a) - num(b))


def mul(a: V, b: V) -> V:
    return vn(num(a) * num(b))


def div(a: V, b: V) -> V:
    return vn(num(a) / num(b))


def rem(a: V, b: V) -> V:
    var x = num(a)
    var y = num(b)
    return vn(x - y * Float64(Int(x / y)))


def neg(a: V) -> V:
    return vn(-num(a))


def not_(a: V) -> V:
    return vb(not truth(a))


def and_(a: V, b: V) -> V:
    return vb(truth(a) and truth(b))


def or_(a: V, b: V) -> V:
    return vb(truth(a) or truth(b))


def order(a: V, b: V) -> Int:
    if a.k == 1 and b.k == 1:
        if a.s == b.s:
            return 0
        return 1 if a.s > b.s else -1
    var x = num(a)
    var y = num(b)
    if x == y:
        return 0
    return 1 if x > y else -1


def eq(a: V, b: V) -> V:
    return vb(order(a, b) == 0)


def ne(a: V, b: V) -> V:
    return vb(order(a, b) != 0)


def lt(a: V, b: V) -> V:
    return vb(order(a, b) < 0)


def le(a: V, b: V) -> V:
    return vb(order(a, b) <= 0)


def gt(a: V, b: V) -> V:
    return vb(order(a, b) > 0)


def ge(a: V, b: V) -> V:
    return vb(order(a, b) >= 0)


def b_len(a: V) -> V:
    return vn(Float64(len(b_str_s(a).codepoints())))


def b_upper(a: V) -> V:
    return vs(b_str_s(a).upper())


def b_lower(a: V) -> V:
    return vs(b_str_s(a).lower())


def b_trim(a: V) -> V:
    return vs(String(b_str_s(a).strip()))


def b_str(a: V) -> V:
    return vs(b_str_s(a))


def b_num(a: V) -> V:
    return vn(num(a))


def b_floor(a: V) -> V:
    var x = num(a)
    var t = Float64(Int(x))
    return vn(t - 1.0 if t > x else t)


def b_trunc(a: V) -> V:
    return vn(Float64(Int(num(a))))


def b_abs(a: V) -> V:
    return vn(abs(num(a)))


def b_sqrt(a: V) -> V:
    var x = num(a)
    var g = x / 2.0 + 0.5
    for _ in range(60):
        g = (g + x / g) / 2.0
    return vn(g)


def chars(v: V) -> List[String]:
    var out = List[String]()
    var s = b_str_s(v)
    for c in s.codepoint_slices():
        out.append(String(c))
    return out^


def join(c: List[String], st: Int, en: Int) -> String:
    var out = String("")
    for i in range(st, en):
        out += c[i]
    return out


def bad_arg() raises:
    raise Error("5|Invalid procedure call or argument")


def b_left(s: V, n: V) raises -> V:
    var c = chars(s)
    var x = num(n)
    if not (x >= 0.0):
        bad_arg()
    return vs(join(c, 0, min(Int(x), len(c))))


def b_right(s: V, n: V) raises -> V:
    var c = chars(s)
    var x = num(n)
    if not (x >= 0.0):
        bad_arg()
    var k = min(Int(x), len(c))
    return vs(join(c, len(c) - k, len(c)))


def b_mid1(s: V, a: V, l: V) raises -> V:
    var c = chars(s)
    var x = num(a)
    if not (x >= 1.0):
        bad_arg()
    var st = min(Int(x) - 1, len(c))
    var ln = num(l)
    var en = len(c) if ln < 0.0 else min(st + Int(ln), len(c))
    return vs(join(c, st, en))


def b_instr1(st: V, s: V, t: V) raises -> V:
    var c = chars(s)
    var w = chars(t)
    var x = num(st)
    if not (x >= 1.0):
        bad_arg()
    var i = Int(x) - 1
    if i > len(c):
        return vn(0.0)
    if len(w) == 0:
        return vn(Float64(i + 1))
    while i + len(w) <= len(c):
        var ok = True
        for j in range(len(w)):
            if c[i + j] != w[j]:
                ok = False
                break
        if ok:
            return vn(Float64(i + 1))
        i += 1
    return vn(0.0)


def b_index0(s: V, t: V) raises -> V:
    return vn(num(b_instr1(vn(1.0), s, t)) - 1.0)


def rep_n(s: V, a: V, b: V, limit: Int) raises -> V:
    var c = chars(s)
    var w = chars(a)
    var r = b_str_s(b)
    var out = String("")
    var i = 0
    var done = 0
    if len(w) == 0:
        return vs(r + b_str_s(s)) if limit == 1 else s
    while i < len(c):
        if done < limit and i + len(w) <= len(c):
            var ok = True
            for j in range(len(w)):
                if c[i + j] != w[j]:
                    ok = False
                    break
            if ok:
                out += r
                i += len(w)
                done += 1
                continue
        out += c[i]
        i += 1
    return vs(out)


def b_replace_all(s: V, a: V, b: V) raises -> V:
    return rep_n(s, a, b, 1 << 60)


def b_replace1(s: V, a: V, b: V) raises -> V:
    return rep_n(s, a, b, 1)


def cut(x: Float64, n: Int, neg: Bool) -> Int:
    if x != x:
        return 0
    if x < 0.0:
        if not neg:
            return 0
        return max(n + Int(x), 0) if x > -1e15 else 0
    return n if x >= Float64(n) else Int(x)


def b_slice(s: V, a: V, b: V) raises -> V:
    var c = chars(s)
    var st = cut(num(a), len(c), True)
    var en = cut(num(b), len(c), True)
    if st >= en:
        return vs(String(""))
    return vs(join(c, st, en))


def b_substring(s: V, a: V, b: V) raises -> V:
    var c = chars(s)
    var st = cut(num(a), len(c), False)
    var en = cut(num(b), len(c), False)
    if st > en:
        var t = st
        st = en
        en = t
    return vs(join(c, st, en))

def bad_type() raises:
    raise Error("13|Type mismatch")


def iarg(v: V) raises -> Int:
    var x = num(v)
    if x != x or x > 1e300 or x < -1e300:
        bad_arg()
    return Int(x)


def d_from(y0: Int, m: Int, d: Int) -> Int:
    var y = y0 - 1 if m <= 2 else y0
    var era = y // 400
    var yoe = y - era * 400
    var doy = (153 * ((m + 9) % 12) + 2) // 5 + d - 1
    return era * 146097 + yoe * 365 + yoe // 4 - yoe // 100 + doy - 719468


def d_civil(z0: Int) -> Tuple[Int, Int, Int]:
    var z = z0 + 719468
    var era = z // 146097
    var doe = z - era * 146097
    var yoe = (doe - doe // 1460 + doe // 36524 - doe // 146096) // 365
    var doy = doe - (365 * yoe + yoe // 4 - yoe // 100)
    var mp = (5 * doy + 2) // 153
    var d = doy - (153 * mp + 2) // 5 + 1
    var m = mp + 3 if mp < 10 else mp - 9
    return (yoe + era * 400 + (1 if m <= 2 else 0), m, d)


def d_ser(y: Int, m: Int, d: Int) -> Int:
    var t = m - 1
    return d_from(y + t // 12, t % 12 + 1, 1) + d - 1


def d_mdays(y: Int, m: Int) -> Int:
    return d_ser(y, m + 1, 1) - d_from(y, m, 1)


def pad(n: Int, w: Int) -> String:
    var s = String(n)
    while s.byte_length() < w:
        s = "0" + s
    return s


def d_show(z: Int) -> V:
    var c = d_civil(z)
    return vs(pad(c[0], 4) + "-" + pad(c[1], 2) + "-" + pad(c[2], 2))


def d_parse(v: V) raises -> Int:
    var p = dt_date(v).split("-")
    if len(p) != 3:
        bad_type()
    var n = List[Int]()
    for x in p:
        try:
            n.append(atol(String(x)))
        except:
            bad_type()
    if n[1] < 1 or n[1] > 12 or n[2] < 1 or n[2] > d_mdays(n[0], n[1]):
        bad_type()
    return d_from(n[0], n[1], n[2])


def b_date_ser(y: V, m: V, d: V) raises -> V:
    return d_show(d_ser(iarg(y), iarg(m), iarg(d)))


def b_date_add(u: V, n0: V, d: V) raises -> V:
    var z = d_parse(d)
    var n = iarg(n0)
    var w = b_str_s(u).lower()
    if w == "h" or w == "n" or w == "s":
        var unit = 3600 if w == "h" else (60 if w == "n" else 1)
        var t = z * 86400 + dt_secs(d) + n * unit
        return dt_show(t // 86400, t % 86400)
    if w == "d" or w == "y" or w == "w":
        return d_show(z + n)
    if w == "ww":
        return d_show(z + 7 * n)
    var k = 0
    if w == "m":
        k = 1
    elif w == "q":
        k = 3
    elif w == "yyyy":
        k = 12
    else:
        bad_arg()
    var c = d_civil(z)
    var t = c[1] - 1 + n * k
    var ny = c[0] + t // 12
    var nm = t % 12 + 1
    return d_show(d_from(ny, nm, min(c[2], d_mdays(ny, nm))))


def b_date_diff(u: V, a: V, b: V) raises -> V:
    var za = d_parse(a)
    var zb = d_parse(b)
    var c1 = d_civil(za)
    var c2 = d_civil(zb)
    var w = b_str_s(u).lower()
    if w == "d" or w == "y":
        return vn(Float64(zb - za))
    if w == "m":
        return vn(Float64((c2[0] * 12 + c2[1]) - (c1[0] * 12 + c1[1])))
    if w == "q":
        return vn(Float64((c2[0] * 4 + (c2[1] - 1) // 3) - (c1[0] * 4 + (c1[1] - 1) // 3)))
    if w == "yyyy":
        return vn(Float64(c2[0] - c1[0]))
    bad_arg()
    return vn(0.0)


def dt_date(v: V) raises -> String:
    var p = String(b_str_s(v)).replace("T", " ").split()
    if len(p) > 2:
        bad_type()
    if len(p) == 0:
        return String("")
    return String(p[0]).replace("/", "-")


def dt_secs(v: V) raises -> Int:
    var p = String(b_str_s(v)).replace("T", " ").split()
    if len(p) < 2:
        return 0
    var q = String(p[1]).split(":")
    if len(q) < 2 or len(q) > 3:
        bad_type()
    var n = List[Int]()
    for x in q:
        try:
            n.append(atol(String(x)))
        except:
            bad_type()
    if len(n) == 2:
        n.append(0)
    if n[0] < 0 or n[0] > 23 or n[1] < 0 or n[1] > 59 or n[2] < 0 or n[2] > 59:
        bad_type()
    return n[0] * 3600 + n[1] * 60 + n[2]


def b_date_part(k: V, d: V) raises -> V:
    var z = d_parse(d)
    var sec = dt_secs(d)
    var c = d_civil(z)
    var w = b_str_s(k)
    if w == "y":
        return vn(Float64(c[0]))
    if w == "m":
        return vn(Float64(c[1]))
    if w == "d":
        return vn(Float64(c[2]))
    if w == "h":
        return vn(Float64(sec // 3600))
    if w == "n":
        return vn(Float64(sec // 60 % 60))
    if w == "s":
        return vn(Float64(sec % 60))
    return vn(Float64((z + 4) % 7))


def b_date_fmt(d: V, f0: V) raises -> V:
    var c = d_civil(d_parse(d))
    var sec = dt_secs(d)
    var f = chars(f0)
    var o = String("")
    var i = 0
    while i < len(f):
        var r = join(f, i, len(f)).lower()
        if r.startswith("ddd") or r.startswith("mmm"):
            bad_arg()
        if r.startswith("yyyy"):
            o += pad(c[0], 4)
            i += 4
        elif r.startswith("yy"):
            o += pad(c[0] % 100, 2)
            i += 2
        elif r.startswith("mm"):
            o += pad(c[1], 2)
            i += 2
        elif r.startswith("m"):
            o += String(c[1])
            i += 1
        elif r.startswith("dd"):
            o += pad(c[2], 2)
            i += 2
        elif r.startswith("d"):
            o += String(c[2])
            i += 1
        elif r.startswith("hh"):
            o += pad(sec // 3600, 2)
            i += 2
        elif r.startswith("h"):
            o += String(sec // 3600)
            i += 1
        elif r.startswith("nn"):
            o += pad(sec // 60 % 60, 2)
            i += 2
        elif r.startswith("n"):
            o += String(sec // 60 % 60)
            i += 1
        elif r.startswith("ss"):
            o += pad(sec % 60, 2)
            i += 2
        elif r.startswith("s"):
            o += String(sec % 60)
            i += 1
        else:
            o += f[i]
            i += 1
    return vs(o)


def dt_show(z: Int, s: Int) raises -> V:
    return vs(b_str_s(d_show(z)) + " " + pad(s // 3600, 2) + ":" + pad(s // 60 % 60, 2) + ":" + pad(s % 60, 2))


def group3(s: String) -> String:
    var c = chars(vs(s))
    var o = String("")
    var n = len(c)
    for i in range(n):
        if i > 0 and (n - i) % 3 == 0:
            o += ","
        o += c[i]
    return o


def b_num_fmt(x0: V, f: V) raises -> V:
    var c = chars(f)
    var a = -1
    var b = -1
    for i in range(len(c)):
        if c[i] == chr(35) or c[i] == "0" or c[i] == "." or c[i] == ",":
            if a < 0:
                a = i
            b = i
    if a < 0:
        bad_arg()
    var pre = join(c, 0, a)
    var suf = join(c, b + 1, len(c))
    var x = num(x0)
    if x != x:
        bad_type()
    if suf.find("%") >= 0:
        x *= 100.0
    var mz = 0
    var req = 0
    var nd = 0
    var dot = False
    var comma = False
    for i in range(a, b + 1):
        if c[i] == ".":
            dot = True
        elif dot:
            if c[i] == "0":
                req += 1
                nd += 1
            elif c[i] == chr(35):
                nd += 1
        elif c[i] == "0":
            mz += 1
        elif c[i] == ",":
            comma = True
    var p = 1
    for _ in range(nd):
        p *= 10
    var ax = x if x >= 0.0 else -x
    var rf = ax * Float64(p) + 0.5 + 1e-9
    if not (rf < 1e15):
        bad_arg()
    var r = Int(rf)
    var ii = r // p
    var ff = String("")
    if nd > 0:
        var fd = chars(vs(pad(r % p, nd)))
        var keep = len(fd)
        while keep > req and fd[keep - 1] == "0":
            keep -= 1
        ff = join(fd, 0, keep)
    var s = String("")
    if not (ii == 0 and mz == 0):
        s = pad(ii, mz)
    if comma:
        s = group3(s)
    if dot:
        s += "." + ff
    if x < 0.0 and r != 0:
        s = "-" + s
    return vs(pre + s + suf)


def even(v: Float64) -> Float64:
    var f = Float64(Int(v))
    if f > v:
        f -= 1.0
    var d = v - f
    if d > 0.5:
        return f + 1.0
    if d < 0.5:
        return f
    return f if Int(f) % 2 == 0 else f + 1.0


def b_round_even(x: V, n: V) raises -> V:
    var d = iarg(n)
    if d < 0 or d > 15:
        bad_arg()
    var p = 1.0
    for _ in range(d):
        p *= 10.0
    return vn(even(num(x) * p) / p)


def int_ops(a0: V, b0: V) raises -> Tuple[Float64, Float64]:
    var a = num(a0)
    var b = num(b0)
    if a != a or b != b:
        bad_type()
    a = even(a)
    b = even(b)
    if b == 0.0:
        raise Error("11|Division by zero")
    return (a, b)


def b_vmod(a: V, b: V) raises -> V:
    var t = int_ops(a, b)
    return vn(t[0] - t[1] * Float64(Int(t[0] / t[1])))


def b_idiv(a: V, b: V) raises -> V:
    var t = int_ops(a, b)
    return vn(Float64(Int(t[0] / t[1])))


def b_jround(x: V) raises -> V:
    var v = num(x)
    if v != v or v > 1e300 or v < -1e300:
        return vn(v)
    return b_floor(vn(v + 0.5))


def isdig(c: String) -> Bool:
    return c >= "0" and c <= "9" and c.byte_length() == 1


def scan_num(v: V, int_only: Bool) raises -> Float64:
    var c = chars(vs(String(b_str_s(v).lstrip())))
    var n = len(c)
    var i = 0
    if n > 0 and (c[0] == "+" or c[0] == "-"):
        i = 1
    if not int_only and join(c, i, n).startswith("Infinity"):
        return -1e308 * 10.0 if c[0] == "-" else 1e308 * 10.0
    var st = i
    while i < n and isdig(c[i]):
        i += 1
    var ip = i > st
    var nan = 0.0 / 0.0
    if int_only:
        if not ip:
            return nan
        return atof(join(c, 0, i))
    var fp = False
    if i < n and c[i] == ".":
        var j = i + 1
        while j < n and isdig(c[j]):
            j += 1
        fp = j > i + 1
        if ip or fp:
            i = j
    if not (ip or fp):
        return nan
    if i < n and (c[i] == "e" or c[i] == "E"):
        var j = i + 1
        if j < n and (c[j] == "+" or c[j] == "-"):
            j += 1
        var k0 = j
        while j < n and isdig(c[j]):
            j += 1
        if j > k0:
            i = j
    return atof(join(c, 0, i))


def b_pint(v: V) raises -> V:
    return vn(scan_num(v, True))


def b_pfloat(v: V) raises -> V:
    return vn(scan_num(v, False))



def b_pow(a: V, b: V) raises -> V:
    return vn(num(a) ** num(b))


def b_ceil(a: V) raises -> V:
    var x = num(a)
    if x != x or x > 1e15 or x < -1e15:
        return vn(x)
    var t = Float64(Int(x))
    return vn(t + 1.0 if t < x else t)


def b_max2(a: V, b: V) raises -> V:
    var x = num(a)
    var y = num(b)
    if x != x or y != y:
        return vn(x + y)
    return vn(x if x >= y else y)


def b_min2(a: V, b: V) raises -> V:
    var x = num(a)
    var y = num(b)
    if x != x or y != y:
        return vn(x + y)
    return vn(x if x <= y else y)


def b_sgn(a: V) raises -> V:
    var x = num(a)
    if x != x:
        bad_type()
    return vn(1.0 if x > 0.0 else (-1.0 if x < 0.0 else 0.0))


def b_fixed(x0: V, n: V) raises -> V:
    var d = iarg(n)
    if d < 0 or d > 20:
        bad_arg()
    var x = num(x0)
    if x != x:
        bad_type()
    var p = 1
    for _ in range(d):
        p *= 10
    var ax = x if x >= 0.0 else -x
    var rf = ax * Float64(p) + 0.5
    if not (rf < 1e15):
        bad_arg()
    var r = Int(rf)
    var s = String(r // p)
    if d > 0:
        s += "." + pad(r % p, d)
    if x < 0.0 and r != 0:
        s = "-" + s
    return vs(s)


def b_locale(x: V) raises -> V:
    var s = b_str_s(b_num_fmt(x, vs(String(chr(35)) + "," + chr(35) + chr(35) + "0." + chr(35) + chr(35) + chr(35))))
    if s.endswith("."):
        var c = chars(vs(s))
        return vs(join(c, 0, len(c) - 1))
    return vs(s)


def b_now() raises -> V:
    var t = getenv("RK_NOW", "")
    if t != "":
        return dt_show(d_parse(vs(t)), dt_secs(vs(t)))
    var s = Int(Float64(py=Python.import_module("time").time())) + 9 * 3600
    return dt_show(s // 86400, s % 86400)


def b_today() raises -> V:
    var t = getenv("RK_TODAY", "")
    if t != "":
        return d_show(d_parse(vs(t)))
    return d_show(d_parse(b_now()))


def rget(rec: Dict[String, V], k: String) raises -> V:
    if k in rec:
        return rec[k]
    return vs(String(""))


def rset(mut rec: Dict[String, V], k: String, v: V):
    rec[k] = v


def idx(a: List[V], k: V) raises -> Int:
    var n = num(k)
    if not (n >= 0.0) or n != Float64(Int(n)) or n >= Float64(len(a)):
        raise Error("9|Subscript out of range")
    return Int(n)


def arr_new(n: V, fill: V) -> List[V]:
    var out = List[V]()
    for _ in range(Int(num(n))):
        out.append(fill)
    return out^


def raise_(n: V, d: V) raises:
    raise Error(fmt(num(n)) + "|" + b_str_s(d))


def err_num(m: String) -> V:
    var parts = m.split("|")
    if len(parts) < 2:
        return vn(5.0)
    try:
        return vn(atof(String(parts[0])))
    except:
        return vn(5.0)


def err_desc(m: String) -> V:
    var k = m.find("|")
    if k < 0:
        return vs(m)
    var parts = m.split("|")
    var out = String(parts[1])
    for j in range(2, len(parts)):
        out += "|" + String(parts[j])
    return vs(out)


def aget(a: List[V], k: V) raises -> V:
    return a[idx(a, k)]


def aset(mut a: List[V], k: V, v: V) raises:
    a[idx(a, k)] = v


def dump(rec: Dict[String, V]) raises:
    print("--- record")
    var ks = List[String]()
    for k in rec.keys():
        ks.append(String(k))
    sort(ks)
    for i in range(len(ks)):
        print(ks[i] + "=" + b_str_s(rec[ks[i]]))
"#;
