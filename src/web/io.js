"use strict";
// 読み込みと書き出し(Excel .xlsx/.xltx、CSV、RKintone のまとまり)と、テンプレートの画面。
// 外部のライブラリは使わず、ブラウザの機能だけで ZIP と XML を読む。

function save(fileName, parts, type) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob(parts, { type }));
  link.download = fileName.replace(/[\\/:*?"<>|]/g, "_");
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

// ── ZIP ──
const MAX_UNZIPPED = 20 * 1024 * 1024;
async function unzip(buffer) {
  const view = new DataView(buffer), bytes = new Uint8Array(buffer);
  let end = bytes.length - 22;
  while (end >= 0 && view.getUint32(end, true) !== 0x06054b50) end--;
  if (end < 0) throw new Error("Excel のファイルではありません / Not an .xlsx file");
  const files = new Map();
  let at = view.getUint32(end + 16, true), total = 0;
  for (let n = view.getUint16(end + 10, true); n > 0; n--) {
    const method = view.getUint16(at + 10, true), size = view.getUint32(at + 20, true), length = view.getUint16(at + 28, true);
    const local = view.getUint32(at + 42, true);
    const name = new TextDecoder().decode(bytes.subarray(at + 46, at + 46 + length));
    at += 46 + length + view.getUint16(at + 30, true) + view.getUint16(at + 32, true);
    const start = local + 30 + view.getUint16(local + 26, true) + view.getUint16(local + 28, true);
    const data = bytes.subarray(start, start + size);
    files.set(name, async () => {
      let stream = new Blob([data]).stream();
      if (method === 8) stream = stream.pipeThrough(new DecompressionStream("deflate-raw"));
      else if (method !== 0) throw new Error("対応していない圧縮方式です / Unsupported compression");
      const reader = stream.getReader(), chunks = [];
      for (;;) {
        const { done, value } = await reader.read();
        if (done) break;
        total += value.length;
        if (total > MAX_UNZIPPED) { await reader.cancel(); throw new Error("ファイルが大きすぎます / The file is too large"); }
        chunks.push(value);
      }
      return new Blob(chunks).text();
    });
  }
  return files;
}
const CRC = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
function crc32(bytes) { let c = 0xffffffff; for (const b of bytes) c = CRC[(c ^ b) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function zip(entries) {
  const parts = [], central = [];
  let offset = 0;
  const record = (size, fields) => { const v = new DataView(new ArrayBuffer(size)); for (const [at, value, width] of fields) width === 2 ? v.setUint16(at, value, true) : v.setUint32(at, value, true); return new Uint8Array(v.buffer); };
  for (const [name, text] of entries) {
    const n = new TextEncoder().encode(name), d = new TextEncoder().encode(text), crc = crc32(d);
    const head = record(30, [[0, 0x04034b50], [4, 20, 2], [6, 0x800, 2], [14, crc], [18, d.length], [22, d.length], [26, n.length, 2]]);
    central.push(record(46, [[0, 0x02014b50], [4, 20, 2], [6, 20, 2], [8, 0x800, 2], [16, crc], [20, d.length], [24, d.length], [28, n.length, 2], [42, offset]]), n);
    parts.push(head, n, d);
    offset += head.length + n.length + d.length;
  }
  const size = central.reduce((s, p) => s + p.length, 0);
  return [...parts, ...central, record(22, [[0, 0x06054b50], [8, entries.length, 2], [10, entries.length, 2], [12, size], [16, offset]])];
}

// ── Excel の読み込み ──
const xml = (text) => new DOMParser().parseFromString(text, "application/xml");
const all = (node, tag) => [...node.getElementsByTagNameNS("*", tag)];
const first = (node, tag) => all(node, tag)[0];
const rgb = (node) => { const v = node && node.getAttribute("rgb"); return v && /^[0-9A-Fa-f]{8}$/.test(v) ? "#" + v.slice(2).toLowerCase() : null; };
const LINES = { thin: "thin", hair: "dotted", dotted: "dotted", dashed: "dashed", dashDot: "dashed", mediumDashed: "dashed", medium: "thick", thick: "thick", double: "double" };
function readStyles(doc) {
  const list = (tag, item) => { const parent = first(doc, tag); return parent ? [...parent.children].filter((c) => c.localName === item) : []; };
  const fonts = list("fonts", "font"), fills = list("fills", "fill"), borders = list("borders", "border");
  return list("cellXfs", "xf").map((xf) => {
    const s = {}, font = fonts[Number(xf.getAttribute("fontId"))], fill = fills[Number(xf.getAttribute("fillId"))], border = borders[Number(xf.getAttribute("borderId"))];
    if (font) {
      if (first(font, "b")) s.bold = true;
      if (first(font, "i")) s.italic = true;
      if (first(font, "u")) s.underline = true;
      const size = first(font, "sz") && Math.round(Number(first(font, "sz").getAttribute("val")));
      if (size >= 6 && size <= 72 && size !== 11) s.size = size;
      const color = rgb(first(font, "color"));
      if (color && color !== "#000000") s.color = color;
    }
    const pattern = fill && first(fill, "patternFill");
    if (pattern && pattern.getAttribute("patternType") === "solid") { const color = rgb(first(pattern, "fgColor")); if (color) s.fill = color; }
    if (border) for (const side of ["top", "right", "bottom", "left"]) {
      const e = [...border.children].find((c) => c.localName === side), line = e && LINES[e.getAttribute("style")];
      if (line) s[side] = { line, color: rgb(first(e, "color")) || "#000000" };
    }
    const align = first(xf, "alignment"), h = align && align.getAttribute("horizontal");
    if (["left", "center", "right"].includes(h)) s.align = h;
    return s;
  });
}
async function readXlsx(buffer) {
  const files = await unzip(buffer);
  const part = async (path) => (files.has(path) ? xml(await files.get(path)()) : null);
  const book = await part("xl/workbook.xml"), rels = await part("xl/_rels/workbook.xml.rels");
  if (!book || !rels) throw new Error("Excel のブックではありません / Not a workbook");
  const shared = await part("xl/sharedStrings.xml"), styleDoc = await part("xl/styles.xml");
  const plain = (node) => all(node, "t").filter((t) => t.parentNode.localName !== "rPh").map((t) => t.textContent).join("");
  const strings = shared ? all(shared, "si").map(plain) : [];
  const styles = styleDoc ? readStyles(styleDoc) : [];
  const targets = new Map(all(rels, "Relationship").map((r) => [r.getAttribute("Id"), r.getAttribute("Target")]));
  const sheets = [];
  let dropped = 0;
  for (const s of all(book, "sheet")) {
    const id = s.getAttributeNS("http://schemas.openxmlformats.org/officeDocument/2006/relationships", "id");
    const target = targets.get(id) || "";
    const doc = await part(target.startsWith("/") ? target.slice(1) : "xl/" + target);
    if (!doc) continue;
    const cells = {};
    for (const c of all(doc, "c")) {
      const a = c.getAttribute("r") || "", type = c.getAttribute("t"), v = first(c, "v"), f = first(c, "f");
      let value = v ? v.textContent : "";
      if (type === "s") value = strings[Number(value)] || "";
      else if (type === "inlineStr") value = plain(c);
      else if (type === "b") value = value === "1" ? "TRUE" : "";
      if (f && f.textContent) value = "=" + f.textContent;
      const style = styles[Number(c.getAttribute("s") || 0)] || {};
      if (!value && !Object.keys(style).length) continue;
      if (!isAddress(a)) { dropped++; continue; }
      cells[a] = { value: value.slice(0, 1000), style };
    }
    sheets.push({ name: s.getAttribute("name") || "Sheet", cells });
  }
  return { sheets, dropped };
}

// ── CSV ──
function parseCsv(text) {
  const rows = [];
  let row = [], cell = "", quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) { if (c !== '"') cell += c; else if (text[i + 1] === '"') { cell += '"'; i++; } else quoted = false; }
    else if (c === '"' && cell === "") quoted = true;
    else if (c === ",") { row.push(cell); cell = ""; }
    else if (c === "\n") { row.push(cell); rows.push(row); row = []; cell = ""; }
    else if (c !== "\r") cell += c;
  }
  if (quoted) throw new Error("CSV の引用符が閉じていません / Unclosed quote");
  if (cell !== "" || row.length) { row.push(cell); rows.push(row); }
  return rows;
}
function decode(buffer) {
  try { return new TextDecoder("utf-8", { fatal: true }).decode(buffer); }
  catch { return new TextDecoder("shift_jis", { fatal: true }).decode(buffer); }
}
function csvCells(rows) {
  const cells = {};
  let dropped = 0;
  rows.forEach((row, r) => row.forEach((value, c) => {
    if (value === "") return;
    if (r >= ROWS || c >= COLS) { dropped++; return; }
    // 読み込んだ値は式として扱わない
    cells[name(r, c)] = { value: (value.startsWith("=") ? "'" + value : value).slice(0, 1000), style: {} };
  }));
  return { cells, dropped };
}

// ── 読み込んだ内容を新しい表にする。1回の本文が大きくならないように分けて送る ──
function sheetName(wanted) {
  const base = wanted.slice(0, 60) || "Sheet";
  return tabs.some((t) => t.name === base) ? unused(base + " ") : base;
}
async function addSheet(wanted, cells) {
  const { sheet: id } = await call("Sheets/Create", { name: sheetName(wanted) });
  let revision = 1, batch = {}, size = 0;
  const flush = async () => { if (size) revision = (await call("Sheets/Update", { sheet: id, revision, cells: batch })).revision; batch = {}; size = 0; };
  try {
    for (const [a, cell] of Object.entries(cells)) {
      const bytes = new TextEncoder().encode(JSON.stringify(cell)).length + 12;
      if (size + bytes > 40000) await flush();
      batch[a] = cell; size += bytes;
    }
    await flush();
  } catch (e) {
    await call("Sheets/Delete", { sheet: id }).catch(() => {});
    throw e;
  }
  tabs.push({ sheet: id, name: sheetName(wanted) });
  return id;
}
async function importFile(file) {
  if (file.size > 3 * 1024 * 1024) throw new Error("3MB までです / Up to 3 MB");
  const buffer = await file.arrayBuffer(), lower = file.name.toLowerCase(), base = file.name.replace(/\.[^.]*$/, "");
  await saving;
  if (lower.endsWith(".json")) {
    const added = await call("Data/Import", { package: JSON.parse(decode(buffer)) });
    await list(); await templates();
    return say("読み込みました / Imported: アプリ " + added.apps + "、表 " + added.sheets + "、テンプレート " + added.templates);
  }
  let found, dropped;
  if (/\.(xlsx|xlsm|xltx|xltm)$/.test(lower)) {
    const book = await readXlsx(buffer);
    dropped = book.dropped; found = book.sheets.map((s) => [book.sheets.length > 1 ? s.name : base, s.cells]);
  } else if (/\.(csv|tsv|txt)$/.test(lower)) {
    const text = decode(buffer);
    const read = csvCells(lower.endsWith(".tsv") ? text.replace(/\r?\n$/, "").split(/\r?\n/).map((l) => l.split("\t")) : parseCsv(text));
    dropped = read.dropped; found = [[base, read.cells]];
  } else throw new Error("対応していない形式です(.xlsx .xltx .csv .tsv .json) / Unsupported file (.xls is not supported)");
  let last;
  for (const [n, cells] of found.slice(0, 20)) last = await addSheet(n, cells);
  await list(last);
  say("読み込みました / Imported " + Math.min(found.length, 20) + " 表" + (dropped ? "。範囲外(Z列・200行より先)の " + dropped + " マスは読み込んでいません / cells outside A-Z, 200 rows were skipped" : ""));
}

// ── 書き出し ──
const stamp = () => new Date().toISOString().slice(0, 10);
async function exportPackage(only) {
  await saving;
  const { package: data } = await call("Data/Export", only);
  save("rkintone-" + stamp() + ".json", [JSON.stringify(data)], "application/json");
}
function used() {
  const out = Object.keys(sheet.cells).map(position);
  if (!out.length) throw new Error("書き出す内容がありません / Nothing to export");
  return [Math.max(...out.map((p) => p[0])), Math.max(...out.map((p) => p[1]))];
}
function exportCsv() {
  const [rows, cols] = used(), lines = [];
  for (let r = 0; r <= rows; r++) lines.push(Array.from({ length: cols + 1 }, (_, c) => {
    let v = display(name(r, c));
    if (/^[=+\-@\t\r]/.test(v) && Number.isNaN(Number(v))) v = "'" + v;
    return /[",\r\n]/.test(v) ? '"' + v.replace(/"/g, '""') + '"' : v;
  }).join(","));
  save(tabs[current()].name + ".csv", ["﻿", lines.join("\r\n") + "\r\n"], "text/csv");
}
// 値と式を書き出す(書式と罫線は含まない)
function xlsxParts(title, cells) {
  const escape = (s) => s.replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g, "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  const rows = new Map();
  for (const a of Object.keys(cells)) { const [r, c] = position(a); if (!rows.has(r)) rows.set(r, []); rows.get(r).push([c, a]); }
  const body = [...rows.keys()].sort((x, y) => x - y).map((r) => '<row r="' + (r + 1) + '">' + rows.get(r).sort((x, y) => x[0] - y[0]).map(([, a]) => {
    const v = cells[a].value || "";
    if (v === "") return "";
    if (v.startsWith("=")) return '<c r="' + a + '"><f>' + escape(v.slice(1)) + "</f></c>";
    if (/^-?(0|[1-9]\d*)(\.\d+)?$/.test(v)) return '<c r="' + a + '"><v>' + v + "</v></c>";
    return '<c r="' + a + '" t="inlineStr"><is><t xml:space="preserve">' + escape(v) + "</t></is></c>";
  }).join("") + "</row>").join("");
  const head = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>';
  const main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main", rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships", pkg = "http://schemas.openxmlformats.org/package/2006";
  const safe = escape(title.replace(/[\\/?*[\]:]/g, "_").slice(0, 31) || "Sheet1");
  return [
    ["[Content_Types].xml", head + '<Types xmlns="' + pkg + '/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>'],
    ["_rels/.rels", head + '<Relationships xmlns="' + pkg + '/relationships"><Relationship Id="rId1" Type="' + rel + '/officeDocument" Target="xl/workbook.xml"/></Relationships>'],
    ["xl/workbook.xml", head + '<workbook xmlns="' + main + '" xmlns:r="' + rel + '"><sheets><sheet name="' + safe + '" sheetId="1" r:id="rId1"/></sheets></workbook>'],
    ["xl/_rels/workbook.xml.rels", head + '<Relationships xmlns="' + pkg + '/relationships"><Relationship Id="rId1" Type="' + rel + '/worksheet" Target="worksheets/sheet1.xml"/></Relationships>'],
    ["xl/worksheets/sheet1.xml", head + '<worksheet xmlns="' + main + '"><sheetData>' + body + "</sheetData></worksheet>"],
  ];
}
function exportXlsx() {
  used();
  save(tabs[current()].name + ".xlsx", zip(xlsxParts(tabs[current()].name, sheet.cells)), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet");
}

// ── テンプレート ──
async function templates() {
  const data = await call("Templates/List", {});
  const group = (label, items) => { const g = document.createElement("optgroup"); g.label = label; g.append(...items.map((t) => new Option(t.name, t.id))); return g; };
  $("template").replaceChildren(new Option("テンプレートを選ぶ / Choose a template", ""), group("業務テンプレート / Built-in", data.builtin), group("登録したテンプレート / Yours", data.user));
}
async function useTemplate() {
  const select = $("template"), id = select.value;
  if (!id) return say("テンプレートを選んでください / Choose a template");
  const label = select.selectedOptions[0].textContent;
  await saving;
  const { sheet: made } = await call("Templates/Use", { template: id, name: sheetName(label) });
  await list(made);
}
async function registerTemplate() {
  if (!needSheet()) return;
  const a = await ask("テンプレートに登録 / Save as template", [["テンプレート名 / Name", tabs[current()].name]]);
  if (!a) return;
  await saving;
  await call("Templates/Save", { sheet: sheet.sheet, name: a[0] });
  await templates();
  say("登録しました / Saved");
}
async function removeTemplate() {
  const id = $("template").value;
  if (!id.startsWith("user:")) return say("登録したテンプレートを選んでください / Choose one of your templates");
  const label = $("template").selectedOptions[0].textContent;
  const a = await ask("削除すると戻せません。名前を入れると削除します / Type the name to delete: " + label, [["名前 / Name", ""]]);
  if (!a || a[0] !== label) return;
  await call("Templates/Delete", { id: Number(id.slice(5)) });
  await templates();
}

$("usetemplate").onclick = () => run(useTemplate);
$("savetemplate").onclick = () => run(registerTemplate);
$("deletetemplate").onclick = () => run(removeTemplate);
$("importfile").onchange = (e) => { const file = e.target.files[0]; if (file) run(() => importFile(file)); e.target.value = ""; };
$("exportxlsx").onclick = () => run(() => { if (needSheet()) exportXlsx(); });
$("exportcsv").onclick = () => run(() => { if (needSheet()) exportCsv(); });
$("exportsheet").onclick = () => run(() => needSheet() && exportPackage({ sheet: sheet.sheet }));
$("exportall").onclick = () => run(() => exportPackage({}));
$("token").addEventListener("change", () => run(templates));
run(templates);
