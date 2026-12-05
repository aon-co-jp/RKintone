//! 業務アプリのひな形。事務所・店舗・製造と品質管理。
//! Built-in app templates for offices, shops, manufacturing and quality control.
use crate::store::{invalid, Data, Error, Field, FieldType};

/// (番号, 分類, 名前, 項目)。項目は `;` 区切り。`名前!` は必須。
/// `名前:number` `:date` `:photo` `:video` `:choice:A|B` `:calc:式`。
pub const APPS: [(&str, &str, &str, &str); 24] = [
    ("customers", "事務所", "顧客管理", "顧客名!;担当者;電話;メール;住所;区分:choice:見込み|取引中|休止;次回連絡日:date;メモ"),
    ("deals", "事務所", "案件管理", "案件名!;顧客名;担当者;状態:choice:初回|提案中|見積提出|受注|失注;金額:number;確度:number;見込額:calc:round(金額*確度/100);受注予定日:date;メモ"),
    ("tasks", "事務所", "タスク管理", "件名!;担当者;期限:date;優先度:choice:高|中|低;状態:choice:未着手|進行中|完了;内容"),
    ("expenses", "事務所", "経費精算", "日付:date!;申請者!;科目:choice:交通費|会議費|消耗品費|通信費|交際費|その他;内容;金額:number!;領収書:photo;状態:choice:申請中|承認|差戻し|支払済"),
    ("assets", "事務所", "備品管理", "管理番号!;品名!;設置場所;利用者;購入日:date;購入金額:number;状態:choice:使用中|保管|修理中|廃棄;写真:photo"),
    ("visitors", "事務所", "来客受付", "来社日:date!;会社名;氏名!;訪問先;入館時刻;退館時刻;用件"),
    ("approvals", "事務所", "稟議申請", "申請日:date!;申請者!;件名!;内容;金額:number;希望日:date;状態:choice:申請中|承認|却下|保留;決裁者;決裁コメント"),
    ("inquiries", "事務所", "問い合わせ対応", "受付日:date!;お客様!;連絡先;内容!;担当者;状態:choice:未対応|対応中|完了;回答;完了日:date"),
    ("products", "店舗", "商品台帳", "商品コード!;商品名!;分類;売価:number;原価:number;粗利:calc:売価-原価;粗利率:calc:round((売価-原価)*1000/売価)/10;仕入先;写真:photo"),
    ("stock", "店舗", "在庫管理", "日付:date!;商品名!;前在庫:number;入庫:number;出庫:number;在庫:calc:前在庫+入庫-出庫;単価:number;在庫金額:calc:(前在庫+入庫-出庫)*単価;発注点:number;メモ"),
    ("sales", "店舗", "日次売上", "日付:date!;店舗;売上:number!;客数:number;客単価:calc:round(売上/客数);現金:number;キャッシュレス:number;差異:calc:売上-現金-キャッシュレス;天気:choice:晴|曇|雨|雪;メモ"),
    ("reservations", "店舗", "予約管理", "予約日:date!;時刻!;お名前!;電話;人数:number;内容;担当者;状態:choice:予約|来店|取消|無断"),
    ("orders", "店舗", "発注管理", "発注日:date!;仕入先!;品名!;単価:number;数量:number;金額:calc:単価*数量;納期:date;状態:choice:未発注|発注済|入荷済|取消"),
    ("hygiene", "店舗", "衛生点検", "点検日:date!;点検者!;冷蔵庫温度:number;冷凍庫温度:number;手洗い:choice:良|否;清掃:choice:良|否;体調確認:choice:良|否;異常と処置;写真:photo"),
    ("receiving", "製造・品質", "受入検査", "検査日:date!;仕入先!;品番!;ロット番号;受入数:number;検査数:number!;不良数:number;不良率:calc:round(不良数*10000/検査数)/100;判定:choice:合格|不合格|特採;検査者;写真:photo"),
    ("process", "製造・品質", "工程内検査", "検査日:date!;工程!;品番!;ロット番号;規格下限:number;規格上限:number;測定値1:number;測定値2:number;測定値3:number;平均:calc:round((測定値1+測定値2+測定値3)*1000/3)/1000;判定:choice:合格|不合格;検査者"),
    ("shipping", "製造・品質", "出荷検査", "検査日:date!;出荷先!;品番!;ロット番号;出荷数:number;検査数:number;不良数:number;不良率:calc:round(不良数*10000/検査数)/100;判定:choice:出荷可|出荷停止;検査者;梱包写真:photo"),
    ("defects", "製造・品質", "不具合報告", "発生日:date!;品番!;工程;不具合内容!;数量:number;重要度:choice:重大|中|軽微;原因;処置;状態:choice:受付|調査中|対策中|完了;写真:photo;動画:video;報告者"),
    ("capa", "製造・品質", "是正処置", "起票日:date!;不具合番号;問題点!;原因分析;是正処置;予防処置;担当者;期限:date;効果確認日:date;状態:choice:起票|実施中|効果確認|完了"),
    ("equipment", "製造・品質", "設備点検", "点検日:date!;設備名!;点検者!;外観:choice:良|要注意|異常;異音:choice:無|有;油量:choice:良|不足;安全装置:choice:良|異常;所見;写真:photo;次回点検日:date"),
    ("gauges", "製造・品質", "測定器の校正", "管理番号!;測定器名!;使用部署;校正日:date;次回校正日:date!;校正方法:choice:社内|外部;結果:choice:合格|不合格|調整;誤差:number;許容差:number;証明書:photo"),
    ("production", "製造・品質", "生産日報", "日付:date!;ライン!;品番!;計画数:number;生産数:number;不良数:number;良品数:calc:生産数-不良数;達成率:calc:round(生産数*1000/計画数)/10;不良率:calc:round(不良数*10000/生産数)/100;停止分:number;停止理由;記入者"),
    ("nearmiss", "製造・品質", "ヒヤリハット", "発生日:date!;場所!;報告者;状況!;想定される災害:choice:転倒|挟まれ|切れ|落下|火災|感電|その他;可能性:number;重大さ:number;リスク値:calc:可能性*重大さ;対策;写真:photo;状態:choice:未対応|対応中|完了"),
    ("changes", "製造・品質", "変化点管理", "変更日:date!;区分:choice:人|設備|材料|方法;対象工程!;変更内容!;理由;確認方法;確認結果:choice:問題なし|要対応;承認者;状態:choice:申請|承認|確認完了"),
];

