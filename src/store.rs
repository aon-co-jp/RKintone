//! アプリ・項目・レコードの保存。1つの JSON ファイルに、一時ファイルを経由して書き込む。
//! Apps, fields and records, saved to one JSON file through a temporary file.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

const MAX_DATA_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    Text,
    Number,
    /// `YYYY-MM-DD`
    Date,
    /// `options` のどれか1つ
    Choice,
    /// ほかの数の項目から自動で計算する。`options` は式1つ
    Calc,
    /// アップロードした写真の番号
    Photo,
    /// アップロードした動画の番号か、`youtube:ID` `vimeo:ID` `niconico:ID`
    Video,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub code: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: FieldType,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub options: Vec<String>,
}

pub type Values = BTreeMap<String, String>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: u64,
    pub revision: u64,
    pub values: Values,
    /// 申請・承認の状態。空は最初の状態
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<crate::process::Step>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Comment>,
}

/// レコードへのコメント。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comment {
    /// 1970年からの秒
    pub at: u64,
    /// 書いた利用者。利用者を分けていないときは空
    pub by: String,
    pub text: String,
}

pub const MAX_COMMENTS: usize = 200;
const MAX_COMMENT: usize = 3000;

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct App {
    pub id: u64,
    pub name: String,
    pub fields: Vec<Field>,
    #[serde(default)]
    pub records: BTreeMap<u64, Record>,
    #[serde(default)]
    pub last_record: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<crate::process::Process>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<crate::views::View>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Data {
    pub apps: BTreeMap<u64, App>,
    pub last_app: u64,
    #[serde(default)]
    pub sheets: BTreeMap<u64, crate::sheet::Sheet>,
    #[serde(default)]
    pub last_sheet: u64,
    #[serde(default)]
    pub templates: BTreeMap<u64, crate::template::Template>,
    #[serde(default)]
    pub last_template: u64,
    /// サンプルを登録済みか(消しても戻さないため)
    #[serde(default)]
    pub seeded: bool,
    #[serde(default)]
    pub sites: BTreeMap<u64, crate::site::Site>,
    #[serde(default)]
    pub last_site: u64,
    #[serde(default)]
    pub media: BTreeMap<u64, crate::media::Media>,
    #[serde(default)]
    pub last_media: u64,
    /// このデータベースの名前(初回に既定の名前を付け、あとで変えられる)
    #[serde(default)]
    pub database: String,
}

/// Connect のエラーコードと説明。
#[derive(Debug, PartialEq)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
}

pub fn invalid(message: impl Into<String>) -> Error {
    Error { code: "invalid_argument", message: message.into() }
}

fn not_found(what: &str) -> Error {
    Error { code: "not_found", message: format!("{what} not found") }
}

fn is_code(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_alphanumeric() || c == '_') && !s.starts_with(|c: char| c.is_numeric())
}

fn is_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 || [4, 2, 2] != [parts[0].len(), parts[1].len(), parts[2].len()] {
        return false;
    }
    if !parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    let n: Vec<u32> = parts.iter().map(|p| p.parse().unwrap_or(0)).collect();
    let leap = n[0] % 4 == 0 && (n[0] % 100 != 0 || n[0] % 400 == 0);
    let days = match n[1] {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(leap),
        _ => 0,
    };
    n[2] >= 1 && n[2] <= days
}

fn is_media_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 18 && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_video_link(s: &str) -> bool {
    use crate::sheet::Provider;
    s.split_once(':').is_some_and(|(site, id)| {
        let provider = match site {
            "youtube" => Provider::Youtube,
            "vimeo" => Provider::Vimeo,
            "niconico" => Provider::Niconico,
            _ => return false,
        };
        provider.accepts(id)
    })
}

pub fn check_fields(fields: &[Field]) -> Result<(), Error> {
    if fields.is_empty() || fields.len() > 200 {
        return Err(invalid("an app needs 1 to 200 fields"));
    }
    let mut seen = std::collections::BTreeSet::new();
    for f in fields {
        if !is_code(&f.code) {
            return Err(invalid(format!("bad field code: {}", f.code)));
        }
        if !seen.insert(f.code.as_str()) {
            return Err(invalid(format!("duplicate field code: {}", f.code)));
        }
        if matches!(f.kind, FieldType::Choice | FieldType::Calc) == f.options.is_empty() {
            return Err(invalid(format!("field {}: options are required for choice and calc only", f.code)));
        }
        if f.kind == FieldType::Calc {
            // 式で使えるのは、前にある数か計算の項目だけ(循環しない)
            let usable = |name: &&str| fields.iter().take_while(|g| g.code != f.code).any(|g| g.code == *name && matches!(g.kind, FieldType::Number | FieldType::Calc));
            if f.required || f.options.len() != 1 || !crate::calc::names(&f.options[0]).is_some_and(|n| n.iter().all(usable)) {
                return Err(invalid(format!("field {}: calc needs one expression over earlier number fields, and is never required", f.code)));
            }
        }
    }
    Ok(())
}

