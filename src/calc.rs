//! 計算項目の式。数の項目の符号 `+ - * /`、かっこ、`round()` `floor()` `ceil()` だけを扱う。
//! Expressions of calculated fields.
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
enum Token<'a> {
    Number(f64),
    Name(&'a str),
    Op(char),
}

fn tokens(text: &str) -> Option<Vec<Token<'_>>> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while let Some(c) = rest.chars().next() {
        let length = if c.is_ascii_digit() {
            let n = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
            out.push(Token::Number(rest[..n].parse().ok()?));
            n
        } else if c.is_alphabetic() || c == '_' {
            let n = rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
            out.push(Token::Name(&rest[..n]));
            n
        } else if "+-*/()".contains(c) {
            out.push(Token::Op(c));
            1
        } else {
            return None;
        };
        rest = rest[length..].trim_start();
    }
    Some(out)
}

struct Parser<'a, 'v> {
    tokens: Vec<Token<'a>>,
    at: usize,
    value: &'v dyn Fn(&str) -> f64,
    depth: u8,
}

impl Parser<'_, '_> {
    fn eat(&mut self, op: char) -> bool {
        let found = self.tokens.get(self.at) == Some(&Token::Op(op));
        self.at += usize::from(found);
        found
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.eat('+') {
                v += self.product()?;
            } else if self.eat('-') {
                v -= self.product()?;
            } else {
                return Some(v);
            }
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut v = self.single()?;
        loop {
            if self.eat('*') {
                v *= self.single()?;
            } else if self.eat('/') {
                v /= self.single()?;
            } else {
                return Some(v);
            }
        }
    }

    fn single(&mut self) -> Option<f64> {
        self.depth = self.depth.checked_add(1).filter(|d| *d < 60)?;
        let v = if self.eat('-') {
            -self.single()?
        } else if self.eat('(') {
            let v = self.sum()?;
            self.eat(')').then_some(v)?
        } else {
            match self.tokens.get(self.at)? {
                Token::Number(n) => {
                    let n = *n;
                    self.at += 1;
                    n
                }
                Token::Name(name) => {
                    let name = *name;
                    self.at += 1;
                    if self.eat('(') {
                        let v = self.sum()?;
                        self.eat(')').then_some(())?;
                        match name {
                            "round" => v.round(),
                            "floor" => v.floor(),
                            "ceil" => v.ceil(),
                            _ => return None,
                        }
                    } else {
                        (self.value)(name)
                    }
                }
                Token::Op(_) => return None,
            }
        };
        self.depth -= 1;
        Some(v)
    }
}

fn run(text: &str, value: &dyn Fn(&str) -> f64) -> Option<f64> {
    if text.len() > 500 {
        return None;
    }
    let mut p = Parser { tokens: tokens(text)?, at: 0, value, depth: 0 };
    let v = p.sum()?;
    (p.at == p.tokens.len()).then_some(v)
}

/// 式が参照する項目の名前。式が読めなければ `None`。
pub fn names(text: &str) -> Option<Vec<&str>> {
    run(text, &|_| 1.0)?;
    let all = tokens(text)?;
    Some(all.windows(2).map(|w| (&w[0], Some(&w[1]))).chain(all.last().map(|t| (t, None))).filter_map(|(t, next)| match t {
        Token::Name(n) if next != Some(&Token::Op('(')) => Some(*n),
        _ => None,
    }).collect())
}

/// 空の項目は 0 とする。参照がすべて空のときや、0 で割ったときは値なし。
pub fn evaluate(text: &str, values: &BTreeMap<String, String>) -> Option<String> {
    let used = names(text)?;
    if !used.is_empty() && used.iter().all(|n| !values.contains_key(*n)) {
        return None;
    }
    let v = run(text, &|n| values.get(n).and_then(|v| v.parse().ok()).unwrap_or(0.0))?;
    let v = (v * 1e6).round() / 1e6;
    v.is_finite().then(|| if v == 0.0 { "0".to_string() } else { v.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions() {
        let values = BTreeMap::from([("単価".to_string(), "1200".to_string()), ("数量".to_string(), "3".to_string())]);
        let is = |e: &str, v: Option<&str>| assert_eq!(evaluate(e, &values).as_deref(), v, "{e}");
        is("単価*数量", Some("3600"));
        is("round(単価/7)", Some("171"));
        is("-(単価 - 200) / 数量", Some("-333.333333"));
        is("floor(1.9)+ceil(1.1)", Some("3"));
        is("単価/無い", None);
        is("無い+無い", None);
        is("単価+無い", Some("1200"));
        for bad in ["", "1+", "(1", "1)", "evil(1)", "1;2", "a b"] {
            assert_eq!(names(bad), None, "{bad}");
        }
        assert_eq!(names(&format!("{}1{}", "(".repeat(200), ")".repeat(200))), None);
    }
}
