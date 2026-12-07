//! Microsoft Access(.mdb / .accdb)の取り込み。表はアプリに、行はレコードになる。
//! 保存済みのクエリは SQL の文字、VBA は元のソースを返す(RKintone の中へは入れない)。
//! 読み取り専用で、元のファイルは変えない。純 Rust の `jetdb` を使い、外のプログラムは呼ばない。
use std::collections::BTreeSet;
use std::io::Cursor;

use jetdb::{query_to_sql, read_catalog, read_queries, read_table_def, read_table_rows, read_vba_project, ColumnType, ObjectType, PageReader, Value};
use serde_json::{json, Value as Json};

const MAX_TEXT: usize = 16 * 1024;
const MAX_ROWS: usize = 20_000;

pub struct Imported {
    /// `rkintone.Data/Import` に渡せるまとまり
    pub package: Json,
    pub notes: Vec<String>,
    /// (名前, SQL)
    pub queries: Vec<(String, String)>,
    /// (名前, ソース)
    pub vba: Vec<(String, String)>,
}

/// OLE の日付(1899-12-30 からの日数)を `YYYY-MM-DD` にする
fn ole_date(days: f64) -> Option<String> {
    if !days.is_finite() || !(-657_000.0..=2_958_465.0).contains(&days) {
        return None;
    }
    let z = days.floor() as i64 - 25_569 + 719_468; // 1970-01-01 を基準にした日数 + 0000-03-01 までのずれ
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (1..=9999).contains(&y).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

/// 項目のコード(英数字と `_`、数字で始めない)を、見出しから作る。重ならないようにする
fn code(label: &str, used: &mut BTreeSet<String>) -> String {
    let mut c: String = label.chars().map(|ch| if ch.is_alphanumeric() || ch == '_' { ch } else { '_' }).collect();
    if c.is_empty() || c.starts_with(|ch: char| ch.is_numeric()) {
        c.insert(0, 'f');
    }
    c.truncate(60);
    let base = c.clone();
    let mut n = 2;
    while !used.insert(c.clone()) {
        c = format!("{base}_{n}");
        n += 1;
    }
    c
}

fn text(v: &Value) -> Option<String> {
    Some(match v {
        Value::Null | Value::Binary(_) => return None,
        Value::Bool(b) => (if *b { "はい" } else { "いいえ" }).into(),
        Value::Byte(n) => n.to_string(),
        Value::Int(n) => n.to_string(),
        Value::Long(n) => n.to_string(),
        Value::BigInt(n) => n.to_string(),
        Value::Float(f) => f.to_string(),
        Value::Double(f) => f.to_string(),
        Value::Text(s) | Value::Money(s) | Value::Numeric(s) | Value::Guid(s) => s.clone(),
        Value::Timestamp(days) => ole_date(*days)?,
        Value::DateTimeExtended(s) => s.chars().take(10).collect(),
        _ => return None,
    })
}

pub fn read_access(bytes: Vec<u8>, password: Option<&str>) -> Result<Imported, String> {
    let mut reader = match password {
        Some(p) if !p.is_empty() => PageReader::open_reader_with_password(Cursor::new(bytes), Some(p)),
        _ => PageReader::open_reader(Cursor::new(bytes)),
    }
    .map_err(|e| format!("could not open the Access file: {e}"))?;
    let catalog = read_catalog(&mut reader).map_err(|e| format!("could not read the catalog: {e}"))?;
    let (mut apps, mut notes) = (Vec::new(), Vec::new());
    for entry in catalog.iter().filter(|e| e.object_type == ObjectType::Table && !e.is_system_or_hidden()) {
        let name = &entry.name;
        let def = match read_table_def(&mut reader, name, entry.table_page) {
            Ok(d) => d,
            Err(e) => {
                notes.push(format!("`{name}`: 表の定義を読めないので飛ばします / skipped, cannot read the definition ({e})"));
                continue;
            }
        };
        let rows = match read_table_rows(&mut reader, &def) {
            Ok(r) => r,
            Err(e) => {
                notes.push(format!("`{name}`: 行を読めないので飛ばします / skipped, cannot read the rows ({e})"));
                continue;
            }
        };
        if rows.skipped_rows > 0 {
            notes.push(format!("`{name}`: 読めなかった行が {} 件あります / {} rows could not be read", rows.skipped_rows, rows.skipped_rows));
        }
        let (mut fields, mut keep, mut used) = (Vec::new(), Vec::new(), BTreeSet::new());
        for (i, col) in def.columns.iter().enumerate() {
            let kind = match col.col_type {
                ColumnType::Boolean => "choice",
                ColumnType::Byte | ColumnType::Int | ColumnType::Long | ColumnType::BigInt | ColumnType::Float | ColumnType::Double | ColumnType::Money | ColumnType::Numeric => "number",
                ColumnType::Timestamp | ColumnType::DateTimeExtended => "date",
                ColumnType::Text | ColumnType::Memo | ColumnType::Guid => "text",
                other => {
                    notes.push(format!("`{name}`.`{}`({other:?})は移しません / skipped", col.name));
                    continue;
                }
            };
            if matches!(col.col_type, ColumnType::Timestamp) {
                notes.push(format!("`{name}`.`{}`: 日付だけを移し、時刻は捨てます / date only, the time is dropped", col.name));
            }
            let options = if kind == "choice" { json!(["はい", "いいえ"]) } else { json!([]) };
            fields.push(json!({ "code": code(&col.name, &mut used), "label": col.name, "type": kind, "required": false, "options": options }));
            keep.push(i);
        }
        if fields.is_empty() || fields.len() > 200 {
            notes.push(format!("`{name}`: 項目が 0 か 200 を超えるので飛ばします / skipped (0 or more than 200 columns)"));
            continue;
        }
        let codes: Vec<String> = fields.iter().map(|f| f["code"].as_str().unwrap_or_default().to_string()).collect();
        let mut records = Vec::new();
        let (mut cut, mut dropped) = (0usize, 0usize);
        for row in rows.rows.iter().take(MAX_ROWS) {
            let mut values = serde_json::Map::new();
            for (code, &i) in codes.iter().zip(&keep) {
                let Some(mut t) = row.get(i).and_then(text) else { continue };
                if t.chars().count() > MAX_TEXT {
                    t = t.chars().take(MAX_TEXT).collect();
                    cut += 1;
                }
                if !t.is_empty() {
                    values.insert(code.clone(), Json::String(t));
                }
            }
            records.push(Json::Object(values));
        }
        if rows.rows.len() > MAX_ROWS {
            dropped = rows.rows.len() - MAX_ROWS;
            notes.push(format!("`{name}`: 先頭の {MAX_ROWS} 行だけを移し、残り {dropped} 行は移しません / only the first {MAX_ROWS} rows were moved ({dropped} more were not)"));
        }
        if cut > 0 {
            notes.push(format!("`{name}`: 長すぎる文字 {cut} 件を切り詰めました / {cut} long texts were cut"));
        }
        notes.push(format!("`{name}` → アプリ({} 項目・{} 行)/ app with {} fields and {} rows", fields.len(), records.len(), fields.len(), records.len()));
        let _ = dropped;
        apps.push(json!({ "name": name, "fields": fields, "records": records }));
    }
    if apps.is_empty() {
        return Err("no usable table was found in the Access file".into());
    }
    let queries: Vec<(String, String)> = read_queries(&mut reader).map(|qs| qs.iter().map(|q| (q.name.clone(), query_to_sql(q))).collect()).unwrap_or_default();
    // 単純な SELECT は、そのアプリの保存済み一覧にする。ほかは SQL のまま報告するだけ。
    for (qname, sql) in &queries {
        match crate::access_query::to_view(qname, sql) {
            Ok((table, mut view)) => {
                let Some(app) = apps.iter_mut().find(|a| a["name"] == table.as_str()) else {
                    notes.push(format!("クエリ `{qname}`: 表 `{table}` を移していないので一覧にしません / table not imported, no view"));
                    continue;
                };
                let code_of = |label: &str| app["fields"].as_array().and_then(|f| f.iter().find(|x| x["label"] == label)).and_then(|x| x["code"].as_str()).map(String::from);
                let mut missing = None;
                for f in &mut view.filters {
                    match code_of(&f.field) {
                        Some(c) => f.field = c,
                        None => missing = Some(f.field.clone()),
                    }
                }
                if let Some(sort) = view.sort.take() {
                    match code_of(&sort) {
                        Some(c) => view.sort = Some(c),
                        None => missing = Some(sort),
                    }
                }
                if let Some(m) = missing {
                    notes.push(format!("クエリ `{qname}`: 項目 `{m}` を移していないので一覧にしません / column not imported, no view"));
                    continue;
                }
                let list = app.as_object_mut().and_then(|o| Some(o.entry("views").or_insert_with(|| json!([])))).and_then(|v| v.as_array_mut());
                if let Some(list) = list {
                    list.push(serde_json::to_value(&view).unwrap_or(Json::Null));
                    notes.push(format!("クエリ `{qname}` → `{table}` の一覧 / saved view"));
                }
            }
            Err(why) => notes.push(format!("クエリ `{qname}`: 一覧にしません({why})")),
        }
    }
    let vba = read_vba_project(&mut reader).map(|p| p.modules.into_iter().map(|m| (m.name, m.source)).collect()).unwrap_or_default();
    Ok(Imported { package: json!({ "format": "rkintone-package", "apps": apps }), notes, queries, vba })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ole_dates_become_calendar_dates() {
        assert_eq!(ole_date(25_569.0).as_deref(), Some("1970-01-01"));
        assert_eq!(ole_date(2.0).as_deref(), Some("1900-01-01"));
        assert_eq!(ole_date(46_000.5).as_deref(), Some("2025-12-09"));
        assert_eq!(ole_date(f64::NAN), None);
    }

    #[test]
    fn codes_are_valid_and_unique() {
        let mut used = BTreeSet::new();
        assert_eq!(code("顧客名", &mut used), "顧客名");
        assert_eq!(code("顧客名", &mut used), "顧客名_2");
        assert_eq!(code("1st value", &mut used), "f1st_value");
        assert_eq!(code("", &mut used), "f");
    }

    #[test]
    fn a_file_that_is_not_access_is_refused() {
        assert!(read_access(b"not an access file".to_vec(), None).is_err());
    }
}
