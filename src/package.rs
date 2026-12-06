//! アプリ・レコード・表・テンプレートをまとめて書き出し・読み込みする。
//! Export and import of apps, records, sheets and templates as one JSON package.
use crate::media::Media;
use crate::process::{Process, Step};
use crate::sheet::{Cell, Layout};
use crate::site::Content;
use crate::views::View;
use crate::store::{Comment, MAX_COMMENTS, invalid, Data, Error, Field, FieldType, Values};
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<Process>,
    /// `records` と同じ順の、状態・履歴・コメント(どれかがあるときだけ)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<State>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<View>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct State {
    pub status: String,
    pub history: Vec<Step>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Comment>,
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
pub struct SitePackage {
    pub name: String,
    pub content: Content,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sites: Vec<SitePackage>,
    /// 使っている写真・動画の説明(中身は含まない)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media: Vec<Media>,
}

impl Data {
    /// `app` か `sheet` を指定するとその1つ。どちらも無ければ全部。
    pub fn export(&self, app: Option<u64>, sheet: Option<u64>) -> Result<Package, Error> {
        let all = app.is_none() && sheet.is_none();
        let mut package = Package { format: FORMAT.into(), apps: Vec::new(), sheets: Vec::new(), templates: Vec::new(), sites: Vec::new(), media: Vec::new() };
        let apps = match app {
            Some(id) => vec![self.app(id)?],
            None if all => self.apps.values().collect(),
            None => Vec::new(),
        };
        for a in apps {
            let records = a.records.values().map(|r| r.values.clone()).collect();
            let states = if a.process.is_some() || a.records.values().any(|r| !r.comments.is_empty()) {
                a.records.values().map(|r| State { status: r.status.clone(), history: r.history.clone(), comments: r.comments.clone() }).collect()
            } else {
                Vec::new()
            };
            package.apps.push(AppPackage { name: a.name.clone(), fields: a.fields.clone(), records, process: a.process.clone(), states, views: a.views.clone() });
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
        if all {
            package.sites = self.sites.values().map(|s| SitePackage { name: s.name.clone(), content: s.content.clone() }).collect();
        }
        let mut used: std::collections::BTreeSet<u64> = package.sites.iter().flat_map(|s| s.content.media()).collect();
        for s in package.sheets.iter().chain(&package.templates) {
            used.extend(s.cells.values().filter_map(|c| c.control.as_ref()).flat_map(|c| c.media()));
        }
        for a in &package.apps {
            used.extend(a.records.iter().flat_map(|values| Data::record_media(&a.fields, values)));
        }
        package.media = used.iter().filter_map(|id| self.media.get(id).cloned()).collect();
        Ok(package)
    }

    /// すべて新しい番号で追加する(既にあるものは書き換えない)。1つでも誤りがあれば何も変えない
    /// (呼び出し側の `Store::write` が写しを捨てる)。
    pub fn import(&mut self, mut package: Package) -> Result<(usize, usize, usize), Error> {
        if package.format != FORMAT {
            return Err(invalid("not an RKintone package"));
        }
        // 同じ番号でも別の写真・動画を指さないように、ここにある同じものだけ参照を残す
        let same: std::collections::BTreeSet<u64> = package.media.iter().filter(|m| self.media.get(&m.id) == Some(*m)).map(|m| m.id).collect();
        let keep = |id: u64| same.contains(&id);
        for s in package.sheets.iter_mut().chain(&mut package.templates) {
            s.cells.values_mut().filter_map(|c| c.control.as_mut()).for_each(|c| c.keep_media(&keep));
        }
        for a in &mut package.apps {
            for values in &mut a.records {
                let gone: Vec<String> = Data::record_media(&a.fields, values).filter(|id| !keep(*id)).map(|id| id.to_string()).collect();
                for f in a.fields.iter().filter(|f| matches!(f.kind, FieldType::Photo | FieldType::Video)) {
                    if let Some(v) = values.get_mut(&f.code).filter(|v| gone.contains(v)) {
                        *v = "0".into();
                    }
                }
            }
        }
        for s in &mut package.sites {
            s.content.keep_media(&|id| id == 0 || keep(id));
        }
        for s in std::mem::take(&mut package.sites) {
            self.create_site(s.name, s.content)?;
        }
        let counts = (package.apps.len(), package.sheets.len(), package.templates.len());
        for a in package.apps {
            let id = self.create_app(a.name, a.fields)?;
            if !a.states.is_empty() && a.states.len() != a.records.len() {
                return Err(invalid("states must match records"));
            }
            let mut states = a.states.into_iter();
            for values in a.records {
                let record = self.add_record(id, values)?.id;
                if let Some(state) = states.next() {
                    if state.history.len() > 100 || state.status.len() > 64 || state.comments.len() > MAX_COMMENTS || state.comments.iter().any(|c| c.text.len() > 3000 || c.by.len() > 200) {
                        return Err(invalid("a record state is too large"));
                    }
                    if let Some(r) = self.app_mut(id)?.records.get_mut(&record) {
                        r.status = state.status;
                        r.history = state.history;
                        r.comments = state.comments;
                    }
                }
            }
            // 固定の状態を含むので、レコードを入れた後に設定する
            self.set_process(id, a.process)?;
            self.set_views(id, a.views)?;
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
