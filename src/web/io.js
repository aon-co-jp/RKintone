"use strict";
// 読み込みと書き出し(Excel .xlsx/.xltx、CSV、RKintone のまとまり)と、テンプレートの画面。
// 外部のライブラリは使わず、ブラウザの機能だけで ZIP と XML を読む。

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
// ── Excel の読み込み ──
const xml = (text) => new DOMParser().parseFromString(text, "application/xml");
const all = (node, tag) => [...node.getElementsByTagNameNS("*", tag)];
const first = (node, tag) => all(node, tag)[0];
const rgb = (node) => { const v = node && node.getAttribute("rgb"); return v && /^[0-9A-Fa-f]{8}$/.test(v) ? "#" + v.slice(2).toLowerCase() : null; };
const LINES = { thin: "thin", hair: "dotted", dotted: "dotted", dashed: "dashed", dashDot: "dashed", mediumDashed: "dashed", medium: "thick", thick: "thick", double: "double" };
// Excel の表示形式番号と書式文字列を、RKintone の形式へ寄せる(合わないものは標準)
function numberFormat(id, code) {
  if (id === 1) return "integer";
  if (id === 2) return "decimal";
  if (id === 3 || id === 4) return "comma";
  if (id === 9 || id === 10) return "percent";
  if (!code || /[ymdhs]/i.test(code.replace(/"[^"]*"|\[[^\]]*\]/g, ""))) return null;
  if (code.includes("¥") || code.includes("￥")) return "yen";
  if (code.includes("%")) return "percent";
  if (code.includes("#,##0")) return "comma";
  return null;
}
const clamp = (v, low, high) => Math.max(low, Math.min(high, Math.round(v)));
// 列幅(文字数)と行高(ポイント)は画面の点へ直す。固定は RKintone の上限まで
function readLayout(doc) {
  const layout = { widths: {}, heights: {}, freeze_rows: 0, freeze_cols: 0 };
  for (const col of all(doc, "col")) {
    const width = Number(col.getAttribute("width"));
    if (!(width > 0) || col.getAttribute("customWidth") !== "1") continue;
    for (let i = Math.max(1, Number(col.getAttribute("min"))); i <= Math.min(COLS, Number(col.getAttribute("max"))); i++) layout.widths[String.fromCharCode(64 + i)] = clamp(width * 7 + 5, 20, 600);
  }
  for (const row of all(doc, "row")) {
    const r = Number(row.getAttribute("r")), height = Number(row.getAttribute("ht"));
    if (row.getAttribute("customHeight") === "1" && height > 0 && r >= 1 && r <= ROWS) layout.heights[r] = clamp(height / 0.75, 16, 400);
  }
  const pane = first(doc, "pane");
  if (pane && /^frozen/.test(pane.getAttribute("state") || "")) {
    layout.freeze_rows = clamp(Number(pane.getAttribute("ySplit") || 0), 0, 10);
    layout.freeze_cols = clamp(Number(pane.getAttribute("xSplit") || 0), 0, 5);
  }
  const merged = [];
  for (const node of all(doc, "mergeCell")) {
    const text = node.getAttribute("ref") || "", [a, b] = text.split(":");
    if (!b || a === b || !isAddress(a) || !isAddress(b) || merged.length >= 200) continue;
    const [r1, c1] = position(a), [r2, c2] = position(b);
    if (r1 <= r2 && c1 <= c2 && !merged.some((m) => m.r1 <= r2 && r1 <= m.r2 && m.c1 <= c2 && c1 <= m.c2)) merged.push({ text, r1, r2, c1, c2 });
  }
  if (merged.length) layout.merges = merged.map((m) => m.text);
  const plainLayout = !merged.length && !Object.keys(layout.widths).length && !Object.keys(layout.heights).length && !layout.freeze_rows && !layout.freeze_cols;
  return plainLayout ? null : layout;
}
function readStyles(doc) {
  const list = (tag, item) => { const parent = first(doc, tag); return parent ? [...parent.children].filter((c) => c.localName === item) : []; };
  const fonts = list("fonts", "font"), fills = list("fills", "fill"), borders = list("borders", "border");
  const codes = new Map(list("numFmts", "numFmt").map((n) => [n.getAttribute("numFmtId"), n.getAttribute("formatCode")]));
  return list("cellXfs", "xf").map((xf) => {
    const s = {}, font = fonts[Number(xf.getAttribute("fontId"))], fill = fills[Number(xf.getAttribute("fillId"))], border = borders[Number(xf.getAttribute("borderId"))];
    const format = numberFormat(Number(xf.getAttribute("numFmtId") || 0), codes.get(xf.getAttribute("numFmtId")));
    if (format) s.format = format;
    if (font) {
      const face = first(font, "name") && first(font, "name").getAttribute("val");
      if (FONTS.includes(face)) s.font = face;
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
    sheets.push({ name: s.getAttribute("name") || "Sheet", cells, layout: readLayout(doc) });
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
async function addSheet(wanted, cells, layout) {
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
    if (layout) await call("Sheets/Layout", { sheet: id, layout });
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
    dropped = book.dropped; found = book.sheets.map((s) => [book.sheets.length > 1 ? s.name : base, s.cells, s.layout]);
  } else if (/\.(csv|tsv|txt)$/.test(lower)) {
    const text = decode(buffer);
    const read = csvCells(lower.endsWith(".tsv") ? text.replace(/\r?\n$/, "").split(/\r?\n/).map((l) => l.split("\t")) : parseCsv(text));
    dropped = read.dropped; found = [[base, read.cells]];
  } else throw new Error("対応していない形式です(.xlsx .xltx .csv .tsv .json) / Unsupported file (.xls is not supported)");
  let last;
  for (const [n, cells, layout] of found.slice(0, 20)) last = await addSheet(n, cells, layout);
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
const XLSX_LINE = { thin: "thin", thick: "thick", double: "double", dashed: "dashed", dotted: "dotted" };
const XLSX_FORMAT = { integer: 1, decimal: 2, comma: 3, yen: 164, percent: 10 };
// マスの書式から styles.xml を作る。戻り値の index(style) がマスの s 属性
function styleSheet(escape) {
  const pool = (first) => { const list = [...first]; return { list, add: (x) => { let i = list.indexOf(x); if (i < 0) i = list.push(x) - 1; return i; } }; };
  const normal = '<font><sz val="11"/><name val="Calibri"/></font>';
  const fonts = pool([normal]), fills = pool(['<fill><patternFill patternType="none"/></fill>', '<fill><patternFill patternType="gray125"/></fill>']);
  const borders = pool(["<border><left/><right/><top/><bottom/><diagonal/></border>"]);
  const plain = '<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>', xfs = pool([plain]);
  const color = (c) => '<color rgb="FF' + c.slice(1).toUpperCase() + '"/>';
  const generic = { "sans-serif": "Arial", serif: "Times New Roman", monospace: "Courier New" };
  const index = (s) => {
    if (!s || !Object.values(s).some(Boolean)) return 0;
    const font = "<font>" + (s.bold ? "<b/>" : "") + (s.italic ? "<i/>" : "") + (s.underline ? "<u/>" : "") + '<sz val="' + (s.size || 11) + '"/>' + (s.color ? color(s.color) : "") + '<name val="' + escape(generic[s.font] || s.font || "Calibri") + '"/></font>';
    const fill = s.fill ? '<fill><patternFill patternType="solid">' + color(s.fill).replace("<color", "<fgColor") + "</patternFill></fill>" : null;
    const edge = (side) => (s[side] ? "<" + side + ' style="' + XLSX_LINE[s[side].line] + '">' + color(s[side].color) + "</" + side + ">" : "<" + side + "/>");
    const border = "<border>" + ["left", "right", "top", "bottom"].map(edge).join("") + "<diagonal/></border>";
    const xf = '<xf numFmtId="' + (XLSX_FORMAT[s.format] || 0) + '" fontId="' + fonts.add(font) + '" fillId="' + (fill ? fills.add(fill) : 0) + '" borderId="' + borders.add(border) + '" xfId="0" applyNumberFormat="1" applyFont="1" applyFill="1" applyBorder="1"' + (s.align ? ' applyAlignment="1"><alignment horizontal="' + s.align + '"/></xf>' : "/>");
    return xfs.add(xf);
  };
  const block = (tag, list) => "<" + tag + ' count="' + list.length + '">' + list.join("") + "</" + tag + ">";
  const text = (main) => '<styleSheet xmlns="' + main + '"><numFmts count="1"><numFmt numFmtId="164" formatCode="&quot;¥&quot;#,##0"/></numFmts>' + block("fonts", fonts.list) + block("fills", fills.list) + block("borders", borders.list) + '<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>' + block("cellXfs", xfs.list) + '<cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>';
  return { index, text };
}
function sheetFrame(layout) {
  const l = layout || {}, x = l.freeze_cols || 0, y = l.freeze_rows || 0;
  let views = "";
  if (x || y) {
    const pane = x && y ? "bottomRight" : y ? "bottomLeft" : "topRight";
    views = '<sheetViews><sheetView workbookViewId="0"><pane' + (x ? ' xSplit="' + x + '"' : "") + (y ? ' ySplit="' + y + '"' : "") + ' topLeftCell="' + name(y, x) + '" activePane="' + pane + '" state="frozen"/></sheetView></sheetViews>';
  }
  const widths = Object.entries(l.widths || {}).sort().map(([c, w]) => { const i = c.charCodeAt(0) - 64; return '<col min="' + i + '" max="' + i + '" width="' + Math.round(((w - 5) / 7) * 100) / 100 + '" customWidth="1"/>'; }).join("");
  return views + (widths ? "<cols>" + widths + "</cols>" : "");
}
function mergeCells(layout) {
  const list = (layout && layout.merges) || [];
  return list.length ? '<mergeCells count="' + list.length + '">' + list.map((m) => '<mergeCell ref="' + m + '"/>').join("") + "</mergeCells>" : "";
}
// 値・式・書式・罫線・列幅・行高・固定・結合を書き出す(フォーム部品は値だけ)
function xlsxParts(title, cells, layout) {
  const escape = (s) => s.replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g, "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  const styles = styleSheet(escape), heights = (layout && layout.heights) || {};
  const rows = new Map(Object.keys(heights).map((r) => [Number(r) - 1, []]));
  for (const a of Object.keys(cells)) { const [r, c] = position(a); if (!rows.has(r)) rows.set(r, []); rows.get(r).push([c, a]); }
  const body = [...rows.keys()].sort((x, y) => x - y).map((r) => '<row r="' + (r + 1) + '"' + (heights[r + 1] ? ' ht="' + heights[r + 1] * 0.75 + '" customHeight="1"' : "") + ">" + rows.get(r).sort((x, y) => x[0] - y[0]).map(([, a]) => {
    const v = cells[a].value || "", n = styles.index(cells[a].style), open = '<c r="' + a + '"' + (n ? ' s="' + n + '"' : "");
    if (v === "") return n ? open + "/>" : "";
    if (v.startsWith("=")) return open + "><f>" + escape(v.slice(1)) + "</f></c>";
    if (/^-?(0|[1-9]\d*)(\.\d+)?$/.test(v)) return open + "><v>" + v + "</v></c>";
    return open + ' t="inlineStr"><is><t xml:space="preserve">' + escape(v) + "</t></is></c>";
  }).join("") + "</row>").join("");
  const head = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>';
  const main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main", rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships", pkg = "http://schemas.openxmlformats.org/package/2006";
  const safe = escape(title.replace(/[\\/?*[\]:]/g, "_").slice(0, 31) || "Sheet1");
  return [
    ["[Content_Types].xml", head + '<Types xmlns="' + pkg + '/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>'],
    ["_rels/.rels", head + '<Relationships xmlns="' + pkg + '/relationships"><Relationship Id="rId1" Type="' + rel + '/officeDocument" Target="xl/workbook.xml"/></Relationships>'],
    ["xl/workbook.xml", head + '<workbook xmlns="' + main + '" xmlns:r="' + rel + '"><sheets><sheet name="' + safe + '" sheetId="1" r:id="rId1"/></sheets></workbook>'],
    ["xl/_rels/workbook.xml.rels", head + '<Relationships xmlns="' + pkg + '/relationships"><Relationship Id="rId1" Type="' + rel + '/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="' + rel + '/styles" Target="styles.xml"/></Relationships>'],
    ["xl/styles.xml", head + styles.text(main)],
    ["xl/worksheets/sheet1.xml", head + '<worksheet xmlns="' + main + '">' + sheetFrame(layout) + "<sheetData>" + body + "</sheetData>" + mergeCells(layout) + "</worksheet>"],
  ];
}
function exportXlsx() {
  used();
  save(tabs[current()].name + ".xlsx", zip(xlsxParts(tabs[current()].name, sheet.cells, sheet.layout)), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet");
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
