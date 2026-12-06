//! kintone との相互変換。ファイル(フィールド定義の JSON、レコードの JSON か CSV)か、
//! アプリの URL と API トークンで取り込み・送り出しをする。
//! kintone 側の呼び出しは kintone の REST API(相手の規格)で、RKintone の API は Connect のままです。
//! Conversion from and to kintone, by files or by app URL and API token.
use crate::process::{Action, Process};
use crate::views::{View, STATUS};
use crate::store::{invalid, App, Data, Error, Field, FieldType, Store, Values};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

const MAX_RECORDS: usize = 10_000;
/// kintone が自動で作る項目は取り込まない
const SYSTEM: [&str; 9] = ["RECORD_NUMBER", "CREATOR", "CREATED_TIME", "MODIFIER", "UPDATED_TIME", "STATUS", "STATUS_ASSIGNEE", "CATEGORY", "__REVISION__"];

pub struct Imported {
    pub fields: Vec<Field>,
    pub records: Vec<Values>,
    pub warnings: Vec<String>,
    pub process: Option<Process>,
    /// `records` と同じ順の状態(無ければ空)
    pub statuses: Vec<String>,
    pub views: Vec<View>,
    /// (kintone の項目コード, RKintone の項目コード)
    codes: Vec<(String, String)>,
}

/// RKintone の項目コードに使える形にする(64バイトまで、重複しない)。
fn code(original: &str, used: &mut BTreeSet<String>) -> String {
    let mut base: String = original.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    if base.is_empty() || base.starts_with(|c: char| c.is_numeric()) {
        base.insert(0, '_');
    }
    for n in 1.. {
        let suffix = if n == 1 { String::new() } else { format!("_{n}") };
        let mut name = base.clone();
        while name.len() + suffix.len() > 64 {
            name.pop();
        }
        name.push_str(&suffix);
        if used.insert(name.clone()) {
            return name;
        }
    }
    unreachable!()
}

/// 式を語に分ける(名前・数・記号)。
fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while let Some(c) = rest.chars().next() {
        let name = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
        let n = if name(c) { rest.find(|c: char| !name(c)).unwrap_or(rest.len()) } else { c.len_utf8() };
        out.push(&rest[..n]);
        rest = rest[n..].trim_start();
    }
    out
}

/// kintone の式を RKintone の式にする。`ROUND(x, n)` `ROUNDUP` `ROUNDDOWN` と四則だけ。
fn formula_in(words: &[&str], at: &mut usize, names: &dyn Fn(&str) -> Option<String>, depth: u8) -> Option<String> {
    if depth > 20 {
        return None;
    }
    let mut out = String::new();
    while let Some(&w) = words.get(*at) {
        match w {
            "," | ")" => break,
            "+" | "-" | "*" | "/" => out.push_str(w),
            "(" => {
                *at += 1;
                let inner = formula_in(words, at, names, depth + 1)?;
                if words.get(*at) != Some(&")") {
                    return None;
                }
                out.push_str(&format!("({inner})"));
            }
            _ if words.get(*at + 1) == Some(&"(") => {
                let function = match w.to_ascii_uppercase().as_str() {
                    "ROUND" => "round",
                    "ROUNDUP" => "ceil",
                    "ROUNDDOWN" => "floor",
                    _ => return None,
                };
                *at += 2;
                let inner = formula_in(words, at, names, depth + 1)?;
                let mut digits = 0u32;
                if words.get(*at) == Some(&",") {
                    digits = words.get(*at + 1)?.parse().ok().filter(|d| *d <= 6)?;
                    *at += 2;
                }
                if words.get(*at) != Some(&")") {
                    return None;
                }
                if digits == 0 {
                    out.push_str(&format!("{function}({inner})"));
                } else {
                    let scale = 10u32.pow(digits);
                    out.push_str(&format!("({function}(({inner})*{scale})/{scale})"));
                }
            }
            _ if w.parse::<f64>().is_ok() => out.push_str(w),
            _ => out.push_str(&names(w)?),
        }
        *at += 1;
    }
    Some(out)
}

