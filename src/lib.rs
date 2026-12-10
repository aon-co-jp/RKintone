//! RKintone: Rust 製の自前運用できる業務アプリ用データベース。API は Connect(JSON)で、REST はありません。
//! RKintone: a self-hosted business-app database in Rust. The API is Connect (JSON); there is no REST.
pub mod access;
pub mod access_import;
pub mod access_query;
pub mod apps;
pub mod calc;
pub mod csv;
pub mod database;
pub mod generate;
pub mod kintone;
pub mod kintone_views;
pub mod media;
pub mod package;
pub mod process;
pub mod script_conv;
pub mod script_run;
pub mod sheet;
pub mod site;
pub mod store;
pub mod summary;
pub mod template;
pub mod views;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use store::{invalid, Error, Field, Store, Values};

const BODY_LIMIT: usize = 64 * 1024;
/// まとめての読み込みだけは大きい本文を受け付ける。
const IMPORT_LIMIT: usize = 4 * 1024 * 1024;
/// Access のファイル(base64 にした本文)の大きさの上限
const ACCESS_LIMIT: usize = 48 * 1024 * 1024;

pub struct Config {
    pub store: Store,
    /// 設定されていれば、API の呼び出しに `authorization: Bearer <token>` が必要。
    pub token: Option<String>,
    /// 読むだけのトークン。`token` と一緒に設定したときだけ使う。
    pub read_token: Option<String>,
    /// 利用者ごとのトークンと権限
    pub users: Vec<access::User>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateApp {
    name: String,
    fields: Vec<Field>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppId {
    app: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordId {
    app: u64,
    id: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddRecord {
    app: u64,
    values: Values,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateRecord {
    app: u64,
    id: u64,
    revision: u64,
    values: Values,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetProcess {
    app: u64,
    #[serde(default)]
    process: Option<process::Process>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetViews {
    app: u64,
    views: Vec<views::View>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CommentRecord {
    app: u64,
    id: u64,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActRecord {
    app: u64,
    id: u64,
    revision: u64,
    action: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateSheet {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NameSheet {
    sheet: u64,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorSheet {
    sheet: u64,
    #[serde(default)]
    color: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutSheet {
    sheet: u64,
    layout: sheet::Layout,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MoveSheet {
    sheet: u64,
    to: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UseTemplate {
    template: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UseAppTemplate {
    template: String,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TemplateId {
    id: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExportData {
    #[serde(default)]
    app: Option<u64>,
    #[serde(default)]
    sheet: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportData {
    package: package::Package,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SheetId {
    sheet: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateSheet {
    sheet: u64,
    revision: u64,
    cells: std::collections::BTreeMap<String, Option<sheet::Cell>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateMedia {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    size: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppendMedia {
    media: u64,
    offset: u64,
    data: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadMedia {
    media: u64,
    #[serde(default)]
    offset: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MediaId {
    media: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KintoneImport {
    name: String,
    definition: Value,
    #[serde(default)]
    records: Option<Value>,
    #[serde(default)]
    csv: Option<String>,
    #[serde(default)]
    status: Option<Value>,
    #[serde(default)]
    views: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KintonePull {
    url: String,
    token: String,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KintonePush {
    app: u64,
    url: String,
    token: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportRecords {
    app: u64,
    csv: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SummaryRecords {
    app: u64,
    #[serde(default)]
    group: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteId {
    site: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateSite {
    name: String,
    content: site::Content,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportAccess {
    data_base64: String,
    #[serde(default)]
    password: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RenameDatabase {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClearDatabase {
    confirm: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveSite {
    site: u64,
    revision: u64,
    name: String,
    content: site::Content,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListRecords {
    app: u64,
    /// この項目に `equals` と同じ値を持つレコードだけ返す。
    #[serde(default)]
    field: Option<String>,
    #[serde(default)]
    equals: Option<String>,
    /// 保存した一覧の名前。条件で絞り、並べ替える
    #[serde(default)]
    view: Option<String>,
    #[serde(default)]
    offset: usize,
    #[serde(default)]
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct ConvertScript {
    from: String,
    to: String,
    source: String,
    #[serde(default)]
    entry: Option<String>,
    #[serde(default)]
    record: Option<serde_json::Map<String, Value>>,
}

#[derive(Deserialize)]
struct RunScript {
    lang: String,
    code: String,
    #[serde(default)]
    record: Option<Value>,
    #[serde(default)]
    timeout_ms: Option<u64>,
    #[serde(default)]
    memory_mb: Option<u64>,
    #[serde(default)]
    allow_files: bool,
    #[serde(default)]
    allow_network: bool,
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, Error> {
    parse_up_to(body, IMPORT_LIMIT)
}

fn parse_up_to<T: DeserializeOwned>(body: &[u8], max_bytes: usize) -> Result<T, Error> {
    let text = std::str::from_utf8(body).map_err(|_| invalid("body is not UTF-8"))?;
    let limits = rjson::Limits { max_bytes, max_depth: 16, ..Default::default() };
    // 重複キーを含む本文は拒否する
    let value = rjson::parse_secure(text, &limits).map_err(|e| invalid(e.to_string()))?;
    serde_json::from_value(value).map_err(|e| invalid(e.to_string()))
}

fn dispatch(store: &Store, method: &str, body: &[u8], actor: Option<&str>) -> Result<Value, Error> {
    match method {
        "rkintone.Apps/Create" => {
            let q: CreateApp = parse(body)?;
            store.write(|d| d.create_app(q.name, q.fields)).map(|app| json!({ "app": app }))
        }
        "rkintone.Apps/List" => {
            let Empty {} = parse(body)?;
            store.read(|d| Ok(json!({ "apps": d.apps.values().map(|a| json!({ "app": a.id, "name": a.name })).collect::<Vec<_>>() })))
        }
        "rkintone.Apps/Get" => {
            let q: AppId = parse(body)?;
            store.read(|d| d.app(q.app).map(|a| json!({ "app": a.id, "name": a.name, "fields": a.fields, "process": a.process, "views": a.views })))
        }
        "rkintone.Apps/Delete" => {
            let q: AppId = parse(body)?;
            store.write(|d| d.delete_app(q.app)).map(|()| json!({}))
        }
        "rkintone.Records/Add" => {
            let q: AddRecord = parse(body)?;
            store.write(|d| d.add_record(q.app, q.values)).map(|r| json!({ "record": r }))
        }
        "rkintone.Records/Get" => {
            let q: RecordId = parse(body)?;
            store.read(|d| {
                let record = d.app(q.app)?.records.get(&q.id);
                record.map(|r| json!({ "record": r })).ok_or(Error { code: "not_found", message: "record not found".into() })
            })
        }
        "rkintone.Records/List" => {
            let q: ListRecords = parse(body)?;
            if q.field.is_some() != q.equals.is_some() {
                return Err(invalid("field and equals go together"));
            }
            store.read(|d| {
                let app = d.app(q.app)?;
                if let Some(field) = &q.field {
                    if !app.fields.iter().any(|f| &f.code == field) {
                        return Err(invalid(format!("unknown field: {field}")));
                    }
                }
                let matched: Vec<_> = app
                    .records
                    .values()
                    .filter(|r| match (&q.field, &q.equals) {
                        (Some(f), Some(v)) => r.values.get(f).map_or("", String::as_str) == v,
                        _ => true,
                    })
                    .collect();
                let matched = match &q.view {
                    Some(view) => app.apply_view(view, matched)?,
                    None => matched,
                };
                let page: Vec<_> = matched.iter().skip(q.offset).take(q.limit.unwrap_or(100).min(500)).collect();
                Ok(json!({ "records": page, "total": matched.len() }))
            })
        }
        "rkintone.Records/Update" => {
            let q: UpdateRecord = parse(body)?;
            store.write(|d| d.update_record(q.app, q.id, q.revision, q.values)).map(|r| json!({ "record": r }))
        }
        "rkintone.Records/Delete" => {
            let q: RecordId = parse(body)?;
            store.write(|d| d.delete_record(q.app, q.id)).map(|()| json!({}))
        }
        "rkintone.Records/Summary" => {
            let q: SummaryRecords = parse(body)?;
            store.read(|d| summary::summarize(d.app(q.app)?, q.group.as_deref()))
        }
        "rkintone.Records/Export" => {
            let q: AppId = parse(body)?;
            store.read(|d| d.app(q.app).map(|a| json!({ "csv": csv::export(a) })))
        }
        // 全部の行が正しいときだけ登録する(1行でも誤りがあれば何も変えない)
        "rkintone.Records/Import" => {
            let q: ImportRecords = parse(body)?;
            let rows = csv::records(&q.csv)?;
            store.write(|d| {
                d.app(q.app)?;
                for (i, values) in rows.iter().enumerate() {
                    d.add_record(q.app, values.clone()).map_err(|e| Error { code: e.code, message: format!("CSV row {}: {}", i + 2, e.message) })?;
                }
                Ok(())
            })
            .map(|()| json!({ "added": rows.len() }))
        }
        "rkintone.Kintone/Import" => {
            let q: KintoneImport = parse(body)?;
            let records = match (&q.records, &q.csv) {
                (Some(_), Some(_)) => return Err(invalid("give records or csv, not both")),
                (Some(r), None) => kintone::api_records(r)?,
                (None, Some(c)) => kintone::csv_records(c)?,
                (None, None) => Vec::new(),
            };
            let mut imported = kintone::convert(&q.definition, &records)?;
            if let Some(status) = &q.status {
                imported.add_process(status)?;
            }
            if let Some(views) = &q.views {
                imported.add_views(views)?;
            }
            store.write(|d| d.add_imported(q.name, imported))
        }
        "rkintone.Kintone/Export" => {
            let q: AppId = parse(body)?;
            store.read(|d| {
                let app = d.app(q.app)?;
                let (definition, records, mut warnings) = kintone::export(app);
                let process = app.process.as_ref().map(|p| {
                    let (process, notes) = kintone::export_process(p);
                    warnings.extend(notes);
                    process
                });
                Ok(json!({ "definition": definition, "records": records, "csv": csv::export(app), "process": process, "views": kintone::views(app), "warnings": warnings }))
            })
        }
        "rkintone.Kintone/Pull" => {
            let q: KintonePull = parse(body)?;
            store.kintone_pull(&q.url, &q.token, q.name, &kintone::network)
        }
        "rkintone.Kintone/Push" => {
            let q: KintonePush = parse(body)?;
            store.kintone_push(q.app, &q.url, &q.token, &kintone::network)
        }
        "rkintone.AppTemplates/List" => {
            let Empty {} = parse(body)?;
            Ok(json!({ "templates": apps::list().into_iter().map(|(id, group, name, fields)| json!({ "id": id, "group": group, "name": name, "fields": fields })).collect::<Vec<_>>() }))
        }
        "rkintone.AppTemplates/Use" => {
            let q: UseAppTemplate = parse(body)?;
            store.write(|d| d.app_from_template(&q.template, q.name)).map(|app| json!({ "app": app }))
        }
        "rkintone.Media/Create" => {
            let q: CreateMedia = parse(body)?;
            store.create_media(q.name, q.kind, q.size).map(|media| json!({ "media": media, "chunk": media::CHUNK }))
        }
        "rkintone.Media/Append" => {
            let q: AppendMedia = parse(body)?;
            store.append_media(q.media, q.offset, &q.data).map(|received| json!({ "received": received }))
        }
        "rkintone.Media/Read" => {
            let q: ReadMedia = parse(body)?;
            store.read_media(q.media, q.offset).map(|(m, data)| json!({ "type": m.kind, "name": m.name, "size": m.size, "data": data }))
        }
        "rkintone.Media/List" => {
            let Empty {} = parse(body)?;
            store.read(|d| Ok(json!({ "media": d.media.values().collect::<Vec<_>>() })))
        }
        "rkintone.Media/Delete" => {
            let q: MediaId = parse(body)?;
            store.delete_media(q.media).map(|()| json!({}))
        }
        "rkintone.Media/Prune" => {
            let Empty {} = parse(body)?;
            store.prune_media().map(|removed| json!({ "removed": removed }))
        }
        "rkintone.Sheets/Create" => {
            let q: CreateSheet = parse(body)?;
            store.write(|d| d.create_sheet(q.name)).map(|id| json!({ "sheet": id }))
        }
        "rkintone.Process/Set" => {
            let q: SetProcess = parse(body)?;
            store.write(|d| d.set_process(q.app, q.process)).map(|()| json!({}))
        }
        "rkintone.Views/Set" => {
            let q: SetViews = parse(body)?;
            store.write(|d| d.set_views(q.app, q.views)).map(|()| json!({}))
        }
        "rkintone.Records/Comment" => {
            let q: CommentRecord = parse(body)?;
            store.write(|d| d.comment(q.app, q.id, &q.text, actor)).map(|record| json!({ "record": record }))
        }
        "rkintone.Records/Act" => {
            let q: ActRecord = parse(body)?;
            store.write(|d| d.act(q.app, q.id, q.revision, &q.action, actor)).map(|record| json!({ "record": record }))
        }
        "rkintone.Sheets/List" => {
            let Empty {} = parse(body)?;
            store.read(|d| Ok(json!({ "sheets": d.tabs().iter().map(|s| json!({ "sheet": s.id, "name": s.name, "color": s.color })).collect::<Vec<_>>() })))
        }
        "rkintone.Sheets/Get" => {
            let q: SheetId = parse(body)?;
            store.read(|d| d.sheet(q.sheet).map(|s| json!({ "sheet": s.id, "name": s.name, "revision": s.revision, "cells": s.cells, "layout": s.layout })))
        }
        "rkintone.Sheets/Update" => {
            let q: UpdateSheet = parse(body)?;
            store.write(|d| d.update_sheet(q.sheet, q.revision, q.cells)).map(|revision| json!({ "revision": revision }))
        }
        "rkintone.Sheets/Rename" => {
            let q: NameSheet = parse(body)?;
            store.write(|d| d.rename_sheet(q.sheet, q.name)).map(|()| json!({}))
        }
        "rkintone.Sheets/Copy" => {
            let q: NameSheet = parse(body)?;
            store.write(|d| d.copy_sheet(q.sheet, q.name)).map(|id| json!({ "sheet": id }))
        }
        "rkintone.Sheets/Color" => {
            let q: ColorSheet = parse(body)?;
            store.write(|d| d.color_sheet(q.sheet, q.color)).map(|()| json!({}))
        }
        "rkintone.Sheets/Layout" => {
            let q: LayoutSheet = parse(body)?;
            store.write(|d| d.layout_sheet(q.sheet, q.layout)).map(|()| json!({}))
        }
        "rkintone.Sheets/Move" => {
            let q: MoveSheet = parse(body)?;
            store.write(|d| d.move_sheet(q.sheet, q.to)).map(|()| json!({}))
        }
        "rkintone.Templates/List" => {
            let Empty {} = parse(body)?;
            store.read(|d| {
                let builtin: Vec<_> = template::BUILTIN.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect();
                let user: Vec<_> = d.templates.iter().map(|(id, t)| json!({ "id": format!("user:{id}"), "name": t.name })).collect();
                Ok(json!({ "builtin": builtin, "user": user }))
            })
        }
        "rkintone.Templates/Use" => {
            let q: UseTemplate = parse(body)?;
            store.write(|d| d.sheet_from_template(&q.template, q.name)).map(|sheet| json!({ "sheet": sheet }))
        }
        "rkintone.Templates/Save" => {
            let q: NameSheet = parse(body)?;
            store.write(|d| d.save_template(q.sheet, q.name)).map(|id| json!({ "id": id }))
        }
        "rkintone.Templates/Delete" => {
            let q: TemplateId = parse(body)?;
            store.write(|d| d.delete_template(q.id)).map(|()| json!({}))
        }
        "rkintone.Sites/List" => {
            let Empty {} = parse(body)?;
            store.read(|d| Ok(json!({ "sites": d.sites.values().map(|s| json!({ "site": s.id, "name": s.name })).collect::<Vec<_>>() })))
        }
        "rkintone.Database/Get" => {
            let _: Empty = parse(body)?;
            store.read(|d| Ok(d.database_info()))
        }
        "rkintone.Database/Rename" => {
            let q: RenameDatabase = parse(body)?;
            store.write(|d| d.rename_database(&q.name)).map(|()| json!({}))
        }
        "rkintone.Database/Clear" => {
            let q: ClearDatabase = parse(body)?;
            store.write(|d| d.clear_database(&q.confirm)).map(|()| json!({}))
        }
        "rkintone.Sites/Get" => {
            let q: SiteId = parse(body)?;
            store.read(|d| d.site(q.site).map(|s| json!({ "site": s.id, "name": s.name, "revision": s.revision, "content": s.content })))
        }
        "rkintone.Sites/Create" => {
            let q: CreateSite = parse(body)?;
            store.write(|d| d.create_site(q.name, q.content)).map(|site| json!({ "site": site }))
        }
        "rkintone.Sites/Save" => {
            let q: SaveSite = parse(body)?;
            store.write(|d| d.save_site(q.site, q.revision, q.name, q.content)).map(|revision| json!({ "revision": revision }))
        }
        "rkintone.Sites/Delete" => {
            let q: SiteId = parse(body)?;
            store.write(|d| d.delete_site(q.site)).map(|()| json!({}))
        }
        "rkintone.Data/Export" => {
            let q: ExportData = parse(body)?;
            store.read(|d| d.export(q.app, q.sheet).map(|p| json!({ "package": p })))
        }
        "rkintone.Data/Import" => {
            let q: ImportData = parse(body)?;
            store.write(|d| d.import(q.package)).map(|(apps, sheets, templates)| json!({ "apps": apps, "sheets": sheets, "templates": templates }))
        }
        "rkintone.Access/Import" => {
            use base64::Engine;
            let q: ImportAccess = parse_up_to(body, ACCESS_LIMIT)?;
            let bytes = base64::engine::general_purpose::STANDARD.decode(q.data_base64.as_bytes()).map_err(|_| invalid("data_base64 is not base64"))?;
            let read = access_import::read_access(bytes, q.password.as_deref()).map_err(invalid)?;
            let package = serde_json::from_value(read.package).map_err(|e| invalid(e.to_string()))?;
            let (apps, _, _) = store.write(|d| d.import(package))?;
            Ok(json!({ "apps": apps, "notes": read.notes, "queries": read.queries.iter().map(|(n, s)| json!({ "name": n, "sql": s })).collect::<Vec<_>>(), "vba": read.vba.iter().map(|(n, s)| json!({ "name": n, "source": s })).collect::<Vec<_>>() }))
        }
        "rkintone.Scripts/Convert" => {
            let q: ConvertScript = parse(body)?;
            let to = script_conv::Lang::parse(&q.to).ok_or_else(|| invalid("to must be rust, python, mojo or rmojo"))?;
            let record = q.record.unwrap_or_default();
            script_conv::convert(&q.from, &q.source, to, q.entry.as_deref(), &record).map(|code| json!({ "code": code })).map_err(invalid)
        }
        "rkintone.Scripts/Run" => {
            if !script_run::enabled() {
                return Err(Error { code: "failed_precondition", message: "scripts are disabled (set RKINTONE_SCRIPTS=1 on the server)".into() });
            }
            let q: RunScript = parse(body)?;
            let lang = script_run::Lang::parse(&q.lang).ok_or_else(|| invalid("lang must be python, rust, mojo or rmojo"))?;
            // ファイルとネットワークの許可は、サーバー側の RKINTONE_SCRIPTS_ALLOW にあるときだけ効く
            let allowed = std::env::var("RKINTONE_SCRIPTS_ALLOW").unwrap_or_default();
            let files = q.allow_files && allowed.split(',').any(|a| a.trim() == "files");
            let net = q.allow_network && allowed.split(',').any(|a| a.trim() == "network");
            let lim = script_run::Limits { timeout_ms: q.timeout_ms.unwrap_or(3000), memory_mb: q.memory_mb.unwrap_or(256) };
            let record = q.record.unwrap_or(Value::Object(Default::default()));
            script_run::run(lang, &q.code, &record, &lim, files, net).map(|o| json!(o)).map_err(invalid)
        }
        "rkintone.Code/Generate" => {
            let q: generate::Request = parse(body)?;
            store.read(|d| d.generate(&q).map(|files| json!({ "files": files })))
        }
        "rkintone.Sheets/Delete" => {
            let q: SheetId = parse(body)?;
            store.write(|d| d.delete_sheet(q.sheet)).map(|()| json!({}))
        }
        _ => Err(Error { code: "unimplemented", message: "unknown method".into() }),
    }
}

static BRAND: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
/// 表示の名前。同じプログラムを `raccess` の名前で起動すると RACCESS になる(名前だけが違う)
pub fn set_brand(name: &'static str) {
    let _ = BRAND.set(name);
}
pub fn brand() -> &'static str {
    BRAND.get().copied().unwrap_or("RKintone")
}
/// 画面の HTML の「RKintone」を、いまの名前に置き換える
fn branded(html: &str) -> String {
    if brand() == "RKintone" { html.to_string() } else { html.replace("RKintone", brand()) }
}

fn respond(status: StatusCode, content_type: &'static str, body: String) -> Response {
    let headers = [
        (header::CONTENT_TYPE, content_type),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "no-store"),
        (header::CONTENT_SECURITY_POLICY, "default-src 'self'; img-src 'self' blob: https://i.ytimg.com; media-src blob:; frame-src https://www.youtube-nocookie.com https://player.vimeo.com https://embed.nicovideo.jp; frame-ancestors 'none'"),
    ];
    (status, headers, body).into_response()
}

fn fail(e: Error) -> Response {
    let status = match e.code {
        "invalid_argument" | "failed_precondition" => StatusCode::BAD_REQUEST,
        "unauthenticated" => StatusCode::UNAUTHORIZED,
        "permission_denied" => StatusCode::FORBIDDEN,
        "not_found" => StatusCode::NOT_FOUND,
        "aborted" => StatusCode::CONFLICT,
        "unimplemented" => StatusCode::NOT_IMPLEMENTED,
        "unavailable" => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    respond(status, "application/json", json!({ "code": e.code, "message": e.message }).to_string())
}

const READ_ONLY: [&str; 20] = ["rkintone.Scripts/Convert", "rkintone.Database/Get", "rkintone.Session/Me", "rkintone.Sites/List", "rkintone.Sites/Get", "rkintone.Records/Summary", "rkintone.Kintone/Export", "rkintone.AppTemplates/List", "rkintone.Media/Read", "rkintone.Media/List", "rkintone.Code/Generate", "rkintone.Templates/List", "rkintone.Data/Export", "rkintone.Sheets/List", "rkintone.Sheets/Get", "rkintone.Apps/List", "rkintone.Apps/Get", "rkintone.Records/Get", "rkintone.Records/List", "rkintone.Records/Export"];

/// 内容によって時間が変わらない比較。
pub(crate) fn same(given: &str, token: &str) -> bool {
    given.len() == token.len() && given.bytes().zip(token.bytes()).fold(0, |d, (a, b)| d | (a ^ b)) == 0
}

/// 別のサイトのページから呼べないようにする(独自ヘッダー・JSON のみ)。トークンがあれば確かめる。
/// 利用者のトークンなら、その利用者を返す。
fn guard<'a>(config: &'a Config, method: &str, headers: &HeaderMap) -> Result<Option<&'a access::User>, Error> {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("");
    let open = config.token.is_none() && config.users.is_empty();
    // DNS の書き換えで外のページから呼ばれないよう、手元の名前だけを受け付ける
    let host = text("host");
    let name = host.rsplit_once(':').map_or(host, |(n, _)| n);
    if open && !matches!(name, "127.0.0.1" | "localhost") {
        return Err(Error { code: "permission_denied", message: "unexpected Host".into() });
    }
    if text("x-rkintone") != "1" || !text("content-type").starts_with("application/json") {
        return Err(Error { code: "permission_denied", message: "x-rkintone: 1 and content-type: application/json are required".into() });
    }
    if open {
        return Ok(None);
    }
    let given = text("authorization").strip_prefix("Bearer ").unwrap_or("");
    if config.token.as_deref().is_some_and(|token| same(given, token)) {
        return Ok(None);
    }
    if config.read_token.as_deref().is_some_and(|read| same(given, read)) {
        return if READ_ONLY.contains(&method) { Ok(None) } else { Err(Error { code: "permission_denied", message: "this token can only read".into() }) };
    }
    let hashed = access::hash(given);
    config.users.iter().find(|u| u.matches(&hashed)).map(Some).ok_or(Error { code: "unauthenticated", message: "a valid token is required".into() })
}

async fn rpc(State(config): State<Arc<Config>>, Path((service, method)): Path<(String, String)>, headers: HeaderMap, body: Bytes) -> Response {
    let name = format!("{service}/{method}");
    let user = match guard(&config, &name, &headers) {
        Ok(user) => user.cloned(),
        Err(e) => return fail(e),
    };
    let limit = match name.as_str() {
        "rkintone.Data/Import" | "rkintone.Kintone/Import" | "rkintone.Sites/Create" | "rkintone.Sites/Save" => IMPORT_LIMIT,
        "rkintone.Access/Import" => ACCESS_LIMIT,
        "rkintone.Media/Append" => media::APPEND_LIMIT,
        _ => BODY_LIMIT,
    };
    if body.len() > limit {
        return respond(StatusCode::PAYLOAD_TOO_LARGE, "application/json", json!({ "code": "resource_exhausted", "message": "body is too large" }).to_string());
    }
    // 保存はディスクを待つので、別のスレッドで行う
    if name == "rkintone.Session/Me" {
        if let Err(e) = parse::<Empty>(&body) {
            return fail(e);
        }
        let given = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
        let reader = config.read_token.as_deref().is_some_and(|read| same(given, read));
        let me = user.map_or_else(|| json!({ "name": null, "limited": false, "write": !reader }), |u| u.describe());
        return respond(StatusCode::OK, "application/json", me.to_string());
    }
    let task = tokio::task::spawn_blocking(move || {
        let Some(user) = user else { return dispatch(&config.store, &name, &body, None) };
        // 処理と同じ読み方で本文を読んで、権限を確かめる
        user.authorize(&name, READ_ONLY.contains(&name.as_str()), || parse(&body))?;
        let mut value = dispatch(&config.store, &name, &body, Some(user.name()))?;
        user.filter(&name, &mut value);
        Ok(value)
    });
    match task.await {
        Ok(Ok(value)) => respond(StatusCode::OK, "application/json", value.to_string()),
        Ok(Err(e)) => fail(e),
        Err(_) => fail(Error { code: "internal", message: "failed".into() }),
    }
}

pub fn router(config: Config) -> Router {
    Router::new()
        .route("/", get(|| async { respond(StatusCode::OK, "text/html; charset=utf-8", branded(include_str!("web/index.html"))) }))
        .route("/app.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/app.js").into()) }))
        .route("/site", get(|| async { respond(StatusCode::OK, "text/html; charset=utf-8", branded(include_str!("web/site.html"))) }))
        .route("/site.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/site.js").into()) }))
        .route("/sitecore.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/sitecore.js").into()) }))
        .route("/site.css", get(|| async { respond(StatusCode::OK, "text/css; charset=utf-8", include_str!("web/site.css").into()) }))
        .route("/chart.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/chart.js").into()) }))
        .route("/permit.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/permit.js").into()) }))
        .route("/sheet", get(|| async { respond(StatusCode::OK, "text/html; charset=utf-8", branded(include_str!("web/sheet.html"))) }))
        .route("/sheet.css", get(|| async { respond(StatusCode::OK, "text/css; charset=utf-8", include_str!("web/sheet.css").into()) }))
        .route("/sheet.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/sheet.js").into()) }))
        .route("/io.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/io.js").into()) }))
        .route("/formula.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/formula.js").into()) }))
        .route("/zip.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/zip.js").into()) }))
        .route("/video.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/video.js").into()) }))
        .route("/media.css", get(|| async { respond(StatusCode::OK, "text/css; charset=utf-8", include_str!("web/media.css").into()) }))
        .route("/mediacore.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/mediacore.js").into()) }))
        .route("/media.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/media.js").into()) }))
        .route("/kintone.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/kintone.js").into()) }))
        .route("/gen.js", get(|| async { respond(StatusCode::OK, "text/javascript; charset=utf-8", include_str!("web/gen.js").into()) }))
        .route("/{service}/{method}", post(rpc))
        .layer(DefaultBodyLimit::max(IMPORT_LIMIT))
        .with_state(Arc::new(config))
}
