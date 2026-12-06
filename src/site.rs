//! ホームページ(サイト)の保存。ページとブロックの内容だけを持ち、HTML は画面側で組み立てる。
//! Website storage: pages made of blocks. Markup is built in the browser; only data is kept here.
use crate::sheet::Provider;
use crate::store::{invalid, Data, Error};
use serde::{Deserialize, Serialize};

const MAX_SITES: usize = 50;
const MAX_PAGES: usize = 30;
const MAX_BLOCKS: usize = 100;
const MAX_ITEMS: usize = 30;
const MAX_CONTENT: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Hero,
    Heading,
    Text,
    Image,
    Button,
    List,
    Table,
    Cards,
    /// 写真と文章の2列(狭い画面では縦に並ぶ)
    Split,
    /// よくある質問(押すと答えが開く)
    Faq,
    /// 写真を並べる。公開ページでは押すと大きく見える
    Gallery,
    /// 住所と、地図で開くボタン(地図は埋め込まない)
    Map,
    /// お知らせ。項目の `title` が日付、`text` が内容
    News,
    /// ご利用の流れ。番号つきで上から順に並べる
    Steps,
    Video,
    Contact,
    /// アプリのレコードを表にする(書き出した時点の内容)
    Records,
    /// アプリへの登録フォーム(項目はアプリから作る)
    Entry,
    /// 登録データの一覧と、削除ボタン
    Board,
    Divider,
    Spacer,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Item {
    pub title: String,
    pub text: String,
    pub media: u64,
    pub link: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub kind: Kind,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub media: u64,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub align: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub background: String,
    /// 画像の幅(%)か、余白の高さ(点)
    #[serde(default)]
    pub size: u16,
    #[serde(default)]
    pub provider: Option<Provider>,
    #[serde(default)]
    pub video: String,
    #[serde(default)]
    pub app: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// ファイル名になる。最初のページは `index.html`
    pub slug: String,
    pub title: String,
    /// 検索や共有で出る説明
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub accent: String,
    pub background: String,
    pub text: String,
    pub font: String,
    pub width: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    pub theme: Theme,
    #[serde(default)]
    pub footer: String,
    /// タブに出る小さな絵の写真の番号
    #[serde(default, skip_serializing_if = "is_zero")]
    pub icon: u64,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub id: u64,
    pub name: String,
    pub revision: u64,
    pub content: Content,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn is_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s.bytes().skip(1).all(|b| b.is_ascii_hexdigit())
}

/// 書き出したページに置いても安全なリンクだけを受け付ける。
fn is_link(s: &str) -> bool {
    s.is_empty() || s.len() <= 500 && !s.chars().any(|c| c.is_whitespace() || c.is_control()) && ["https://", "http://", "mailto:", "tel:", "page:"].iter().any(|p| s.starts_with(p))
}

fn is_slug(s: &str) -> bool {
    !s.is_empty() && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn check_block(b: &Block) -> Result<(), Error> {
    if b.title.len() > 600 || b.label.len() > 600 || b.text.len() > 20_000 || b.items.len() > MAX_ITEMS {
        return Err(invalid("a block has too much text or too many items"));
    }
    if b.items.iter().any(|i| i.title.len() > 600 || i.text.len() > 6000) {
        return Err(invalid("an item has too much text"));
    }
    if !std::iter::once(&b.link).chain(b.items.iter().map(|i| &i.link)).all(|l| is_link(l)) {
        return Err(invalid("links must start with https:// http:// mailto: tel: or page:"));
    }
    if !matches!(b.align.as_str(), "" | "left" | "center" | "right") || ![&b.color, &b.background].iter().all(|c| c.is_empty() || is_color(c)) || b.size > 400 {
        return Err(invalid("invalid block style"));
    }
    if !b.video.is_empty() && !b.provider.is_some_and(|p| p.accepts(&b.video)) {
        return Err(invalid("invalid video"));
    }
    Ok(())
}

fn check(name: &str, c: &Content) -> Result<(), Error> {
    if name.trim().is_empty() || name.len() > 256 {
        return Err(invalid("site name must be 1 to 256 bytes"));
    }
    let t = &c.theme;
    if ![&t.accent, &t.background, &t.text].iter().all(|v| is_color(v)) || !matches!(t.font.as_str(), "sans-serif" | "serif" | "monospace") || !(320..=1600).contains(&t.width) {
        return Err(invalid("invalid theme"));
    }
    if c.footer.len() > 2000 || c.pages.is_empty() || c.pages.len() > MAX_PAGES {
        return Err(invalid("a site has 1 to 30 pages"));
    }
    for (i, p) in c.pages.iter().enumerate() {
        if !is_slug(&p.slug) || c.pages[..i].iter().any(|q| q.slug == p.slug) || (i > 0 && p.slug == "index") {
            return Err(invalid("page names use a-z, 0-9 and -, must differ, and only the first may be index"));
        }
        if p.title.len() > 600 || p.description.len() > 600 || p.blocks.len() > MAX_BLOCKS {
            return Err(invalid("a page has too many blocks"));
        }
        p.blocks.iter().try_for_each(check_block)?;
    }
    if serde_json::to_vec(c).map_or(true, |v| v.len() > MAX_CONTENT) {
        return Err(invalid("the site is larger than 1 MiB"));
    }
    Ok(())
}

impl Content {
    /// 使っている写真・動画の番号。
    pub fn media(&self) -> impl Iterator<Item = u64> + '_ {
        let blocks = self.pages.iter().flat_map(|p| &p.blocks).flat_map(|b| std::iter::once(b.media).chain(b.items.iter().map(|i| i.media)));
        std::iter::once(self.icon).chain(blocks).filter(|&id| id != 0)
    }

    pub(crate) fn keep_media(&mut self, keep: &dyn Fn(u64) -> bool) {
        if !keep(self.icon) {
            self.icon = 0;
        }
        for b in self.pages.iter_mut().flat_map(|p| &mut p.blocks) {
            for id in std::iter::once(&mut b.media).chain(b.items.iter_mut().map(|i| &mut i.media)) {
                if !keep(*id) {
                    *id = 0;
                }
            }
        }
    }
}

fn missing() -> Error {
    Error { code: "not_found", message: "site not found".into() }
}

impl Data {
    pub fn site(&self, id: u64) -> Result<&Site, Error> {
        self.sites.get(&id).ok_or_else(missing)
    }

    pub fn create_site(&mut self, name: String, content: Content) -> Result<u64, Error> {
        check(&name, &content)?;
        if self.sites.len() >= MAX_SITES {
            return Err(invalid("at most 50 sites"));
        }
        self.last_site += 1;
        let id = self.last_site;
        self.sites.insert(id, Site { id, name, revision: 1, content });
        Ok(id)
    }

    pub fn save_site(&mut self, id: u64, revision: u64, name: String, content: Content) -> Result<u64, Error> {
        check(&name, &content)?;
        let site = self.sites.get_mut(&id).ok_or_else(missing)?;
        if site.revision != revision {
            return Err(Error { code: "aborted", message: "the site was changed elsewhere; reload it".into() });
        }
        site.revision += 1;
        site.name = name;
        site.content = content;
        Ok(site.revision)
    }

    pub fn delete_site(&mut self, id: u64) -> Result<(), Error> {
        self.sites.remove(&id).map(|_| ()).ok_or_else(missing)
    }
}