/// 空文字は「値なし」。必須と型を確かめて、保存する形にする。
pub fn check_values(fields: &[Field], mut values: Values) -> Result<Values, Error> {
    if let Some(code) = values.keys().find(|k| !fields.iter().any(|f| &&f.code == k)) {
        return Err(invalid(format!("unknown field: {code}")));
    }
    values.retain(|_, v| !v.is_empty());
    // 計算の項目は送られた値を使わない
    for f in fields.iter().filter(|f| f.kind == FieldType::Calc) {
        values.remove(&f.code);
    }
    for f in fields {
        let Some(v) = values.get(&f.code) else {
            if f.required {
                return Err(invalid(format!("field {} is required", f.code)));
            }
            continue;
        };
        let ok = match f.kind {
            FieldType::Text => v.len() <= 16 * 1024,
            FieldType::Number => v.parse::<f64>().is_ok_and(f64::is_finite),
            FieldType::Date => is_date(v),
            FieldType::Choice => f.options.contains(v),
            FieldType::Calc => false,
            FieldType::Photo => is_media_id(v),
            FieldType::Video => is_media_id(v) || is_video_link(v),
        };
        if !ok {
            return Err(invalid(format!("field {}: invalid value", f.code)));
        }
    }
    for f in fields.iter().filter(|f| f.kind == FieldType::Calc) {
        if let Some(v) = crate::calc::evaluate(&f.options[0], &values) {
            values.insert(f.code.clone(), v);
        }
    }
    Ok(values)
}

/// データ全体の置き場所。JSON のファイルが標準。MongoDB や aruaru-db は、この trait を実装して足す。
pub trait Backend: Send + Sync {
    /// 保存済みの JSON 文字列。まだ無ければ None。壊れていても勝手に空にしない(エラーにする)。
    fn load(&self) -> Result<Option<String>, String>;
    /// JSON 文字列を保存する。失敗したら、呼び出し側は変更を反映しない。
    fn save(&self, text: &str) -> Result<(), String>;
    fn name(&self) -> &'static str;
}

/// 標準の置き場所: 1 つの JSON ファイル(一時ファイルに書いてから置き換える)。
pub struct JsonFile(pub PathBuf);

impl Backend for JsonFile {
    fn load(&self) -> Result<Option<String>, String> {
        match std::fs::read_to_string(&self.0) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", self.0.display())),
        }
    }
    fn save(&self, text: &str) -> Result<(), String> {
        let temp = self.0.with_extension("tmp");
        let mut file = std::fs::File::create(&temp).map_err(|e| e.to_string())?;
        std::io::Write::write_all(&mut file, text.as_bytes()).and_then(|()| file.sync_all()).map_err(|e| e.to_string())?;
        drop(file);
        std::fs::rename(&temp, &self.0).map_err(|e| e.to_string())
    }
    fn name(&self) -> &'static str {
        "json"
    }
}

pub struct Store {
    backend: Option<Box<dyn Backend>>,
    data: Mutex<Data>,
    pub(crate) blobs: crate::media::Blobs,
}

impl Store {
    pub fn memory() -> Self {
        Store { backend: None, data: Mutex::new(Data::default()), blobs: crate::media::Blobs::Memory(Mutex::default()) }
    }

    /// ファイルがあれば読む。壊れている場合は、空で上書きしないようにエラーにする。
    pub fn open(path: PathBuf) -> Result<Self, String> {
        // 写真と動画の中身は、データのファイル名に .media を足したフォルダーに置く
        let mut media = path.clone().into_os_string();
        media.push(".media");
        let mut store = Self::with_backend(Box::new(JsonFile(path)))?;
        store.blobs = crate::media::Blobs::Dir(media.into());
        Ok(store)
    }

    /// 設定の名前(RKINTONE_STORAGE)で保存先を選んで開く。空は "json"。
    /// まだ作っていない保存先(mongodb・aruaru-db)は、黙って JSON にせず、エラーで知らせる。
    pub fn open_named(storage: &str, path: PathBuf) -> Result<Self, String> {
        match storage.trim().to_ascii_lowercase().as_str() {
            "" | "json" => Self::open(path),
            "mongodb" | "aruaru-db" | "aruaru_db" | "aruarudb" => {
                Err(format!("RKINTONE_STORAGE={storage}: not implemented yet (available: json)"))
            }
            other => Err(format!("RKINTONE_STORAGE={other}: unknown (available: json)")),
        }
    }

