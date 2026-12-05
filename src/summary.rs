//! レコードの集計。数と計算の項目の合計・平均・最小・最大を、全体と、選んだ項目ごとに出す。
//! Totals of number and calculated fields, overall and per value of a chosen field.
use crate::store::{invalid, App, Error, FieldType, Record};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

const MAX_GROUPS: usize = 500;

/// `group` は文字・選択・日付の項目。日付は月(`YYYY-MM`)でまとめる。
pub fn summarize(app: &App, group: Option<&str>) -> Result<Value, Error> {
    let numbers: Vec<&str> = app.fields.iter().filter(|f| matches!(f.kind, FieldType::Number | FieldType::Calc)).map(|f| f.code.as_str()).collect();
    let group = match group {
        None => None,
        Some(code) => match app.fields.iter().find(|f| f.code == code) {
            Some(f) if matches!(f.kind, FieldType::Text | FieldType::Choice | FieldType::Date) => Some(f),
            Some(_) => return Err(invalid("group by a text, choice or date field")),
            None => return Err(invalid(format!("unknown field: {code}"))),
        },
    };
    let mut groups: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    if let Some(field) = group {
        for r in app.records.values() {
            let value = r.values.get(&field.code).map_or("", String::as_str);
            let key = if field.kind == FieldType::Date { value.get(..7).unwrap_or(value) } else { value };
            groups.entry(key).or_default().push(r);
            if groups.len() > MAX_GROUPS {
                return Err(invalid(format!("more than {MAX_GROUPS} groups; choose another field")));
            }
        }
    }
    let groups: Vec<Value> = groups.into_iter().map(|(key, rows)| json!({ "key": key, "count": rows.len(), "totals": totals(&numbers, &rows) })).collect();
    let all: Vec<&Record> = app.records.values().collect();
    Ok(json!({ "fields": numbers, "count": all.len(), "totals": totals(&numbers, &all), "groups": groups }))
}

/// 値の入っていない項目は結果に含めない。
fn totals(numbers: &[&str], rows: &[&Record]) -> Map<String, Value> {
    let mut out = Map::new();
    for code in numbers {
        let values: Vec<f64> = rows.iter().filter_map(|r| r.values.get(*code)?.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
        if values.is_empty() {
            continue;
        }
        let sum: f64 = values.iter().sum();
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        out.insert(code.to_string(), json!({ "count": values.len(), "sum": tidy(sum), "average": tidy(sum / values.len() as f64), "min": tidy(min), "max": tidy(max) }));
    }
    out
}

/// 0.1 + 0.2 のような端数を丸める。
fn tidy(v: f64) -> f64 {
    let scaled = v * 1e10;
    if scaled.abs() < 9e15 { scaled.round() / 1e10 } else { v }
}
