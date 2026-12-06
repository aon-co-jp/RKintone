//! 申請・承認の流れ(kintone のプロセス管理にあたる)。状態と、状態を進める操作をアプリごとに決める。
//! Approval workflow: statuses and the actions that move records between them, per app.
use crate::store::{invalid, Data, Error, Record};
use serde::{Deserialize, Serialize};

/// 1件に残す履歴の数。古いものから捨てる
const MAX_HISTORY: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub name: String,
    pub from: String,
    pub to: String,
    /// 実行できる利用者の名前。空なら、書ける人は誰でも
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Process {
    /// 最初のものが、新しいレコードの状態
    pub statuses: Vec<String>,
    pub actions: Vec<Action>,
    /// この状態のレコードは、編集も削除もできない
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// 1970年からの秒
    pub at: u64,
    /// 実行した利用者。利用者を分けていないときは空
    pub by: String,
    pub action: String,
    pub from: String,
    pub to: String,
}

fn is_name(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 64
}

impl Process {
    pub fn check(&self) -> Result<(), Error> {
        let known = |s: &String| self.statuses.contains(s);
        if self.statuses.is_empty() || self.statuses.len() > 20 || self.statuses.iter().enumerate().any(|(i, s)| !is_name(s) || self.statuses[..i].contains(s)) {
            return Err(invalid("a process has 1 to 20 different statuses"));
        }
        if self.actions.len() > 40 || self.actions.iter().any(|a| !is_name(&a.name) || !known(&a.from) || !known(&a.to) || a.by.len() > 50 || !a.by.iter().all(|n| is_name(n))) {
            return Err(invalid("each action needs a name and known from and to statuses (at most 40)"));
        }
        if self.actions.iter().enumerate().any(|(i, a)| self.actions[..i].iter().any(|b| a.name == b.name && a.from == b.from)) {
            return Err(invalid("two actions from the same status need different names"));
        }
        if self.locked.len() > 20 || !self.locked.iter().all(known) {
            return Err(invalid("locked statuses must be listed statuses"));
        }
        Ok(())
    }

    /// レコードの今の状態。まだ進めていないか、状態が無くなった場合は最初の状態。
    pub fn status<'a>(&'a self, record: &'a Record) -> &'a str {
        if self.statuses.contains(&record.status) {
            &record.status
        } else {
            self.statuses.first().map_or("", String::as_str)
        }
    }

    pub(crate) fn editable(&self, record: &Record) -> Result<(), Error> {
        if self.locked.iter().any(|s| s == self.status(record)) {
            return Err(Error { code: "permission_denied", message: format!("records in status {} cannot be changed", self.status(record)) });
        }
        Ok(())
    }
}

impl Data {
    pub fn set_process(&mut self, app: u64, process: Option<Process>) -> Result<(), Error> {
        if let Some(p) = &process {
            p.check()?;
        }
        self.app_mut(app)?.process = process;
        Ok(())
    }

    /// 操作を実行して状態を進める。`actor` は利用者の名前(利用者を分けていないときは `None`)。
    pub fn act(&mut self, app: u64, id: u64, revision: u64, action: &str, actor: Option<&str>) -> Result<Record, Error> {
        let app = self.app_mut(app)?;
        let Some(process) = &app.process else { return Err(invalid("this app has no process")) };
        let record = app.records.get_mut(&id).ok_or_else(|| Error { code: "not_found", message: "record not found".into() })?;
        if record.revision != revision {
            return Err(Error { code: "aborted", message: format!("revision is {}, not {revision}", record.revision) });
        }
        let from = process.status(record).to_string();
        let found = process.actions.iter().find(|a| a.name == action && a.from == from).ok_or_else(|| invalid(format!("{action} is not possible in status {from}")))?;
        if let Some(actor) = actor.filter(|a| !found.by.is_empty() && !found.by.iter().any(|n| n == a)) {
            return Err(Error { code: "permission_denied", message: format!("{actor} cannot {action}") });
        }
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        record.history.push(Step { at, by: actor.unwrap_or("").into(), action: action.into(), from, to: found.to.clone() });
        let over = record.history.len().saturating_sub(MAX_HISTORY);
        record.history.drain(..over);
        record.status = found.to.clone();
        record.revision += 1;
        Ok(record.clone())
    }
}
