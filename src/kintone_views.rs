//! kintone の一覧設定(`/k/v1/app/views.json`)と、保存した一覧の相互変換。
//! 条件は `and` でつないだ単純なものだけ。分からない条件を持つ一覧は、余分なレコードを出さないよう丸ごと取り込まない。
//! Conversion between kintone view settings and saved views.
use crate::store::{invalid, Error};
use crate::views::{Filter, Op, View, STATUS};
use serde_json::{json, Map, Value};

/// 条件の文を、語(引用符の中は1語で、先頭に `"` を残す)に分ける。
fn tokens(text: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '"' {
            let mut s = String::from("\"");
            loop {
                match chars.next()? {
                    '"' => break,
                    '\\' => s.push(chars.next()?),
                    x => s.push(x),
                }
            }
            out.push(s);
        } else if "(),".contains(c) {
            out.push(c.to_string());
        } else if "=!<>".contains(c) {
            let mut s = c.to_string();
            if chars.peek() == Some(&'=') {
                s.push('=');
                chars.next();
            }
            out.push(s);
        } else {
            let mut s = c.to_string();
            while let Some(x) = chars.peek().filter(|x| !x.is_whitespace() && !"\"(),=!<>".contains(**x)) {
                s.push(*x);
                chars.next();
            }
            out.push(s);
        }
    }
    Some(out)
}

/// `項目 演算子 値` を `and` でつないだ条件。ほかの書き方は `None`。
fn condition(text: &str, field: &dyn Fn(&str) -> Option<String>) -> Option<Vec<Filter>> {
    let words = tokens(text)?;
    let mut at = 0;
    let mut filters = Vec::new();
    let value = |w: &str| -> Option<String> {
        match w.strip_prefix('"') {
            Some(s) => Some(s.to_string()),
            None => w.parse::<f64>().is_ok().then(|| w.to_string()),
        }
    };
    while at < words.len() {
        if !filters.is_empty() {
            if !words[at].eq_ignore_ascii_case("and") {
                return None;
            }
            at += 1;
        }
        let code = field(words.get(at)?)?;
        let mut op = words.get(at + 1)?.to_ascii_lowercase();
        at += 2;
        if op == "not" {
            op = format!("not {}", words.get(at)?.to_ascii_lowercase());
            at += 1;
        }
        let op = match op.as_str() {
            "=" => Op::Eq,
            "!=" => Op::Ne,
            ">" => Op::Gt,
            ">=" => Op::Ge,
            "<" => Op::Lt,
            "<=" => Op::Le,
            "like" => Op::Contains,
            // 値が1つだけの in は、同じ・違うで書ける
            "in" | "not in" => {
                let list = words.get(at..at + 3)?;
                if list[0] != "(" || list[2] != ")" {
                    return None;
                }
                filters.push(Filter { field: code, op: if op == "in" { Op::Eq } else { Op::Ne }, value: value(&list[1])? });
                at += 3;
                continue;
            }
            _ => return None,
        };
        filters.push(Filter { field: code, op, value: value(words.get(at)?)? });
        at += 1;
    }
    Some(filters)
}