/// RKintone の式を kintone の式にする。丸めの関数には桁数 0 を付ける。
fn formula_out(expression: &str) -> String {
    let mut out = String::new();
    // 開いたかっこが丸めの関数のものか
    let mut open = Vec::new();
    let mut rounding = false;
    for w in words(expression) {
        let function = match w {
            "round" => Some("ROUND"),
            "ceil" => Some("ROUNDUP"),
            "floor" => Some("ROUNDDOWN"),
            _ => None,
        };
        match w {
            "(" => {
                open.push(std::mem::take(&mut rounding));
                out.push('(');
            }
            ")" => out.push_str(if open.pop() == Some(true) { ",0)" } else { ")" }),
            _ => {
                rounding = function.is_some();
                out.push_str(function.unwrap_or(w));
            }
        }
    }
    out
}

/// kintone の値を文字にする。人や組織は名前、複数の値は `,` でつなぐ。
fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => items.iter().map(text).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(","),
        Value::Object(o) => o.get("name").or_else(|| o.get("code")).map(text).unwrap_or_default(),
        _ => String::new(),
    }
}

/// フィールド定義(`{"properties": {...}}`)とレコード(kintone の形か、CSV の行)から作る。
pub fn convert(definition: &Value, records: &[Map<String, Value>]) -> Result<Imported, Error> {
    let properties = definition.get("properties").and_then(Value::as_object).ok_or_else(|| invalid("the field definition needs \"properties\""))?;
    let mut warnings = Vec::new();
    let mut used = BTreeSet::new();
    // (kintone の項目コード, 見出し, 定義, RKintone の項目)
    let mut mapped: Vec<(&str, &str, &Value, Field)> = Vec::new();
    for (original, property) in properties {
        let kind = property.get("type").and_then(Value::as_str).unwrap_or("");
        let label = property.get("label").and_then(Value::as_str).filter(|l| !l.is_empty()).unwrap_or(original);
        if SYSTEM.contains(&kind) {
            continue;
        }
        if matches!(kind, "SUBTABLE" | "REFERENCE_TABLE" | "GROUP" | "SPACER" | "HR" | "LABEL") {
            warnings.push(format!("{original}: {kind} は取り込みません"));
            continue;
        }
        let options = || {
            let mut list: Vec<(u64, String)> = property.get("options").and_then(Value::as_object).into_iter().flatten().map(|(name, o)| (o.get("index").map(text).and_then(|i| i.parse().ok()).unwrap_or(0), name.clone())).collect();
            list.sort();
            list.into_iter().map(|(_, name)| name).collect::<Vec<_>>()
        };
        let (kind_to, options) = match kind {
            "NUMBER" => (FieldType::Number, Vec::new()),
            "DATE" => (FieldType::Date, Vec::new()),
            "DROP_DOWN" | "RADIO_BUTTON" if !options().is_empty() => (FieldType::Choice, options()),
            "CALC" => (FieldType::Calc, vec![property.get("expression").map(text).unwrap_or_default()]),
            "FILE" => {
                warnings.push(format!("{original}: 添付ファイルの中身は取り込まず、ファイル名だけにします"));
                (FieldType::Text, Vec::new())
            }
            _ => (FieldType::Text, Vec::new()),
        };
        let required = property.get("required").and_then(Value::as_bool).unwrap_or(false) && kind_to != FieldType::Calc;
        let field = Field { code: code(original, &mut used), label: label.to_string(), kind: kind_to, required, options };
        mapped.push((original, label, property, field));
    }
    if mapped.is_empty() {
        return Err(invalid("no field can be imported"));
    }
    // 計算の式は、前にある数の項目だけで書けるときに計算項目にする。ほかは数の項目(値はそのまま)
    mapped.sort_by_key(|m| m.3.kind == FieldType::Calc);
    for i in 0..mapped.len() {
        if mapped[i].3.kind != FieldType::Calc {
            continue;
        }
        let names = |name: &str| mapped[..i].iter().find(|m| m.0 == name && matches!(m.3.kind, FieldType::Number | FieldType::Calc)).map(|m| m.3.code.clone());
        let source = mapped[i].3.options[0].clone();
        let list = words(&source);
        let mut at = 0;
        let translated = formula_in(&list, &mut at, &names, 0).filter(|f| at == list.len() && crate::calc::names(f).is_some());
        match translated {
            Some(f) => mapped[i].3.options = vec![f],
            None => {
                warnings.push(format!("{}: 式「{source}」は変換できないので、数の項目にします", mapped[i].0));
                mapped[i].3.kind = FieldType::Number;
                mapped[i].3.options = Vec::new();
            }
        }
    }
    if records.len() > MAX_RECORDS {
        return Err(invalid("at most 10000 records at a time"));
    }
    let mut converted = Vec::with_capacity(records.len());
    let mut statuses = Vec::with_capacity(records.len());
    // 状態の項目。API の形は型で分かり、CSV は項目名で探す
    let status_column = properties.iter().find(|(_, p)| p.get("type").and_then(Value::as_str) == Some("STATUS")).map(|(code, p)| (code.as_str(), p.get("label").and_then(Value::as_str).unwrap_or(code)));
    for (n, record) in records.iter().enumerate() {
        let mut values = Values::new();
        for (original, label, _, field) in &mapped {
            if field.kind == FieldType::Calc {
                continue;
            }
            let Some(raw) = record.get(*original).or_else(|| record.get(*label)) else { continue };
            // API の形は {"value": ...}、CSV は文字そのもの
            let value = text(raw.get("value").unwrap_or(raw));
            let value = if field.kind == FieldType::Date { value.replace('/', "-") } else { value };
            let value = if field.kind == FieldType::Number { value.replace(',', "") } else { value };
            if !value.is_empty() {
                values.insert(field.code.clone(), value);
            }
        }
        if values.is_empty() {
            warnings.push(format!("{} 件目: 対応する値が無いので飛ばしました", n + 1));
            continue;
        }
        converted.push(values);
        let status = record.values().find(|v| v.get("type").and_then(Value::as_str) == Some("STATUS")).or_else(|| status_column.and_then(|(code, label)| record.get(code).or_else(|| record.get(label))));
        statuses.push(status.map(|v| text(v.get("value").unwrap_or(v))).unwrap_or_default());
    }
    let mut codes: Vec<(String, String)> = mapped.iter().map(|m| (m.0.to_string(), m.3.code.clone())).collect();
    if let Some((code, _)) = status_column {
        codes.push((code.to_string(), STATUS.to_string()));
    }
    let mut fields: Vec<Field> = mapped.into_iter().map(|m| m.3).collect();
    // 値の無いレコードがある項目は、必須にしない
    for f in &mut fields {
        if f.required && converted.iter().any(|v| !v.contains_key(&f.code)) {
            f.required = false;
            warnings.push(format!("{}: 空の値があるので必須を外しました", f.code));
        }
    }
    // 選択肢に無い値がある場合は、文字の項目にする
    for f in &mut fields {
        if f.kind == FieldType::Choice && converted.iter().any(|v| v.get(&f.code).is_some_and(|x| !f.options.contains(x))) {
            f.kind = FieldType::Text;
            f.options = Vec::new();
            warnings.push(format!("{}: 選択肢に無い値があるので文字の項目にします", f.code));
        }
    }
    warnings.truncate(100);
    Ok(Imported { fields, records: converted, warnings, process: None, statuses, views: Vec::new(), codes })
}

