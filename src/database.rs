//! データベース(この保存先全体)の名前と、状態の表示、名前の変更、中身を空にする操作。
//! 初回に既定の名前を自動で付ける。名前はあとから変えられる。
use serde_json::{json, Value};

use crate::store::{invalid, Data, Error};

const MAX_NAME: usize = 80;

impl Data {
    /// 名前がまだ無いデータベースに、既定の名前を付ける(すでにあれば何もしない)
    pub fn ensure_database_name(&mut self, default: &str) {
        if self.database.trim().is_empty() {
            self.database = default.to_string();
        }
    }

    pub fn rename_database(&mut self, name: &str) -> Result<(), Error> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
            return Err(invalid("the database name must be 1 to 80 characters without control characters"));
        }
        self.database = name.to_string();
        Ok(())
    }

    /// 名前と、中身の数(アプリ・レコード・表・サイト・テンプレート)
    pub fn database_info(&self) -> Value {
        json!({
            "name": self.database,
            "apps": self.apps.len(),
            "records": self.apps.values().map(|a| a.records.len()).sum::<usize>(),
            "sheets": self.sheets.len(),
            "sites": self.sites.len(),
            "templates": self.templates.len(),
        })
    }

    /// 中身をすべて消す。いまの名前を打ち込んだときだけ。名前と、番号の続きは残す(サンプルは戻さない)
    pub fn clear_database(&mut self, confirm: &str) -> Result<(), Error> {
        if confirm != self.database {
            return Err(invalid("type the current database name to confirm"));
        }
        self.apps.clear();
        self.sheets.clear();
        self.templates.clear();
        self.sites.clear();
        self.media.clear();
        self.seeded = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_defaulted_renamed_and_checked() {
        let mut d = Data::default();
        d.ensure_database_name("RKintone データベース");
        d.ensure_database_name("other");
        assert_eq!(d.database, "RKintone データベース");
        assert!(d.rename_database("  ").is_err() && d.rename_database(&"あ".repeat(81)).is_err() && d.rename_database("a\nb").is_err());
        d.rename_database(" 会社の顧客 ").unwrap();
        assert_eq!(d.database, "会社の顧客");
        assert!(d.clear_database("違う名前").is_err());
        d.clear_database("会社の顧客").unwrap();
        assert_eq!(d.database_info()["apps"], 0);
    }
}