    /// 好きな置き場所で開く。
    pub fn with_backend(backend: Box<dyn Backend>) -> Result<Self, String> {
        let data = match backend.load()? {
            Some(text) => {
                let limits = rust_json::Limits { max_bytes: MAX_DATA_BYTES, ..Default::default() };
                rust_json::from_str_secure(&text, &limits).map_err(|e| format!("{}: {e}", backend.name()))?
            }
            None => Data::default(),
        };
        Ok(Store { backend: Some(backend), data: Mutex::new(data), blobs: crate::media::Blobs::Memory(Mutex::default()) })
    }

    pub fn read<T>(&self, f: impl FnOnce(&Data) -> Result<T, Error>) -> Result<T, Error> {
        f(&self.data.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// 写しを変更し、保存に成功した場合だけ反映する。
    pub fn write<T>(&self, f: impl FnOnce(&mut Data) -> Result<T, Error>) -> Result<T, Error> {
        let mut current = self.data.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = current.clone();
        let result = f(&mut next)?;
        if let Some(backend) = &self.backend {
            save(backend.as_ref(), &next).map_err(|e| {
                eprintln!("save failed: {e}");
                Error { code: "internal", message: "could not save".into() }
            })?;
        }
        *current = next;
        Ok(result)
    }
}

fn save(backend: &dyn Backend, data: &Data) -> Result<(), String> {
    let text = serde_json::to_string(data).map_err(|e| e.to_string())?;
    if text.len() > MAX_DATA_BYTES {
        return Err("data file would exceed 64 MiB".into());
    }
    backend.save(&text)
}

impl Data {
    pub fn app(&self, id: u64) -> Result<&App, Error> {
        self.apps.get(&id).ok_or_else(|| not_found("app"))
    }

    pub(crate) fn app_mut(&mut self, id: u64) -> Result<&mut App, Error> {
        self.apps.get_mut(&id).ok_or_else(|| not_found("app"))
    }

    pub fn create_app(&mut self, name: String, fields: Vec<Field>) -> Result<u64, Error> {
        if name.trim().is_empty() || name.len() > 256 {
            return Err(invalid("app name must be 1 to 256 bytes"));
        }
        check_fields(&fields)?;
        self.last_app += 1;
        let id = self.last_app;
        self.apps.insert(id, App { id, name, fields, records: BTreeMap::new(), last_record: 0, process: None, views: Vec::new() });
        Ok(id)
    }

    pub fn delete_app(&mut self, id: u64) -> Result<(), Error> {
        self.apps.remove(&id).map(|_| ()).ok_or_else(|| not_found("app"))
    }

    pub fn add_record(&mut self, app: u64, values: Values) -> Result<Record, Error> {
        let app = self.app_mut(app)?;
        let values = check_values(&app.fields, values)?;
        app.last_record += 1;
        let record = Record { id: app.last_record, revision: 1, values, status: String::new(), history: Vec::new(), comments: Vec::new() };
        app.records.insert(record.id, record.clone());
        Ok(record)
    }

    /// `values` は項目全部を置き換える。`revision` が現在と違えば、他の人の変更を上書きしないよう拒否する。
    pub fn update_record(&mut self, app: u64, id: u64, revision: u64, values: Values) -> Result<Record, Error> {
        let app = self.app_mut(app)?;
        let values = check_values(&app.fields, values)?;
        let record = app.records.get_mut(&id).ok_or_else(|| not_found("record"))?;
        if record.revision != revision {
            return Err(Error { code: "aborted", message: format!("revision is {}, not {revision}", record.revision) });
        }
        if let Some(process) = &app.process {
            process.editable(record)?;
        }
        record.revision += 1;
        record.values = values;
        Ok(record.clone())
    }

    /// コメントを足す。編集と競合しないよう、`revision` は変えない。
    pub fn comment(&mut self, app: u64, id: u64, text: &str, actor: Option<&str>) -> Result<Record, Error> {
        let record = self.app_mut(app)?.records.get_mut(&id).ok_or_else(|| not_found("record"))?;
        if text.trim().is_empty() || text.len() > MAX_COMMENT {
            return Err(invalid("a comment is 1 to 3000 bytes"));
        }
        if record.comments.len() >= MAX_COMMENTS {
            return Err(invalid("this record already has 200 comments"));
        }
        record.comments.push(Comment { at: now(), by: actor.unwrap_or("").into(), text: text.into() });
        Ok(record.clone())
    }

    pub fn delete_record(&mut self, app: u64, id: u64) -> Result<(), Error> {
        let app = self.app_mut(app)?;
        if let (Some(process), Some(record)) = (&app.process, app.records.get(&id)) {
            process.editable(record)?;
        }
        app.records.remove(&id).map(|_| ()).ok_or_else(|| not_found("record"))
    }
}
