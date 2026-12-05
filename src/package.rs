//! アプリ・レコード・表・テンプレートをまとめて書き出し・読み込みする。
//! Export and import of apps, records, sheets and templates as one JSON package.
use crate::sheet::{Cell, Layout};
use crate::store::{invalid, Data, Error, Field, Values};
use crate::template::Cells;
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "rkintone-package";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppPackage {
    pub name: String,
    pub fields: Vec<Field>,
    #[serde(default)]
    pub records: Vec<Values>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetPackage {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub cells: Cells,
    #[serde(default, skip_serializing_if = "Layout::is_default")]
    pub layout: Layout,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub format: String,
    #[serde(default)]
    pub apps: Vec<AppPackage>,
    #[serde(default)]
    pub sheets: Vec<SheetPackage>,
    #[serde(default)]
    pub templates: Vec<SheetPackage>,
}

impl Data {
    /// `app` か `sheet` を指定するとその1つ。どちらも無ければ全部。
    pub fn export(&self, app: Option<u64>, sheet: Option<u64>) -> Result<Package, Error> {
        let all = app.is_none() && sheet.is_none();
        let mut package = Package { format: FORMAT.into(), apps: Vec::new(), sheets: Vec::new(), templates: Vec::new() };
        let apps = match app {
            Some(id) => vec![self.app(id)?],
            None if all => self.apps.values().collect(),
            None => Vec::new(),
        };
        for a in apps {
            let records = a.records.values().map(|r| r.values.clone()).collect();
            package.apps.push(AppPackage { name: a.name.clone(), fields: a.fields.clone(), records });
        }
        let sheets = match sheet {
            Some(id) => vec![self.sheet(id)?],
            None if all => self.tabs(),
            None => Vec::new(),
        };
        for s in sheets {
            package.sheets.push(SheetPackage { name: s.name.clone(), color: s.color.clone(), cells: s.cells.clone(), layout: s.layout.clone() });
        }
        if all {
            package.templates = self.templates.values().map(|t| SheetPackage { name: t.name.clone(), color: None, cells: t.cells.clone(), layout: Layout::default() }).collect();
        }
        Ok(package)
    }

    /// すべて新しい番号で追加する(既にあるものは書き換えない)。1つでも誤りがあれば何も変えない
    /// (呼び出し側の `Store::write` が写しを捨てる)。
    pub fn import(&mut self, package: Package) -> Result<(usize, usize, usize), Error> {
        if package.format != FORMAT {
            return Err(invalid("not an RKintone package"));
        }
        let counts = (package.apps.len(), package.sheets.len(), package.templates.len());
        for a in package.apps {
            let id = self.create_app(a.name, a.fields)?;
            for values in a.records {
                self.add_record(id, values)?;
            }
        }
        for s in package.sheets {
            let id = self.create_sheet(s.name)?;
            let cells = s.cells.into_iter().map(|(k, v): (String, Cell)| (k, Some(v))).collect();
            self.update_sheet(id, 1, cells)?;
            self.color_sheet(id, s.color)?;
            self.layout_sheet(id, s.layout)?;
        }
        for t in package.templates {
            let id = self.create_sheet(t.name.clone())?;
            let cells = t.cells.into_iter().map(|(k, v)| (k, Some(v))).collect();
            self.update_sheet(id, 1, cells)?;
            self.save_template(id, t.name)?;
            self.delete_sheet(id)?;
        }
        Ok(counts)
    }
}
