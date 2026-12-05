//! 業務テンプレート(組み込み)と、利用者が登録したテンプレート。自動見積もりのサンプル。
//! Built-in business templates, user-registered templates and the sample auto-quotation sheet.
use crate::sheet::{Border, Cell, Format, Layout, Line, ROWS};
use crate::store::{invalid, Data, Error};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Cells = BTreeMap<String, Cell>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub cells: Cells,
}

const SAMPLE_NAME: &str = "自動見積もり";

fn address(column: usize, row: u32) -> String {
    format!("{}{row}", char::from(b'A' + column as u8))
}

fn text(cells: &mut Cells, a: &str, value: &str) {
    cells.entry(a.to_string()).or_default().value = value.to_string();
}

fn title(cells: &mut Cells, value: &str) {
    let cell = cells.entry("A1".into()).or_default();
    cell.value = value.to_string();
    cell.style.size = Some(18);
    cell.style.bold = true;
}

/// 見出し行と、`rows` 行の枠。`formulas` は (列, 式)。式の `#` は行番号になる。
fn table(cells: &mut Cells, top: u32, headings: &[&str], rows: u32, formulas: &[(usize, &str)]) {
    let line = || Some(Border { line: Line::Thin, color: "#000000".into() });
    for row in top..=top + rows {
        for (column, heading) in headings.iter().enumerate() {
            let cell = cells.entry(address(column, row)).or_default();
            (cell.style.top, cell.style.bottom, cell.style.left, cell.style.right) = (line(), line(), line(), line());
            if row == top {
                cell.value = (*heading).to_string();
                cell.style.bold = true;
                cell.style.fill = Some("#ddebf7".into());
            }
        }
        if row > top {
            for (column, formula) in formulas {
                cells.entry(address(*column, row)).or_default().value = formula.replace('#', &row.to_string());
            }
        }
    }
}

/// 合計の行(`label` と式)。
fn total(cells: &mut Cells, row: u32, column: usize, label: &str, formula: &str) {
    let line = || Some(Border { line: Line::Thin, color: "#000000".into() });
    for (c, value) in [(column - 1, label), (column, formula)] {
        let cell = cells.entry(address(c, row)).or_default();
        cell.value = value.to_string();
        cell.style.bold = true;
        (cell.style.top, cell.style.bottom, cell.style.left, cell.style.right) = (line(), line(), line(), line());
    }
}

/// 明細(品名・数量・単価・金額)と、小計・消費税10%・合計を持つ帳票。
fn slip(kind: &str, partner: &str) -> Cells {
    let mut c = Cells::new();
    title(&mut c, kind);
    for (a, v) in [("A3", partner), ("D3", "日付"), ("D4", "番号"), ("A5", "件名")] {
        text(&mut c, a, v);
    }
    table(&mut c, 7, &["品名", "数量", "単価", "金額"], 10, &[(3, "=B#*C#")]);
    total(&mut c, 18, 3, "小計", "=SUM(D8:D17)");
    total(&mut c, 19, 3, "消費税(10%)", "=INT(D18*0.1)");
    total(&mut c, 20, 3, "合計", "=D18+D19");
    text(&mut c, "A22", "備考");
    c
}

/// 記入欄の並び(左に項目名、右に記入)と、その下の表。
fn report(kind: &str, items: &[&str], headings: &[&str], rows: u32) -> Cells {
    let mut c = Cells::new();
    title(&mut c, kind);
    let mut row = 3;
    for item in items {
        text(&mut c, &address(0, row), item);
        row += 1;
    }
    table(&mut c, row + 1, headings, rows, &[]);
    c
}

/// 一覧表。`formulas` を持つ列は自動で計算し、`sum` の列は最後に合計する。
fn ledger(kind: &str, headings: &[&str], formulas: &[(usize, &str)], sum: &[usize]) -> Cells {
    let mut c = Cells::new();
    title(&mut c, kind);
    table(&mut c, 3, headings, 30, formulas);
    for column in sum {
        let letter = char::from(b'A' + *column as u8);
        let cell = c.entry(address(*column, 34)).or_default();
        cell.value = format!("=SUM({letter}4:{letter}33)");
        cell.style.bold = true;
    }
    if !sum.is_empty() {
        text(&mut c, "A34", "合計");
    }
    c
}

