//! 保存した一覧(kintone の「一覧」にあたる)。絞り込みの条件と並べ替えをアプリごとに持つ。
//! Saved list views: filter conditions and sorting, kept per app.
use crate::store::{invalid, App, Data, Error, FieldType, Record};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// 申請・承認の状態を指す、項目コードの代わりの名前
pub const STATUS: &str = "$status";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Eq,
    Ne,
    Contains,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    pub field: String,
    pub op: Op,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub name: String,
    /// すべて満たすレコードだけを出す
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<Filter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    #[serde(default)]
    pub desc: bool,
}

impl App {
    fn numeric(&self, field: &str) -> bool {
        self.fields.iter().any(|f| f.code == field && matches!(f.kind, FieldType::Number | FieldType::Calc))
    }

    fn value<'a>(&'a self, record: &'a Record, field: &str) -> &'a str {
        if field == STATUS {
            self.process.as_ref().map_or("", |p| p.status(record))
        } else {
            record.values.get(field).map_or("", String::as_str)
        }
    }

    /// 数の項目は数として、ほかは文字として比べる(日付は文字の順が日付の順)。
    fn compare(&self, field: &str, a: &str, b: &str) -> Ordering {
        if self.numeric(field) {
            if let (Ok(x), Ok(y)) = (a.parse::<f64>(), b.parse::<f64>()) {
                return x.total_cmp(&y);
            }
        }
        a.cmp(b)
    }

    fn matches(&self, record: &Record, filter: &Filter) -> bool {
        let value = self.value(record, &filter.field);
        let wanted = filter.value.as_str();
        let order = || self.compare(&filter.field, value, wanted);
        match filter.op {
            Op::Eq => order() == Ordering::Equal,
            Op::Ne => order() != Ordering::Equal,
            Op::Contains => value.to_lowercase().contains(&wanted.to_lowercase()),
            // 空の値は、大小の条件には当てはまらない
            Op::Gt => !value.is_empty() && order() == Ordering::Greater,
            Op::Ge => !value.is_empty() && order() != Ordering::Less,
            Op::Lt => !value.is_empty() && order() == Ordering::Less,
            Op::Le => !value.is_empty() && order() != Ordering::Greater,
        }
    }

    /// 一覧の条件で絞り、並べ替える。空の値は、並べる向きにかかわらず最後に置く。
    pub fn apply_view<'a>(&'a self, name: &str, mut records: Vec<&'a Record>) -> Result<Vec<&'a Record>, Error> {
        let view = self.views.iter().find(|v| v.name == name).ok_or_else(|| Error { code: "not_found", message: "view not found".into() })?;
        records.retain(|r| view.filters.iter().all(|f| self.matches(r, f)));
        if let Some(field) = &view.sort {
            records.sort_by(|a, b| {
                let (x, y) = (self.value(a, field), self.value(b, field));
                match (x.is_empty(), y.is_empty()) {
                    (false, false) if view.desc => self.compare(field, y, x),
                    (false, false) => self.compare(field, x, y),
                    (a, b) => a.cmp(&b),
                }
            });
        }
        Ok(records)
    }
}

impl Data {
    /// 一覧の設定をまとめて置き換える。
    pub fn set_views(&mut self, app: u64, views: Vec<View>) -> Result<(), Error> {
        let app = self.app_mut(app)?;
        if views.len() > 30 || views.iter().enumerate().any(|(i, v)| v.name.trim().is_empty() || v.name.len() > 64 || views[..i].iter().any(|w| w.name == v.name)) {
            return Err(invalid("at most 30 views with different names"));
        }
        let known = |field: &str| field == STATUS || app.fields.iter().any(|f| f.code == field);
        for v in &views {
            if v.filters.len() > 10 || v.filters.iter().any(|f| !known(&f.field) || f.value.len() > 600) || v.sort.as_deref().is_some_and(|s| !known(s)) {
                return Err(invalid(format!("view {}: unknown field, too many conditions or too long a value", v.name)));
            }
        }
        app.views = views;
        Ok(())
    }
}
