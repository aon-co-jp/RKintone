//! Access のクエリ(SQL の文字列)のうち、単純な「SELECT … FROM 表 WHERE … ORDER BY …」だけを
//! 保存済みの一覧(`views::View`)にする。結合・集計・サブクエリ・OR・関数は取り込まない(理由を返す)。
//! Turns only simple Access queries into saved views; anything else is refused with a reason.
use crate::views::{Filter, Op, View};

/// 変換した結果: (表の名前, 一覧)
pub type Converted = (String, View);

fn unquote(s: &str) -> String {
    let t = s.trim().trim_end_matches(';').trim();
    let t = t.trim_matches(|c| c == '[' || c == ']' || c == '`' || c == '"');
    t.to_string()
}

/// `a = 'x' AND b > 3` のような条件を分ける。AND だけを受け付ける。
fn conditions(text: &str) -> Result<Vec<(String, String, String)>, String> {
    let upper = text.to_uppercase();
    if upper.contains(" OR ") || text.contains('(') {
        return Err("OR または括弧を含む条件は取り込みません / OR or parentheses are not supported".into());
    }
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        let cut = rest.to_uppercase().find(" AND ");
        let (part, tail) = match cut {
            Some(i) => (&rest[..i], Some(&rest[i + 5..])),
            None => (rest, None),
        };
        out.push(one(part.trim())?);
        match tail {
            Some(t) => rest = t,
            None => return Ok(out),
        }
    }
}

fn one(part: &str) -> Result<(String, String, String), String> {
    let up = part.to_uppercase();
    if let Some(i) = up.find(" LIKE ") {
        return Ok((unquote(&part[..i]), "LIKE".into(), part[i + 6..].trim().to_string()));
    }
    for op in ["<>", ">=", "<=", "=", ">", "<"] {
        if let Some(i) = part.find(op) {
            return Ok((unquote(&part[..i]), op.into(), part[i + op.len()..].trim().to_string()));
        }
    }
    Err(format!("条件「{part}」を読めません / cannot read the condition"))
}

fn literal(raw: &str) -> String {
    let t = raw.trim();
    let t = t.trim_matches(|c| c == '\'' || c == '"' || c == '#');
    t.to_string()
}

/// 変換する。`sql` が単純な SELECT でなければ、取り込まない理由を返す。
pub fn to_view(name: &str, sql: &str) -> Result<Converted, String> {
    let flat = sql.split_whitespace().collect::<Vec<_>>().join(" ");
    let up = flat.to_uppercase();
    if !up.starts_with("SELECT ") {
        return Err("SELECT 以外は取り込みません / only SELECT is supported".into());
    }
    for word in [" JOIN ", " GROUP BY ", " HAVING ", " UNION ", "SELECT DISTINCT", " TOP "] {
        if up.contains(word) {
            return Err(format!("`{}` を含むクエリは取り込みません / queries with `{}` are not supported", word.trim(), word.trim()));
        }
    }
    let from = up.find(" FROM ").ok_or("FROM がありません / no FROM")?;
    let after = &flat[from + 6..];
    let after_up = after.to_uppercase();
    let (table_end, where_at, order_at) = (
        after_up.find(" WHERE ").or(after_up.find(" ORDER BY ")).unwrap_or(after.len()),
        after_up.find(" WHERE "),
        after_up.find(" ORDER BY "),
    );
    let table = unquote(&after[..table_end]);
    if table.is_empty() || table.contains(',') {
        return Err("表が 1 つでないクエリは取り込みません / only a single table is supported".into());
    }
    let mut filters = Vec::new();
    if let Some(w) = where_at {
        let end = order_at.filter(|&o| o > w).unwrap_or(after.len());
        for (field, op, value) in conditions(&after[w + 7..end])? {
            let (op, value) = match op.as_str() {
                "=" => (Op::Eq, literal(&value)),
                "<>" => (Op::Ne, literal(&value)),
                ">" => (Op::Gt, literal(&value)),
                ">=" => (Op::Ge, literal(&value)),
                "<" => (Op::Lt, literal(&value)),
                "<=" => (Op::Le, literal(&value)),
                _ => {
                    let v = literal(&value);
                    if v.starts_with('*') && v.ends_with('*') && v.len() > 1 && !v[1..v.len() - 1].contains(['*', '?']) {
                        (Op::Contains, v[1..v.len() - 1].to_string())
                    } else {
                        return Err("LIKE は「*語*」の形だけ取り込みます / only LIKE '*word*' is supported".into());
                    }
                }
            };
            filters.push(Filter { field, op, value });
        }
    }
    let (mut sort, mut desc) = (None, false);
    if let Some(o) = order_at {
        let spec = after[o + 10..].trim().trim_end_matches(';');
        if spec.contains(',') {
            return Err("並べ替えが複数あるクエリは取り込みません / only one ORDER BY column is supported".into());
        }
        let up = spec.to_uppercase();
        desc = up.ends_with(" DESC");
        let column = if desc { &spec[..spec.len() - 5] } else if up.ends_with(" ASC") { &spec[..spec.len() - 4] } else { spec };
        sort = Some(unquote(column));
    }
    Ok((table, View { name: name.to_string(), filters, sort, desc }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_simple_select_becomes_a_view() {
        let (table, v) = to_view("高い", "SELECT * FROM [商品] WHERE [価格] >= 1000 AND [名前] LIKE '*茶*' ORDER BY [価格] DESC;").unwrap();
        assert_eq!(table, "商品");
        assert_eq!(v.filters.len(), 2);
        assert_eq!(v.filters[0], Filter { field: "価格".into(), op: Op::Ge, value: "1000".into() });
        assert_eq!(v.filters[1], Filter { field: "名前".into(), op: Op::Contains, value: "茶".into() });
        assert_eq!((v.sort.as_deref(), v.desc), (Some("価格"), true));
    }

    #[test]
    fn unsupported_queries_are_refused_with_a_reason() {
        for sql in [
            "SELECT * FROM a INNER JOIN b ON a.x = b.x",
            "SELECT a, COUNT(*) FROM t GROUP BY a",
            "SELECT * FROM t WHERE a = 1 OR b = 2",
            "DELETE FROM t",
            "SELECT * FROM t WHERE n LIKE 'a*'",
            "SELECT * FROM t ORDER BY a, b",
        ] {
            assert!(to_view("q", sql).is_err(), "{sql}");
        }
    }
}