impl Imported {
    /// kintone の一覧設定(`/k/v1/app/views.json` の応答)を足す。
    pub fn add_views(&mut self, settings: &Value) -> Result<(), Error> {
        let codes = &self.codes;
        let field = |original: &str| codes.iter().find(|c| c.0 == original).map(|c| c.1.clone());
        self.views = crate::kintone_views::import(settings, &field, &mut self.warnings)?;
        Ok(())
    }

    /// kintone のプロセス管理の設定(`/k/v1/app/status.json` の応答)を足す。
    /// 取り込めない部分は注意にする。
    pub fn add_process(&mut self, status: &Value) -> Result<(), Error> {
        if status.get("enable").and_then(Value::as_bool) == Some(false) {
            return Ok(());
        }
        let states = status.get("states").and_then(Value::as_object).ok_or_else(|| invalid("the process settings need \"states\""))?;
        let mut ordered: Vec<(u64, String)> = states.iter().map(|(name, s)| (s.get("index").map(text).and_then(|i| i.parse().ok()).unwrap_or(0), name.clone())).collect();
        ordered.sort();
        let mut actions: Vec<Action> = Vec::new();
        let mut skipped = false;
        for a in status.get("actions").and_then(Value::as_array).into_iter().flatten() {
            let part = |key: &str| a.get(key).map(text).unwrap_or_default();
            let action = Action { name: part("name"), from: part("from"), to: part("to"), by: Vec::new() };
            if !part("filterCond").is_empty() {
                self.warnings.push(format!("操作「{}」の実行条件は取り込みません", action.name));
            }
            if actions.iter().any(|b| b.name == action.name && b.from == action.from) {
                skipped = true;
                continue;
            }
            actions.push(action);
        }
        if skipped {
            self.warnings.push("同じ状態の同じ名前の操作は、最初のものだけにしました".into());
        }
        let process = Process { statuses: ordered.into_iter().map(|o| o.1).collect(), actions, locked: Vec::new() };
        match process.check() {
            Ok(()) => {
                self.warnings.push("プロセス管理の担当者は取り込みません。操作は書ける利用者なら誰でも実行できます".into());
                self.process = Some(process);
            }
            Err(e) => self.warnings.push(format!("プロセス管理は取り込めません: {}", e.message)),
        }
        Ok(())
    }
}

