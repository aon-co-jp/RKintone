//! CSV(RFC 4180 の形)の読み書き。1行目は項目コード。
use crate::store::{invalid, Error, FieldType, Values};
use crate::store::App;

/// 引用符・改行を含む値に対応して、行と列に分ける。空の行は飛ばす。
pub fn parse(text: &str) -> Result<Vec<Vec<String>>, Error> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let (mut quoted, mut was_quoted) = (false, false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c != '"' {
                cell.push(c);
            } else if chars.peek() == Some(&'"') {
                chars.next();
                cell.push('"');
            } else {
                quoted = false;
                if !matches!(chars.peek(), None | Some(',' | '\r' | '\n')) {
                    return Err(invalid("CSV: text after a closing quote"));
                }
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() && !was_quoted => (quoted, was_quoted) = (true, true),
            '"' => return Err(invalid("CSV: a quote inside an unquoted value")),
            ',' => {
                row.push(std::mem::take(&mut cell));
                was_quoted = false;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                if !row.is_empty() || !cell.is_empty() || was_quoted {
                    row.push(std::mem::take(&mut cell));
                    rows.push(std::mem::take(&mut row));
                }
                was_quoted = false;
            }
            c => cell.push(c),
        }
    }
    if quoted {
        return Err(invalid("CSV: a quote is not closed"));
    }
    if !row.is_empty() || !cell.is_empty() || was_quoted {
        row.push(cell);
        rows.push(row);
    }
    Ok(rows)
}

/// 1行目の項目コードに合わせて、各行を値の組にする。
pub fn records(text: &str) -> Result<Vec<Values>, Error> {
    let mut rows = parse(text)?.into_iter();
    let header = rows.next().ok_or_else(|| invalid("CSV: the header line is missing"))?;
    let unique: std::collections::BTreeSet<&String> = header.iter().collect();
    if unique.len() != header.len() {
        return Err(invalid("CSV: duplicate column in the header"));
    }
    rows.enumerate()
        .map(|(i, row)| {
            if row.len() != header.len() {
                return Err(invalid(format!("CSV row {}: {} columns, expected {}", i + 2, row.len(), header.len())));
            }
            Ok(header.iter().cloned().zip(row).collect())
        })
        .collect()
}

fn quote(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn export(app: &App) -> String {
    let mut out = app.fields.iter().map(|f| quote(&f.code)).collect::<Vec<_>>().join(",") + "\r\n";
    for record in app.records.values() {
        let row: Vec<String> = app
            .fields
            .iter()
            .map(|f| {
                let v = record.values.get(&f.code).map_or("", String::as_str);
                // 表計算ソフトで開いたときに式として実行されないようにする
                let formula = matches!(f.kind, FieldType::Text | FieldType::Choice) && v.starts_with(['=', '+', '-', '@', '\t', '\r']);
                if formula {
                    quote(&format!("'{v}"))
                } else {
                    quote(v)
                }
            })
            .collect();
        out.push_str(&row.join(","));
        out.push_str("\r\n");
    }
    out
}