fn fields(spec: &str) -> Vec<Field> {
    spec.split(';')
        .map(|entry| {
            let mut parts = entry.splitn(3, ':');
            let name = parts.next().unwrap_or("");
            let mut kind = parts.next().unwrap_or("text");
            let rest = parts.next().unwrap_or("");
            let mut required = false;
            let name = name.strip_suffix('!').inspect(|_| required = true).unwrap_or(name);
            if let Some(k) = kind.strip_suffix('!') {
                (kind, required) = (k, true);
            }
            let (kind, options) = match kind {
                "number" => (FieldType::Number, Vec::new()),
                "date" => (FieldType::Date, Vec::new()),
                "photo" => (FieldType::Photo, Vec::new()),
                "video" => (FieldType::Video, Vec::new()),
                "choice" => (FieldType::Choice, rest.split('|').map(String::from).collect()),
                "calc" => (FieldType::Calc, vec![rest.to_string()]),
                _ => (FieldType::Text, Vec::new()),
            };
            Field { code: name.into(), label: name.into(), kind, required, options }
        })
        .collect()
}

impl Data {
    /// ひな形からアプリを作る。
    pub fn app_from_template(&mut self, template: &str, name: Option<String>) -> Result<u64, Error> {
        let (_, _, title, spec) = APPS.iter().find(|(id, ..)| *id == template).ok_or_else(|| Error { code: "not_found", message: "template not found".into() })?;
        let name = name.unwrap_or_else(|| (*title).into());
        if self.apps.len() >= 200 {
            return Err(invalid("too many apps"));
        }
        self.create_app(name, fields(spec))
    }
}

/// 画面に出す一覧。
pub fn list() -> Vec<(&'static str, &'static str, &'static str, Vec<Field>)> {
    APPS.iter().map(|(id, group, name, spec)| (*id, *group, *name, fields(spec))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_makes_a_valid_app() {
        let mut data = Data::default();
        for (id, ..) in APPS {
            data.app_from_template(id, None).unwrap_or_else(|e| panic!("{id}: {}", e.message));
        }
        assert_eq!(data.apps.len(), 24);
    }
}
