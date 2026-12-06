//! 利用者ごとの権限。トークンそのものは持たず、SHA-256 だけを設定ファイルに置く。
//! Per-user permissions. Only SHA-256 hashes of tokens are configured.
use crate::store::{invalid, Error};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    token_sha256: String,
    write: bool,
    /// `"all"` か、使えるアプリの番号の一覧。書き忘れで全部が開かないように、省略はできない。
    apps: Value,
}

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    hash: String,
    write: bool,
    /// `None` は全部
    apps: Option<Vec<u64>>,
}

const APP_READS: [&str; 5] = ["rkintone.Apps/Get", "rkintone.Records/Get", "rkintone.Records/List", "rkintone.Records/Summary", "rkintone.Records/Export"];
const APP_WRITES: [&str; 6] = ["rkintone.Records/Act", "rkintone.Records/Comment", "rkintone.Records/Add", "rkintone.Records/Update", "rkintone.Records/Delete", "rkintone.Records/Import"];
/// アプリを限った利用者も呼べる、どのアプリの中身も含まないもの(一覧は後で絞る)
const OPEN: [&str; 3] = ["rkintone.Apps/List", "rkintone.AppTemplates/List", "rkintone.Session/Me"];

pub fn hash(token: &str) -> String {
    Sha256::digest(token.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// 利用者の設定(JSON の配列)を読む。
pub fn users(text: &str) -> Result<Vec<User>, Error> {
    let entries: Vec<Entry> = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| invalid(format!("users file: {e}")))?;
    let mut users: Vec<User> = Vec::new();
    for e in entries {
        let hash = e.token_sha256.to_ascii_lowercase();
        if e.name.trim().is_empty() || hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid("users file: each user needs a name and a 64-digit token_sha256"));
        }
        if hash == crate::access::hash("") || users.iter().any(|u| u.hash == hash) {
            return Err(invalid("users file: tokens must be non-empty and differ"));
        }
        let apps = match &e.apps {
            Value::String(s) if s == "all" => None,
            Value::Array(list) => Some(list.iter().map(|v| v.as_u64().ok_or_else(|| invalid("users file: apps are numbers"))).collect::<Result<Vec<_>, _>>()?),
            _ => return Err(invalid("users file: apps must be \"all\" or a list of app numbers")),
        };
        users.push(User { name: e.name, hash, write: e.write, apps });
    }
    Ok(users)
}

fn denied(message: &str) -> Error {
    Error { code: "permission_denied", message: message.into() }
}

impl User {
    pub(crate) fn matches(&self, token_hash: &str) -> bool {
        crate::same(token_hash, &self.hash)
    }

    /// この利用者が呼んでよいか。`body` はアプリの番号を確かめるときだけ読む。
    pub(crate) fn authorize(&self, method: &str, read_only: bool, body: impl FnOnce() -> Result<Value, Error>) -> Result<(), Error> {
        let Some(apps) = &self.apps else {
            return if self.write || read_only { Ok(()) } else { Err(denied("this user can only read")) };
        };
        if OPEN.contains(&method) {
            return Ok(());
        }
        let writes = APP_WRITES.contains(&method);
        if !writes && !APP_READS.contains(&method) {
            return Err(denied("this user can only use the records of their apps"));
        }
        if writes && !self.write {
            return Err(denied("this user can only read"));
        }
        match body()?.get("app").and_then(Value::as_u64) {
            Some(app) if apps.contains(&app) => Ok(()),
            _ => Err(denied("this app is not allowed for this user")),
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// 画面が見せ方を決めるための説明。
    pub(crate) fn describe(&self) -> Value {
        serde_json::json!({ "name": self.name, "limited": self.apps.is_some(), "write": self.write })
    }

    /// アプリの一覧から、使えないものを除く。
    pub(crate) fn filter(&self, method: &str, response: &mut Value) {
        if let (Some(apps), "rkintone.Apps/List") = (&self.apps, method) {
            if let Some(list) = response.get_mut("apps").and_then(Value::as_array_mut) {
                list.retain(|a| a.get("app").and_then(Value::as_u64).is_some_and(|id| apps.contains(&id)));
            }
        }
    }
}
