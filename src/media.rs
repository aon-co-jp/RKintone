//! 写真と動画の保存。説明はデータの JSON に、中身は別のフォルダーに置く。
//! 本文は Connect(JSON)で分けて送受信する。
//! Photo and video storage: metadata in the data file, bytes in a separate folder,
//! transferred in chunks over Connect (JSON).
use crate::store::{invalid, Data, Error, FieldType, Store, Values};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Mutex;

pub const MAX_IMAGE: u64 = 10 * 1024 * 1024;
pub const MAX_VIDEO: u64 = 100 * 1024 * 1024;
const MAX_TOTAL: u64 = 1024 * 1024 * 1024;
const MAX_FILES: usize = 1000;
/// 1回に送る・受け取る中身の上限
pub const CHUNK: usize = 768 * 1024;
/// `Media/Append` の本文の上限(base64 と JSON の分を含む)
pub const APPEND_LIMIT: usize = CHUNK / 3 * 4 + 4096;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub id: u64,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub size: u64,
    #[serde(default)]
    pub complete: bool,
}

pub(crate) enum Blobs {
    Memory(Mutex<BTreeMap<u64, Vec<u8>>>),
    Dir(PathBuf),
}

impl Blobs {
    fn read(&self, id: u64, offset: u64, length: usize) -> std::io::Result<Vec<u8>> {
        match self {
            Blobs::Memory(m) => {
                let m = m.lock().unwrap_or_else(|e| e.into_inner());
                let all = m.get(&id).map_or(&[][..], Vec::as_slice);
                let from = (offset as usize).min(all.len());
                Ok(all[from..(from + length).min(all.len())].to_vec())
            }
            Blobs::Dir(dir) => {
                let mut file = std::fs::File::open(dir.join(id.to_string()))?;
                file.seek(SeekFrom::Start(offset))?;
                let mut out = Vec::new();
                file.take(length as u64).read_to_end(&mut out)?;
                Ok(out)
            }
        }
    }

    fn length(&self, id: u64) -> u64 {
        match self {
            Blobs::Memory(m) => m.lock().unwrap_or_else(|e| e.into_inner()).get(&id).map_or(0, |v| v.len() as u64),
            Blobs::Dir(dir) => std::fs::metadata(dir.join(id.to_string())).map_or(0, |m| m.len()),
        }
    }

    /// `offset` から書き込む(途中で失敗した続きは上書きする)。
    fn write(&self, id: u64, offset: u64, bytes: &[u8]) -> std::io::Result<()> {
        match self {
            Blobs::Memory(m) => {
                let mut m = m.lock().unwrap_or_else(|e| e.into_inner());
                let all = m.entry(id).or_default();
                all.truncate(offset as usize);
                all.extend_from_slice(bytes);
                Ok(())
            }
            Blobs::Dir(dir) => {
                std::fs::create_dir_all(dir)?;
                let mut file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(id.to_string()))?;
                file.set_len(offset)?;
                file.seek(SeekFrom::Start(offset))?;
                file.write_all(bytes)?;
                file.sync_all()
            }
        }
    }

    fn remove(&self, id: u64) {
        match self {
            Blobs::Memory(m) => {
                m.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            }
            Blobs::Dir(dir) => {
                let _ = std::fs::remove_file(dir.join(id.to_string()));
            }
        }
    }
}

fn limit(kind: &str) -> Option<u64> {
    match kind {
        "image/png" | "image/jpeg" | "image/gif" | "image/webp" => Some(MAX_IMAGE),
        "video/mp4" | "video/webm" => Some(MAX_VIDEO),
        _ => None,
    }
}

/// 先頭のバイトが、申告した種類と合うか。
fn looks_like(kind: &str, b: &[u8]) -> bool {
    match kind {
        "image/png" => b.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => b.starts_with(&[0xff, 0xd8, 0xff]),
        "image/gif" => b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a"),
        "image/webp" => b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP",
        "video/mp4" => b.len() >= 12 && &b[4..8] == b"ftyp",
        "video/webm" => b.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]),
        _ => false,
    }
}

fn missing() -> Error {
    Error { code: "not_found", message: "media not found".into() }
}

fn disk(e: std::io::Error) -> Error {
    eprintln!("media: {e}");
    Error { code: "internal", message: "could not access the media file".into() }
}

impl Data {
    pub fn media_item(&self, id: u64) -> Result<&Media, Error> {
        self.media.get(&id).ok_or_else(missing)
    }

