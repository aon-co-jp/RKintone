//! 表(マス目)の保存。値・書式・罫線・フォーム部品を、セルごとに持つ。
//! Spreadsheet storage: value, style, borders and form controls per cell.
use crate::store::{invalid, Data, Error};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ROWS: u32 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Line {
    Thin,
    Thick,
    Double,
    Dashed,
    Dotted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Border {
    pub line: Line,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
    Right,
}

/// 数の表示形式(保存する値は変えない)。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Integer,
    Decimal,
    Comma,
    Yen,
    Percent,
}

/// 列幅・行高(画面の点)と、上と左の固定。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Layout {
    pub widths: BTreeMap<String, u16>,
    pub heights: BTreeMap<u32, u16>,
    pub freeze_rows: u8,
    pub freeze_cols: u8,
    /// 印刷範囲の初期値(例 `A1:E26`)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub print: String,
    /// 結合したマス(例 `A1:C2`)。重ならない。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<String>,
    /// 条件付き書式。後ろのものほど優先する。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
    /// 表の下に置いたグラフ
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub charts: Vec<Chart>,
    /// 初期のマス目の線を隠す(罫線を引いたマスの線は残る)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hide_grid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartKind {
    Bar,
    Line,
    Pie,
}

/// グラフは範囲と形だけを持ち、中身は表の今の値から描く。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    pub range: String,
    pub kind: ChartKind,
}

/// 条件に合うマスの見た目を変える。条件は絞り込みと同じ書き方(含む文字、`>100` `=済` `<>0`)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub range: String,
    pub when: String,
    #[serde(default)]
    pub fill: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub bold: bool,
}

/// `A1:B5` のような範囲(1マスは `A1:A1`)。
fn is_range(text: &str) -> bool {
    text.split_once(':').is_some_and(|(a, b)| a == b && is_address(a)) || area(text).is_some()
}

impl Rule {
    fn valid(&self) -> bool {
        is_range(&self.range) && !self.when.is_empty() && self.when.len() <= 200 && [&self.fill, &self.color].iter().all(|c| c.is_empty() || is_color(c))
    }
}

impl Layout {
    pub fn is_default(&self) -> bool {
        *self == Layout::default()
    }