/// 保存した一覧があれば、kintone の一覧設定の形にする。状態の項目は kintone の既定の名前にする。
pub fn views(app: &App) -> Option<Value> {
    let fields: Vec<String> = app.fields.iter().map(|f| f.code.clone()).collect();
    (!app.views.is_empty()).then(|| crate::kintone_views::export(&app.views, &fields, "ステータス"))
}

/// RKintone の申請・承認の設定を、kintone のプロセス管理の形にする。
pub fn export_process(process: &Process) -> (Value, Vec<String>) {
    let states: Map<String, Value> = process.statuses.iter().enumerate().map(|(i, s)| (s.clone(), json!({ "name": s, "index": i.to_string() }))).collect();
    let actions: Vec<Value> = process.actions.iter().map(|a| json!({ "name": a.name, "from": a.from, "to": a.to })).collect();
    let mut warnings = vec!["レコードの今の状態と履歴は kintone へ移りません".to_string()];
    if process.actions.iter().any(|a| !a.by.is_empty()) {
        warnings.push("操作を実行できる利用者の指定は移りません。kintone で担当者を設定してください".into());
    }
    if !process.locked.is_empty() {
        warnings.push("編集を禁止する状態の指定は移りません".into());
    }
    (json!({ "enable": true, "states": states, "actions": actions }), warnings)
}

/// CSV(1行目は項目コードか項目名)を、項目名と値の組にする。
pub fn csv_records(text: &str) -> Result<Vec<Map<String, Value>>, Error> {
    Ok(crate::csv::records(text)?.into_iter().map(|row| row.into_iter().map(|(k, v)| (k, Value::String(v))).collect()).collect())
}

/// kintone のレコードの配列。
pub fn api_records(value: &Value) -> Result<Vec<Map<String, Value>>, Error> {
    let list = value.get("records").unwrap_or(value).as_array().ok_or_else(|| invalid("records must be an array"))?;
    list.iter().map(|r| r.as_object().cloned().ok_or_else(|| invalid("each record must be an object"))).collect()
}