    fn create_media(&mut self, name: String, kind: String, size: u64) -> Result<u64, Error> {
        if name.trim().is_empty() || name.len() > 256 {
            return Err(invalid("file name must be 1 to 256 bytes"));
        }
        let max = limit(&kind).ok_or_else(|| invalid("only png, jpeg, gif, webp, mp4 and webm are accepted"))?;
        if size == 0 || size > max {
            return Err(invalid(format!("size must be 1 to {max} bytes")));
        }
        if self.media.len() >= MAX_FILES || self.media.values().map(|m| m.size).sum::<u64>() + size > MAX_TOTAL {
            return Err(invalid("media storage is full (1000 files, 1 GiB)"));
        }
        self.last_media += 1;
        let id = self.last_media;
        self.media.insert(id, Media { id, name, kind, size, complete: false });
        Ok(id)
    }

    /// レコードの写真・動画の項目が指す番号。
    pub(crate) fn record_media<'a>(fields: &[crate::store::Field], values: &'a Values) -> impl Iterator<Item = u64> + 'a {
        let codes: Vec<String> = fields.iter().filter(|f| matches!(f.kind, FieldType::Photo | FieldType::Video)).map(|f| f.code.clone()).collect();
        values.iter().filter(move |(code, _)| codes.contains(code)).filter_map(|(_, v)| v.parse().ok())
    }

    /// 表・テンプレート・レコード・サイトのどこからも使われていないものの番号。
    fn unused_media(&self) -> Vec<u64> {
        let cells = self.sheets.values().flat_map(|s| s.cells.values()).chain(self.templates.values().flat_map(|t| t.cells.values()));
        let used: BTreeSet<u64> = cells.filter_map(|c| c.control.as_ref()).flat_map(|c| c.media()).collect();
        let records = self.apps.values().flat_map(|a| a.records.values().flat_map(|r| Data::record_media(&a.fields, &r.values)));
        let sites = self.sites.values().flat_map(|s| s.content.media());
        let used: BTreeSet<u64> = used.into_iter().chain(records).chain(sites).collect();
        self.media.keys().copied().filter(|id| !used.contains(id)).collect()
    }
}

impl Store {
    pub fn create_media(&self, name: String, kind: String, size: u64) -> Result<u64, Error> {
        let id = self.write(|d| d.create_media(name, kind, size))?;
        // 同じ番号の古い中身が残っていても使わない
        self.blobs.remove(id);
        Ok(id)
    }

    /// 続きを追加する。`offset` は受け取り済みの大きさと一致すること。戻り値は受け取った合計。
    pub fn append_media(&self, id: u64, offset: u64, data: &str) -> Result<u64, Error> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(data).map_err(|_| invalid("data is not base64"))?;
        // 同時の追加が混ざらないよう、書き込みの間はデータの鍵を持つ
        self.write(|d| {
            let item = d.media.get_mut(&id).ok_or_else(missing)?;
            if item.complete {
                return Err(invalid("this file is already complete"));
            }
            let have = self.blobs.length(id);
            if offset != have {
                return Err(Error { code: "aborted", message: format!("offset is {have}, not {offset}") });
            }
            let total = offset + bytes.len() as u64;
            if bytes.is_empty() || bytes.len() > CHUNK || total > item.size {
                return Err(invalid("chunk is empty or too large"));
            }
            if offset == 0 && !looks_like(&item.kind, &bytes) {
                return Err(invalid("the content does not match the file type"));
            }
            self.blobs.write(id, offset, &bytes).map_err(disk)?;
            item.complete = total == item.size;
            Ok(total)
        })
    }

    pub fn read_media(&self, id: u64, offset: u64) -> Result<(Media, String), Error> {
        let item = self.read(|d| d.media_item(id).cloned())?;
        if !item.complete {
            return Err(invalid("this file is not complete"));
        }
        let bytes = self.blobs.read(id, offset, CHUNK).map_err(disk)?;
        Ok((item, base64::engine::general_purpose::STANDARD.encode(bytes)))
    }

    pub fn delete_media(&self, id: u64) -> Result<(), Error> {
        self.write(|d| d.media.remove(&id).map(|_| ()).ok_or_else(missing))?;
        self.blobs.remove(id);
        Ok(())
    }

    /// どこからも使われていない写真・動画(送りかけを含む)を消す。
    pub fn prune_media(&self) -> Result<usize, Error> {
        let removed = self.write(|d| {
            let ids = d.unused_media();
            for id in &ids {
                d.media.remove(id);
            }
            Ok(ids)
        })?;
        for id in &removed {
            self.blobs.remove(*id);
        }
        Ok(removed.len())
    }
}