/// 単価表から単価と単位を引き、品目と数量を入れるだけで金額・値引き・税・合計が出る見積書。
fn auto_quote() -> Cells {
    let mut c = Cells::new();
    title(&mut c, "御見積書");
    for (a, v) in [("A3", "宛先"), ("A4", "件名"), ("A5", "有効期限"), ("B5", "発行日から30日"), ("D3", "見積日"), ("D4", "見積番号"), ("D5", "発行者"), ("D6", "連絡先"), ("G5", "黄色の欄に入力します。品目を単価表と同じ名前にすると単価が入ります。"), ("G6", "単価表(書き換えて使います)。ここは印刷されません。")] {
        text(&mut c, a, v);
    }
    table(&mut c, 8, &["品目", "単価", "数量", "単位", "金額"], 12, &[
        (1, r#"=IF(A#="","",IFERROR(VLOOKUP(A#,$G$9:$H$28,2,FALSE),""))"#),
        (3, r#"=IF(A#="","",IFERROR(VLOOKUP(A#,$G$9:$I$28,3,FALSE),""))"#),
        (4, r#"=IF(OR(A#="",B#="",C#=""),"",B#*C#)"#),
    ]);
    let prices = [("基本設計", "50000", "式"), ("画面作成", "30000", "画面"), ("データ移行", "40000", "式"), ("操作説明", "20000", "回"), ("保守", "10000", "か月"), ("出張費", "15000", "回")];
    let mut list = Cells::new();
    table(&mut list, 8, &["品目", "単価", "単位"], 20, &[]);
    for (a, cell) in list {
        let moved = format!("{}{}", char::from(a.as_bytes()[0] + 6), &a[1..]);
        c.insert(moved, cell);
    }
    for (row, (name, price, unit)) in (9u32..).zip(prices) {
        text(&mut c, &address(6, row), name);
        text(&mut c, &address(7, row), price);
        text(&mut c, &address(8, row), unit);
    }
    for (row, (name, count)) in (9u32..).zip([("基本設計", "1"), ("画面作成", "3"), ("保守", "12")]) {
        text(&mut c, &address(0, row), name);
        text(&mut c, &address(2, row), count);
    }
    total(&mut c, 21, 4, "小計", "=SUM(E9:E20)");
    total(&mut c, 22, 4, "値引き", "=INT(E21*B22/100)");
    total(&mut c, 23, 4, "消費税", "=INT((E21-E22)*B23/100)");
    total(&mut c, 24, 4, "合計(税込)", "=E21-E22+E23");
    for (a, v) in [("A22", "値引き率(%)"), ("B22", "0"), ("A23", "消費税率(%)"), ("B23", "10"), ("A25", "備考"), ("A26", "消費税と値引きは円未満を切り捨てています。")] {
        text(&mut c, a, v);
    }
    let mut inputs = vec!["B3".to_string(), "B4".into(), "B5".into(), "E3".into(), "E4".into(), "E5".into(), "E6".into(), "B22".into(), "B23".into(), "B25".into()];
    for row in 9..=20 {
        inputs.extend([address(0, row), address(2, row)]);
    }
    for row in 9..=28 {
        inputs.extend([address(6, row), address(7, row), address(8, row)]);
    }
    for a in inputs {
        c.entry(a).or_default().style.fill = Some("#fff2cc".into());
    }
    let yen = (9..=20).flat_map(|r| [address(1, r), address(4, r)]).chain((21..=24).map(|r| address(4, r))).chain((9..=28).map(|r| address(7, r)));
    for a in yen {
        c.entry(a).or_default().style.format = Some(Format::Yen);
    }
    if let Some(cell) = c.get_mut("E24") {
        cell.style.size = Some(16);
        cell.style.fill = Some("#e2efda".into());
    }
    c
}

/// ひな形ごとの列幅と印刷範囲。
fn builtin_layout(template: &str) -> Layout {
    let mut layout = Layout::default();
    if template == "auto_quote" {
        layout.widths = [("A", 220), ("B", 110), ("C", 70), ("D", 90), ("E", 150), ("F", 30), ("G", 160), ("H", 100), ("I", 60)].map(|(c, w)| (c.to_string(), w)).into();
        layout.print = "A1:E26".into();
    }
    layout
}

/// 組み込みのテンプレート (ID, 名前)。
pub const BUILTIN: [(&str, &str); 24] = [
    ("auto_quote", "自動見積もり・見積書"),
    ("daily", "日報"),
    ("sales_daily", "営業日報"),
    ("weekly", "週報"),
    ("quote", "見積書"),
    ("order", "発注書"),
    ("delivery", "納品書"),
    ("invoice", "請求書"),
    ("receipt", "領収書"),
    ("receivable", "売掛金管理"),
    ("payable", "買掛金管理"),
    ("expense", "経費精算"),
    ("cash", "現金出納帳"),
    ("sales", "売上管理"),
    ("budget", "予算実績管理"),
    ("stock", "在庫管理"),
    ("customer", "顧客名簿"),
    ("deal", "案件管理"),
    ("task", "タスク管理"),
    ("attendance", "勤怠表"),
    ("leave", "休暇申請"),
    ("shift", "シフト表"),
    ("minutes", "議事録"),
    ("inquiry", "問い合わせ対応記録"),
];

pub fn builtin(id: &str) -> Option<Cells> {
    Some(match id {
        "auto_quote" => auto_quote(),
        "daily" => report("日報", &["日付", "部署・氏名", "今日の目標", "所感・連絡事項", "明日の予定"], &["開始", "終了", "作業内容", "結果"], 10),
        "sales_daily" => report("営業日報", &["日付", "担当者", "本日の訪問件数", "所感", "明日の予定"], &["時刻", "訪問先", "担当者", "商談内容", "次の行動"], 10),
        "weekly" => report("週報", &["期間", "氏名", "今週の成果", "課題", "来週の予定"], &["曜日", "作業内容", "時間", "備考"], 7),
        "quote" => slip("御見積書", "宛先(御中)"),
        "order" => slip("発注書", "発注先(御中)"),
        "delivery" => slip("納品書", "納品先(御中)"),
        "invoice" => slip("請求書", "請求先(御中)"),
        "receipt" => report("領収書", &["日付", "宛名", "金額(税込)", "但し書き", "発行者"], &["内訳", "税率", "金額", "消費税"], 3),
        "receivable" => ledger("売掛金管理", &["日付", "取引先", "請求番号", "請求額", "入金額", "残高", "入金予定日"], &[(5, "=D#-E#")], &[3, 4, 5]),
        "payable" => ledger("買掛金管理", &["日付", "仕入先", "請求番号", "請求額", "支払額", "残高", "支払期日"], &[(5, "=D#-E#")], &[3, 4, 5]),
        "expense" => ledger("経費精算", &["日付", "申請者", "科目", "内容", "支払先", "金額", "承認"], &[], &[5]),
        "cash" => ledger("現金出納帳", &["日付", "摘要", "科目", "入金", "出金", "増減"], &[(5, "=D#-E#")], &[3, 4, 5]),
        "sales" => ledger("売上管理", &["日付", "取引先", "商品", "数量", "単価", "金額"], &[(5, "=D#*E#")], &[3, 5]),
        "budget" => ledger("予算実績管理", &["科目", "予算", "実績", "差額", "備考"], &[(3, "=B#-C#")], &[1, 2, 3]),
        "stock" => ledger("在庫管理", &["品番", "品名", "前在庫", "入庫", "出庫", "現在庫", "発注点"], &[(5, "=C#+D#-E#")], &[2, 3, 4, 5]),
        "customer" => ledger("顧客名簿", &["会社名", "担当者", "電話", "メール", "住所", "備考"], &[], &[]),
        "deal" => ledger("案件管理", &["案件名", "顧客", "担当", "状態", "金額", "確度(%)", "見込額"], &[(6, "=INT(E#*F#/100)")], &[4, 6]),
        "task" => ledger("タスク管理", &["タスク", "担当", "期限", "優先度", "状態", "備考"], &[], &[]),
        "attendance" => ledger("勤怠表", &["日付", "出勤(時)", "退勤(時)", "休憩(時間)", "勤務時間", "備考"], &[(4, "=C#-B#-D#")], &[3, 4]),
        "leave" => report("休暇申請書", &["申請日", "氏名", "休暇の種類", "理由", "承認者"], &["開始日", "終了日", "日数", "備考"], 3),
        "shift" => ledger("シフト表", &["氏名", "月", "火", "水", "木", "金", "土", "日"], &[], &[]),
        "minutes" => report("議事録", &["会議名", "日時", "場所", "出席者", "決定事項"], &["議題", "内容", "担当", "期限"], 10),
        "inquiry" => ledger("問い合わせ対応記録", &["受付日", "お客様", "内容", "担当", "状態", "完了日"], &[], &[]),
        _ => return None,
    })
}

impl Data {
    /// 初回だけ、自動見積もりのサンプルを登録する。消した後は戻さない。
    pub fn seed(&mut self) -> Result<(), Error> {
        if !self.seeded {
            let id = self.add_sheet(SAMPLE_NAME.into(), auto_quote(), Some("#00b050".into()))?;
            self.layout_sheet(id, builtin_layout("auto_quote"))?;
            self.seeded = true;
        }
        Ok(())
    }

    /// `template` は組み込みの ID か、登録したテンプレートの番号(`user:1`)。
    pub fn sheet_from_template(&mut self, template: &str, name: String) -> Result<u64, Error> {
        let cells = match template.strip_prefix("user:") {
            Some(n) => n.parse().ok().and_then(|n: u64| self.templates.get(&n)).map(|t| t.cells.clone()),
            None => builtin(template),
        };
        let cells = cells.ok_or_else(|| Error { code: "not_found", message: "template not found".into() })?;
        debug_assert!(cells.len() <= ROWS as usize * 26);
        crate::sheet::check_name(&name)?;
        let id = self.add_sheet(name, cells, None)?;
        self.layout_sheet(id, builtin_layout(template))?;
        Ok(id)
    }

    /// 表の内容をテンプレートとして登録する。
    pub fn save_template(&mut self, sheet: u64, name: String) -> Result<u64, Error> {
        crate::sheet::check_name(&name)?;
        if self.templates.len() >= 200 {
            return Err(invalid("too many templates"));
        }
        let cells = self.sheet(sheet)?.cells.clone();
        self.last_template += 1;
        self.templates.insert(self.last_template, Template { name, cells });
        Ok(self.last_template)
    }

    pub fn delete_template(&mut self, id: u64) -> Result<(), Error> {
        self.templates.remove(&id).map(|_| ()).ok_or_else(|| Error { code: "not_found", message: "template not found".into() })
    }
}