/// RKintone のアプリを、kintone のフィールド定義とレコードにする。
pub fn export(app: &App) -> (Value, Vec<Value>, Vec<String>) {
    let mut properties = Map::new();
    let mut warnings = Vec::new();
    for f in &app.fields {
        let mut p = json!({ "code": f.code, "label": f.label, "required": f.required });
        p["type"] = match f.kind {
            FieldType::Text => "SINGLE_LINE_TEXT",
            FieldType::Number => "NUMBER",
            FieldType::Date => "DATE",
            FieldType::Choice => "DROP_DOWN",
            FieldType::Calc => "CALC",
            FieldType::Photo | FieldType::Video => {
                warnings.push(format!("{}: 写真・動画の中身は送りません(動画の URL は文字になります)", f.code));
                "SINGLE_LINE_TEXT"
            }
        }
        .into();
        if f.kind == FieldType::Choice {
            p["options"] = f.options.iter().enumerate().map(|(i, o)| (o.clone(), json!({ "label": o, "index": i.to_string() }))).collect::<Map<_, _>>().into();
        }
        if f.kind == FieldType::Calc {
            p["expression"] = formula_out(&f.options[0]).into();
        }
        properties.insert(f.code.clone(), p);
    }
    let records = app
        .records
        .values()
        .map(|r| {
            let mut out = Map::new();
            for f in app.fields.iter().filter(|f| f.kind != FieldType::Calc) {
                let Some(v) = r.values.get(&f.code) else { continue };
                let v = match f.kind {
                    FieldType::Photo => continue,
                    FieldType::Video => match v.split_once(':') {
                        Some(("youtube", id)) => format!("https://youtu.be/{id}"),
                        Some(("vimeo", id)) => format!("https://vimeo.com/{id}"),
                        Some(("niconico", id)) => format!("https://nico.ms/{id}"),
                        _ => continue,
                    },
                    _ => v.clone(),
                };
                out.insert(f.code.clone(), json!({ "value": v }));
            }
            Value::Object(out)
        })
        .collect();
    (json!({ "properties": properties }), records, warnings)
}

/// アプリの URL。送り先は kintone のドメインだけ(ほかの場所へは接続しない)。
#[derive(Debug, PartialEq)]
pub struct Target {
    pub base: String,
    pub app: u64,
}