/// `{"views": {名前: {...}}}` を保存した一覧にする。`field` は kintone の項目コードを RKintone のものにする。
pub fn import(settings: &Value, field: &dyn Fn(&str) -> Option<String>, warnings: &mut Vec<String>) -> Result<Vec<View>, Error> {
    let views = settings.get("views").and_then(Value::as_object).ok_or_else(|| invalid("the view settings need \"views\""))?;
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let mut ordered: Vec<(u64, &String, &Value)> = views.iter().map(|(name, v)| (text(v, "index").parse().unwrap_or(0), name, v)).collect();
    ordered.sort_by_key(|o| (o.0, o.1));
    let mut out = Vec::new();
    for (_, name, v) in ordered {
        let kind = text(v, "type");
        if !kind.is_empty() && kind != "LIST" {
            warnings.push(format!("一覧「{name}」: {kind} の形式は取り込みません"));
            continue;
        }
        let Some(filters) = condition(&text(v, "filterCond"), field).filter(|f| f.len() <= 10) else {
            warnings.push(format!("一覧「{name}」: 絞り込みの条件を変換できないので取り込みません"));
            continue;
        };
        if name.len() > 64 || out.len() >= 30 {
            warnings.push(format!("一覧「{name}」: 名前が長すぎるか、一覧が30を超えるので取り込みません"));
            continue;
        }
        // 並べ替えは最初の1つ
        let sort = text(v, "sort");
        let mut parts = sort.split(',').next().unwrap_or("").split_whitespace();
        let by = parts.next();
        let desc = parts.next().is_some_and(|d| d.eq_ignore_ascii_case("desc"));
        let by_field = by.and_then(field);
        if sort.contains(',') || by.is_some_and(|b| b != "$id" && by_field.is_none()) {
            warnings.push(format!("一覧「{name}」: 並べ替えの一部は取り込みません"));
        }
        let desc = desc && by_field.is_some();
        out.push(View { name: name.clone(), filters, sort: by_field, desc });
    }
    Ok(out)
}

/// 保存した一覧を kintone の形にする。`status` は kintone の状態の項目コード。
pub fn export(views: &[View], fields: &[String], status: &str) -> Value {
    let code = |f: &str| if f == STATUS { status.to_string() } else { f.to_string() };
    let quote = |v: &str| format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""));
    let out: Map<String, Value> = views
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let conditions: Vec<String> = v
                .filters
                .iter()
                .map(|f| {
                    let (op, list) = match f.op {
                        // 状態は kintone では in で書く
                        Op::Eq if f.field == STATUS => ("in", true),
                        Op::Ne if f.field == STATUS => ("not in", true),
                        Op::Eq => ("=", false),
                        Op::Ne => ("!=", false),
                        Op::Contains => ("like", false),
                        Op::Gt => (">", false),
                        Op::Ge => (">=", false),
                        Op::Lt => ("<", false),
                        Op::Le => ("<=", false),
                    };
                    let value = if list { format!("({})", quote(&f.value)) } else { quote(&f.value) };
                    format!("{} {op} {value}", code(&f.field))
                })
                .collect();
            let sort = v.sort.as_ref().map_or(String::new(), |s| format!("{} {}", code(s), if v.desc { "desc" } else { "asc" }));
            (v.name.clone(), json!({ "index": i.to_string(), "type": "LIST", "name": v.name, "fields": fields, "filterCond": conditions.join(" and "), "sort": sort }))
        })
        .collect();
    json!({ "views": out })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_conditions_move_both_ways() {
        let field = |c: &str| match c {
            "金額" | "件名" => Some(c.to_string()),
            "ステータス" => Some(STATUS.to_string()),
            _ => None,
        };
        let settings = json!({ "views": {
            "高額": { "index": "1", "type": "LIST", "filterCond": "金額 >= \"1000\" and 件名 like \"a\\\"b\" and ステータス not in (\"完了\")", "sort": "金額 desc" },
            "全部": { "index": "0", "type": "LIST", "filterCond": "", "sort": "$id asc" },
            "または": { "index": "2", "type": "LIST", "filterCond": "金額 > 1 or 金額 < 0" },
            "知らない": { "index": "3", "type": "LIST", "filterCond": "作成者 in (LOGINUSER())" },
            "予定": { "index": "4", "type": "CALENDAR" }
        } });
        let mut warnings = Vec::new();
        let views = import(&settings, &field, &mut warnings).unwrap();
        assert_eq!(views.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["全部", "高額"]);
        assert_eq!(views[1].filters[1].value, "a\"b");
        assert_eq!(views[1].filters[2], Filter { field: STATUS.into(), op: Op::Ne, value: "完了".into() });
        assert!(views[1].desc && views[0].sort.is_none());
        assert_eq!(warnings.len(), 3);
        let again = import(&export(&views, &["件名".into()], "ステータス"), &field, &mut warnings).unwrap();
        assert_eq!(again, views);
    }
}