    fn check(&self) -> Result<(), Error> {
        let column = |k: &String| k.len() == 1 && k.as_bytes()[0].is_ascii_uppercase();
        if !self.widths.iter().all(|(k, w)| column(k) && (20..=600).contains(w)) {
            return Err(invalid("column width must be 20 to 600 for columns A to Z"));
        }
        if !self.heights.iter().all(|(r, h)| (1..=ROWS).contains(r) && (16..=400).contains(h)) {
            return Err(invalid("row height must be 16 to 400"));
        }
        if !self.print.is_empty() && !self.print.split_once(':').is_some_and(|(a, b)| is_address(a) && is_address(b)) {
            return Err(invalid("print range must look like A1:E26"));
        }
        if self.charts.len() > 12 || !self.charts.iter().all(|c| is_range(&c.range)) {
            return Err(invalid("at most 12 charts, each with a range like A1:B5"));
        }
        if self.rules.len() > 50 || !self.rules.iter().all(Rule::valid) {
            return Err(invalid("at most 50 rules, each with a range like A1:B2, a condition and colors like #aabbcc"));
        }
        if self.merges.len() > 200 {
            return Err(invalid("at most 200 merged ranges"));
        }
        let mut areas: Vec<[u32; 4]> = Vec::new();
        for text in &self.merges {
            let area = area(text).ok_or_else(|| invalid("a merged range must look like A1:C2 and cover two cells or more"))?;
            if areas.iter().any(|a| a[0] <= area[1] && area[0] <= a[1] && a[2] <= area[3] && area[2] <= a[3]) {
                return Err(invalid("merged ranges must not overlap"));
            }
            areas.push(area);
        }
        if self.freeze_rows > 10 || self.freeze_cols > 5 {
            return Err(invalid("freeze at most 10 rows and 5 columns"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Style {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u8>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<Border>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<Border>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Border>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<Border>,
}

/// マスに置くフォーム部品。状態はマスの値に入る。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Control {
    /// 値は `TRUE` か空
    Checkbox,
    /// 同じ `group` の中で1つだけ値が `TRUE`
    Radio { group: String },
    Slider { min: f64, max: f64, step: f64 },
    /// 押すと `target` のマスに `amount` を足す。任意のプログラムは実行しない。
    Button { label: String, target: String, amount: f64 },
    /// アップロードした写真
    Photo { media: u64 },
    /// アップロードした動画。`poster` は表に出す写真
    Video {
        media: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        poster: Option<u64>,
    },
    /// 動画サイトの動画。URL そのものは保存せず、サイトと番号だけを持つ
    Link {
        provider: Provider,
        video: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        poster: Option<u64>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Youtube,
    Vimeo,
    Niconico,
}

impl Provider {
    pub(crate) fn accepts(self, id: &str) -> bool {
        let digits = |s: &str| !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_digit());
        match self {
            Provider::Youtube => id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
            Provider::Vimeo => digits(id),
            Provider::Niconico => ["sm", "so", "nm"].iter().any(|p| id.strip_prefix(p).is_some_and(digits)),
        }
    }
}

impl Control {
    /// 使えない番号を 0(存在しない)に置き換える。表紙は外す。
    pub(crate) fn keep_media(&mut self, keep: &dyn Fn(u64) -> bool) {
        let check = |id: &mut u64| {
            if !keep(*id) {
                *id = 0;
            }
        };
        match self {
            Control::Photo { media } => check(media),
            Control::Video { media, poster } => {
                check(media);
                *poster = poster.filter(|p| keep(*p));
            }
            Control::Link { poster, .. } => *poster = poster.filter(|p| keep(*p)),
            _ => {}
        }
    }

    /// この部品が使うアップロード済みの番号。
    pub fn media(&self) -> Vec<u64> {
        match self {
            Control::Photo { media } => vec![*media],
            Control::Video { media, poster } => std::iter::once(*media).chain(*poster).collect(),
            Control::Link { poster, .. } => poster.iter().copied().collect(),
            _ => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Cell {
    pub value: String,
    pub style: Style,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control: Option<Control>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sheet {
    pub id: u64,
    pub name: String,
    pub revision: u64,
    #[serde(default)]
    pub cells: BTreeMap<String, Cell>,
    /// 下の見出しの並び順
    #[serde(default)]
    pub order: u32,
    /// 下の見出しの色
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Layout::is_default")]
    pub layout: Layout,
}

/// 画面で選べる書体(CSS に任意の文字列を入れさせない)。
pub const FONTS: [&str; 8] = ["sans-serif", "serif", "monospace", "Meiryo", "Yu Gothic", "Yu Mincho", "Arial", "Times New Roman"];

/// `A1` から `Z200` まで。
fn is_address(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(column) = chars.next() else { return false };
    let row = chars.as_str();
    column.is_ascii_uppercase()
        && !row.starts_with('0')
        && row.bytes().all(|b| b.is_ascii_digit())
        && row.parse::<u32>().is_ok_and(|r| (1..=ROWS).contains(&r))
}

/// `A1:C2` を [上の行, 下の行, 左の列, 右の列] にする。左上から右下の順で、2マス以上。
fn area(text: &str) -> Option<[u32; 4]> {
    let (a, b) = text.split_once(':')?;
    let cell = |s: &str| is_address(s).then(|| (s[1..].parse::<u32>().unwrap_or(0), u32::from(s.as_bytes()[0])));
    let ((r1, c1), (r2, c2)) = (cell(a)?, cell(b)?);
    (r1 <= r2 && c1 <= c2 && a != b).then_some([r1, r2, c1, c2])
}

fn is_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s.bytes().skip(1).all(|b| b.is_ascii_hexdigit())
}

fn check_cell(address: &str, cell: &Cell) -> Result<(), Error> {
    let bad = |what: &str| Err(invalid(format!("cell {address}: invalid {what}")));
    if !is_address(address) {
        return bad("address");
    }
    if cell.value.len() > 4096 {
        return bad("value (too long)");
    }
    let s = &cell.style;
    if s.font.as_deref().is_some_and(|f| !FONTS.contains(&f)) {
        return bad("font");
    }
    if s.size.is_some_and(|n| !(6..=72).contains(&n)) {
        return bad("size");
    }
    let borders = [&s.top, &s.right, &s.bottom, &s.left];
    let mut colors = borders.iter().filter_map(|b| b.as_ref().map(|b| &b.color)).chain(s.color.iter()).chain(s.fill.iter());
    if !colors.all(|c| is_color(c)) {
        return bad("color");
    }
    match &cell.control {
        None | Some(Control::Checkbox) => {}
        Some(Control::Radio { group }) if !group.is_empty() && group.len() <= 64 => {}
        Some(Control::Slider { min, max, step }) if min.is_finite() && max.is_finite() && step.is_finite() && min < max && *step > 0.0 => {}
        Some(Control::Button { label, target, amount }) if label.len() <= 64 && is_address(target) && amount.is_finite() => {}
        // 番号の先が無い場合は、画面で「見つからない」と出す(別の環境への読み込みのため)
        Some(Control::Photo { .. } | Control::Video { .. }) => {}
        Some(Control::Link { provider, video, .. }) if provider.accepts(video) => {}
        Some(_) => return bad("control"),
    }
    Ok(())
}

pub(crate) fn check_name(name: &str) -> Result<(), Error> {
    if name.trim().is_empty() || name.len() > 256 {
        return Err(invalid("sheet name must be 1 to 256 bytes"));
    }
    Ok(())
}

fn missing() -> Error {
    Error { code: "not_found", message: "sheet not found".into() }
}

impl Data {
    pub fn sheet(&self, id: u64) -> Result<&Sheet, Error> {
        self.sheets.get(&id).ok_or_else(missing)
    }

    pub fn create_sheet(&mut self, name: String) -> Result<u64, Error> {
        check_name(&name)?;
        self.add_sheet(name, BTreeMap::new(), None)
    }

    pub(crate) fn add_sheet(&mut self, name: String, cells: BTreeMap<String, Cell>, color: Option<String>) -> Result<u64, Error> {
        if self.sheets.len() >= 200 {
            return Err(invalid("too many sheets"));
        }
        self.last_sheet += 1;
        let id = self.last_sheet;
        let order = self.sheets.values().map(|s| s.order + 1).max().unwrap_or(0);
        self.sheets.insert(id, Sheet { id, name, revision: 1, cells, order, color, layout: Layout::default() });
        Ok(id)
    }

    /// 見出しの並び順の一覧。
    pub fn tabs(&self) -> Vec<&Sheet> {
        let mut list: Vec<&Sheet> = self.sheets.values().collect();
        list.sort_by_key(|s| (s.order, s.id));
        list
    }

    pub fn rename_sheet(&mut self, id: u64, name: String) -> Result<(), Error> {
        check_name(&name)?;
        self.sheets.get_mut(&id).ok_or_else(missing)?.name = name;
        Ok(())
    }

    pub fn color_sheet(&mut self, id: u64, color: Option<String>) -> Result<(), Error> {
        if color.as_deref().is_some_and(|c| !is_color(c)) {
            return Err(invalid("invalid color"));
        }
        self.sheets.get_mut(&id).ok_or_else(missing)?.color = color;
        Ok(())
    }

    pub fn layout_sheet(&mut self, id: u64, layout: Layout) -> Result<(), Error> {
        layout.check()?;
        self.sheets.get_mut(&id).ok_or_else(missing)?.layout = layout;
        Ok(())
    }

    /// 見出しを左から `to` 番目(0始まり)へ動かす。
    pub fn move_sheet(&mut self, id: u64, to: usize) -> Result<(), Error> {
        self.sheet(id)?;
        let mut ids: Vec<u64> = self.tabs().iter().map(|s| s.id).filter(|&i| i != id).collect();
        ids.insert(to.min(ids.len()), id);
        for (order, i) in (0u32..).zip(ids) {
            if let Some(s) = self.sheets.get_mut(&i) {
                s.order = order;
            }
        }
        Ok(())
    }

    pub fn copy_sheet(&mut self, id: u64, name: String) -> Result<u64, Error> {
        check_name(&name)?;
        let source = self.sheet(id)?;
        let (cells, color, layout) = (source.cells.clone(), source.color.clone(), source.layout.clone());
        let copy = self.add_sheet(name, cells, color)?;
        self.layout_sheet(copy, layout)?;
        Ok(copy)
    }

    pub fn delete_sheet(&mut self, id: u64) -> Result<(), Error> {
        self.sheets.remove(&id).map(|_| ()).ok_or_else(missing)
    }

    /// 指定したマスだけを置き換える(`None` は消去)。`revision` が違えば拒否する。
    pub fn update_sheet(&mut self, id: u64, revision: u64, cells: BTreeMap<String, Option<Cell>>) -> Result<u64, Error> {
        let sheet = self.sheets.get_mut(&id).ok_or_else(missing)?;
        if sheet.revision != revision {
            return Err(Error { code: "aborted", message: format!("revision is {}, not {revision}", sheet.revision) });
        }
        for (address, cell) in cells {
            match cell {
                Some(cell) => {
                    check_cell(&address, &cell)?;
                    if cell == Cell::default() {
                        sheet.cells.remove(&address);
                    } else {
                        sheet.cells.insert(address, cell);
                    }
                }
                None => {
                    sheet.cells.remove(&address);
                }
            }
        }
        sheet.revision += 1;
        Ok(sheet.revision)
    }
}