pub fn parse_url(url: &str) -> Result<Target, Error> {
    let bad = || invalid("use a URL like https://example.cybozu.com/k/123/");
    let rest = url.trim().strip_prefix("https://").ok_or_else(bad)?;
    let (host, path) = rest.split_once('/').ok_or_else(bad)?;
    let known = [".cybozu.com", ".kintone.com", ".cybozu.cn"].iter().any(|d| host.strip_suffix(d).is_some_and(|sub| !sub.is_empty() && sub.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')));
    if !known {
        return Err(bad());
    }
    let parts: Vec<&str> = path.split(['/', '?', '#']).filter(|p| !p.is_empty()).collect();
    let (prefix, number) = match parts.as_slice() {
        ["k", "guest", space, app, ..] if space.parse::<u64>().is_ok() => (format!("/k/guest/{space}/v1"), app),
        ["k", app, ..] => ("/k/v1".to_string(), app),
        _ => return Err(bad()),
    };
    let app = number.parse().ok().filter(|a| *a > 0).ok_or_else(bad)?;
    Ok(Target { base: format!("https://{host}{prefix}"), app })
}

/// kintone への1回の呼び出し。`body` があれば POST、無ければ GET。試験では差し替える。
pub type Transport<'a> = dyn Fn(&str, &str, Option<&Value>) -> Result<Value, Error> + 'a;

fn failed(message: String) -> Error {
    Error { code: "unavailable", message }
}

/// 実際の通信。API トークンはヘッダーにだけ入れ、保存もログ出力もしない。
pub fn network(url: &str, token: &str, body: Option<&Value>) -> Result<Value, Error> {
    // 転送はたどらない(許した場所以外へ接続しないため)
    let agent: ureq::Agent = ureq::Agent::config_builder().max_redirects(0).http_status_as_error(false).timeout_global(Some(std::time::Duration::from_secs(30))).build().into();
    let sent = match body {
        Some(b) => agent.post(url).header("x-cybozu-api-token", token).header("content-type", "application/json").send(b.to_string()),
        None => agent.get(url).header("x-cybozu-api-token", token).call(),
    };
    let mut response = sent.map_err(|e| failed(format!("kintone に接続できません: {e}")))?;
    let status = response.status().as_u16();
    let text = response.body_mut().with_config().limit(16 * 1024 * 1024).read_to_string().map_err(|e| failed(format!("kintone の応答を読めません: {e}")))?;
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status != 200 {
        let message = value.get("message").and_then(Value::as_str).unwrap_or("");
        return Err(failed(format!("kintone が {status} を返しました {}", message.chars().take(200).collect::<String>())));
    }
    Ok(value)
}

fn check_token(token: &str) -> Result<(), Error> {
    if token.is_empty() || token.len() > 1000 || !token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b',') {
        return Err(invalid("the API token is required (letters and digits; several tokens separated by commas)"));
    }
    Ok(())
}

/// URL のアプリから、定義とレコード(最大1万件)を読む。
pub fn pull(url: &str, token: &str, call: &Transport) -> Result<(Value, Vec<Map<String, Value>>), Error> {
    let target = parse_url(url)?;
    check_token(token)?;
    let definition = call(&format!("{}/app/form/fields.json?app={}", target.base, target.app), token, None)?;
    let mut records = Vec::new();
    let mut last = 0u64;
    loop {
        // "$id > N order by $id asc limit 500" を URL にする
        let query = format!("%24id%20%3E%20{last}%20order%20by%20%24id%20asc%20limit%20500");
        let page = api_records(&call(&format!("{}/records.json?app={}&query={query}", target.base, target.app), token, None)?)?;
        let count = page.len();
        let next = page.last().and_then(|r| r.get("$id")).and_then(|v| v.get("value")).map(text).and_then(|v| v.parse::<u64>().ok());
        records.extend(page);
        if records.len() > MAX_RECORDS {
            return Err(invalid("this app has more than 10000 records; export files instead"));
        }
        match next {
            Some(n) if count == 500 && n > last => last = n,
            _ => return Ok((definition, records)),
        }
    }
}

/// URL のアプリへレコードを追加する(100件ずつ)。kintone 側には同じ項目コードが必要。
pub fn push(url: &str, token: &str, records: &[Value], call: &Transport) -> Result<usize, Error> {
    let target = parse_url(url)?;
    check_token(token)?;
    let mut sent = 0;
    for chunk in records.chunks(100) {
        call(&format!("{}/records.json", target.base), token, Some(&json!({ "app": target.app, "records": chunk }))).map_err(|e| Error { code: e.code, message: format!("{sent} 件を追加した後に失敗しました。{}", e.message) })?;
        sent += chunk.len();
    }
    Ok(sent)
}

impl Data {
    /// 変換した内容を新しいアプリにする。1件でも誤りがあれば何も変えない(`Store::write` が写しを捨てる)。
    pub fn add_imported(&mut self, name: String, imported: Imported) -> Result<Value, Error> {
        let app = self.create_app(name, imported.fields)?;
        let count = imported.records.len();
        let mut statuses = imported.statuses.into_iter();
        for (n, values) in imported.records.into_iter().enumerate() {
            let id = self.add_record(app, values).map_err(|e| Error { code: e.code, message: format!("{} 件目: {}", n + 1, e.message) })?.id;
            let status = statuses.next().unwrap_or_default();
            if imported.process.as_ref().is_some_and(|p| p.statuses.contains(&status)) {
                if let Some(r) = self.app_mut(app)?.records.get_mut(&id) {
                    r.status = status;
                }
            }
        }
        self.set_process(app, imported.process)?;
        self.set_views(app, imported.views)?;
        Ok(json!({ "app": app, "records": count, "warnings": imported.warnings }))
    }
}

impl Store {
    pub fn kintone_pull(&self, url: &str, token: &str, name: Option<String>, call: &Transport) -> Result<Value, Error> {
        // 通信の間はデータの鍵を持たない
        let (definition, records) = pull(url, token, call)?;
        let mut imported = convert(&definition, &records)?;
        // プロセス管理は、読めないトークンでもレコードの取り込みは続ける
        let target = parse_url(url)?;
        match call(&format!("{}/app/status.json?app={}", target.base, target.app), token, None) {
            Ok(status) if status.get("states").is_some_and(Value::is_object) => imported.add_process(&status)?,
            Ok(_) => {}
            Err(e) => imported.warnings.push(format!("プロセス管理の設定は読めませんでした: {}", e.message)),
        }
        match call(&format!("{}/app/views.json?app={}", target.base, target.app), token, None) {
            Ok(views) if views.get("views").is_some_and(Value::is_object) => imported.add_views(&views)?,
            Ok(_) => {}
            Err(e) => imported.warnings.push(format!("一覧の設定は読めませんでした: {}", e.message)),
        }
        let name = match name.filter(|n| !n.trim().is_empty()) {
            Some(n) => n,
            None => format!("kintone {}", parse_url(url)?.app),
        };
        self.write(|d| d.add_imported(name, imported))
    }

    pub fn kintone_push(&self, app: u64, url: &str, token: &str, call: &Transport) -> Result<Value, Error> {
        let (_, records, warnings) = self.read(|d| d.app(app).map(export))?;
        let sent = push(url, token, &records, call)?;
        Ok(json!({ "sent": sent, "warnings": warnings }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn definition() -> Value {
        json!({ "properties": {
            "品名": { "type": "SINGLE_LINE_TEXT", "label": "品名", "required": true },
            "単 価": { "type": "NUMBER", "label": "単価" },
            "数量": { "type": "NUMBER", "label": "数量" },
            "金額": { "type": "CALC", "label": "金額", "expression": "ROUND(単価x*数量, 0)" },
            "税込": { "type": "CALC", "label": "税込", "expression": "ROUNDDOWN(数量 * 1.1, 1)" },
            "区分": { "type": "DROP_DOWN", "label": "区分", "options": { "B": { "index": "1" }, "A": { "index": "0" } } },
            "担当": { "type": "USER_SELECT", "label": "担当" },
            "明細": { "type": "SUBTABLE", "label": "明細" },
            "作成者": { "type": "CREATOR", "label": "作成者" }
        } })
    }

    #[test]
    fn converts_both_ways() {
        let records = api_records(&json!({ "records": [{ "品名": { "value": "ねじ" }, "単 価": { "value": "10" }, "数量": { "value": "3" }, "区分": { "value": "B" }, "担当": { "value": [{ "code": "u", "name": "山田" }] } }] })).unwrap();
        let imported = convert(&definition(), &records).unwrap();
        let by = |c: &str| imported.fields.iter().find(|f| f.code == c).unwrap();
        assert_eq!(by("区分").options, ["A", "B"]);
        assert_eq!(by("単_価").kind, FieldType::Number);
        // 知らない項目を使う式は数の項目になる
        assert_eq!(by("金額").kind, FieldType::Number);
        assert_eq!(by("税込").options, ["(floor((数量*1.1)*10)/10)"]);
        assert_eq!(imported.records[0]["担当"], "山田");
        assert!(imported.warnings.iter().any(|w| w.starts_with("明細")));
        let mut data = Data::default();
        data.add_imported("x".into(), imported).unwrap();
        assert_eq!(data.apps[&1].records[&1].values["税込"], "3.3");
        let (definition, records, _) = export(&data.apps[&1]);
        assert_eq!(definition["properties"]["税込"]["expression"], "(ROUNDDOWN((数量*1.1)*10,0)/10)");
        assert!(records[0].get("税込").is_none());
        let again = convert(&definition, &api_records(&Value::Array(records)).unwrap()).unwrap();
        assert_eq!(again.records[0]["品名"], "ねじ");
        assert_eq!(formula_out("round(a/(b+1))*ceil((c))"), "ROUND(a/(b+1),0)*ROUNDUP((c),0)");
        assert_eq!(again.fields.iter().find(|f| f.code == "税込").unwrap().kind, FieldType::Calc);
        let rows = csv_records("品名,数量\nボルト,\"1,200\"\n").unwrap();
        assert_eq!(convert(&super::tests::definition(), &rows).unwrap().records[0]["数量"], "1200");
    }

    #[test]
    fn process_settings_move_both_ways() {
        let mut definition = definition();
        definition["properties"]["ステータス"] = json!({ "type": "STATUS", "label": "ステータス" });
        let records = api_records(&json!([{ "品名": { "value": "a" }, "ステータス": { "type": "STATUS", "value": "完了" } }])).unwrap();
        let mut imported = convert(&definition, &records).unwrap();
        let status = json!({ "enable": true, "states": { "完了": { "index": "1" }, "未処理": { "index": "0" } }, "actions": [
            { "name": "完了する", "from": "未処理", "to": "完了", "filterCond": "x > 1" },
            { "name": "完了する", "from": "未処理", "to": "完了" }
        ] });
        imported.add_process(&status).unwrap();
        let mut data = Data::default();
        data.add_imported("p".into(), imported).unwrap();
        let process = data.apps[&1].process.as_ref().unwrap();
        assert_eq!(process.statuses, ["未処理", "完了"]);
        assert_eq!(process.actions.len(), 1);
        assert_eq!(data.apps[&1].records[&1].status, "完了");
        let (out, _) = export_process(process);
        let mut again = convert(&definition, &csv_records("品名,ステータス\nb,未処理\n").unwrap()).unwrap();
        again.add_process(&out).unwrap();
        assert_eq!(again.process.as_ref(), Some(process));
        assert_eq!(again.statuses, ["未処理"]);
    }

    #[test]
    fn only_kintone_addresses() {
        assert_eq!(parse_url("https://abc.cybozu.com/k/12/show#x").unwrap(), Target { base: "https://abc.cybozu.com/k/v1".into(), app: 12 });
        assert_eq!(parse_url("https://abc.kintone.com/k/guest/3/7/").unwrap().base, "https://abc.kintone.com/k/guest/3/v1");
        for bad in ["http://abc.cybozu.com/k/1/", "https://cybozu.com/k/1/", "https://.cybozu.com/k/1/", "https://abc.cybozu.com.evil.example/k/1/", "https://abc.cybozu.com@evil.example/k/1/", "https://evil.example/.cybozu.com/k/1/", "https://127.0.0.1/k/1/", "https://abc.cybozu.com:81/k/1/", "https://abc.cybozu.com/k/0/", "https://abc.cybozu.com/x/1/"] {
            assert!(parse_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn pulls_in_pages_and_pushes_in_hundreds() {
        let calls = RefCell::new(Vec::new());
        let fake = |url: &str, token: &str, body: Option<&Value>| -> Result<Value, Error> {
            assert_eq!(token, "abc123");
            calls.borrow_mut().push(url.to_string());
            if url.contains("fields.json") {
                return Ok(definition());
            }
            if url.contains("views.json") {
                return Ok(json!({ "views": { "全件": { "type": "LIST", "filterCond": "" } } }));
            }
            if url.contains("status.json") {
                return Ok(json!({ "enable": false }));
            }
            if let Some(b) = body {
                assert!(b["records"].as_array().unwrap().len() <= 100);
                return Ok(json!({}));
            }
            let (from, count) = if url.contains("%3E%200%20") { (1, 500) } else { (501, 2) };
            Ok(json!({ "records": (from..from + count).map(|i| json!({ "$id": { "value": i.to_string() }, "品名": { "value": "a" } })).collect::<Vec<_>>() }))
        };
        let store = Store::memory();
        let made = store.kintone_pull("https://abc.cybozu.com/k/5/", "abc123", None, &fake).unwrap();
        assert_eq!(made["records"], 502);
        assert!(calls.borrow()[2].contains("%3E%20500%20"));
        calls.borrow_mut().clear();
        assert_eq!(store.kintone_push(1, "https://abc.cybozu.com/k/6/", "abc123", &fake).unwrap()["sent"], 502);
        assert_eq!(calls.borrow().len(), 6);
        assert!(store.kintone_push(1, "https://abc.cybozu.com/k/6/", "bad token\r\n", &fake).is_err());
    }
}
