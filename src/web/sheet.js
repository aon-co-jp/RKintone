"use strict";
const $ = (id) => document.getElementById(id);
const COLS = 26;
const FONTS = ["sans-serif", "serif", "monospace", "Meiryo", "Yu Gothic", "Yu Mincho", "Arial", "Times New Roman"];
const PALETTE = ["#000000", "#ffffff", "#c00000", "#ff0000", "#ffc000", "#ffff00", "#92d050", "#00b050", "#00b0f0", "#0070c0", "#002060", "#7030a0", "#d9d9d9", "#fce4d6", "#fff2cc", "#e2efda", "#ddebf7"];
let sheet = null, anchor = [0, 0], cursor = [0, 0], dragging = false;
const undoStack = [], redoStack = [], tds = [];
let saving = Promise.resolve();
let tabs = [];
// フィルターは画面だけの状態(保存しない)。表を開き直すと解除される
let filter = null;
const hidden = new Set();

async function call(method, body) {
  const headers = { "content-type": "application/json", "x-rkintone": "1" };
  if ($("token").value) headers.authorization = "Bearer " + $("token").value;
  const response = await fetch("/rkintone." + method, { method: "POST", headers, body: JSON.stringify(body) });
  const data = await response.json().catch(() => ({ message: response.statusText }));
  if (!response.ok) throw new Error(data.message);
  return data;
}
const say = (text) => { $("message").textContent = text; };
const run = (action) => Promise.resolve().then(action).catch((e) => say(e.message));
const clone = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));
const get = (a) => sheet.cells[a];
const draft = (a) => { const c = clone(get(a)) || { value: "" }; c.style = c.style || {}; return c; };
const empty = (c) => !c.value && !c.control && !Object.values(c.style || {}).some(Boolean);
const needSheet = () => { if (!sheet) say("下の ＋ で表を作ってください / Add a sheet with ＋ below"); return Boolean(sheet); };

// ── 変更・保存・元に戻す ──
function persist(addresses) {
  const target = sheet;
  saving = saving.then(async () => {
    for (let i = 0; i < addresses.length; i += 100) {
      const cells = {};
      for (const a of addresses.slice(i, i + 100)) cells[a] = target.cells[a] || null;
      target.revision = (await call("Sheets/Update", { sheet: target.sheet, revision: target.revision, cells })).revision;
    }
  }).catch(async (e) => {
    await load(target.sheet).catch(() => {});
    say("保存できませんでした。読み直しました / Not saved, reloaded: " + e.message);
  });
}
function apply(cells, layout) {
  say("");
  for (const [a, c] of Object.entries(cells)) { if (c) sheet.cells[a] = clone(c); else delete sheet.cells[a]; }
  if (layout) sheet.layout = clone(layout);
  render();
  if (Object.keys(cells).length) persist(Object.keys(cells));
  if (layout) persistLayout();
}
function persistLayout() {
  const target = sheet, layout = clone(sheet.layout);
  saving = saving.then(() => call("Sheets/Layout", { sheet: target.sheet, layout })).catch(async (e) => {
    await load(target.sheet).catch(() => {});
    say("保存できませんでした。読み直しました / Not saved, reloaded: " + e.message);
  });
}
function change(next, layout) {
  if (!needSheet()) return;
  if (readonly()) { render(); return say("閲覧のみです / Read only"); }
  const before = {}, after = {};
  for (const [a, c] of Object.entries(next)) {
    const value = !c || empty(c) ? undefined : c;
    if (JSON.stringify(value) === JSON.stringify(get(a))) continue;
    before[a] = clone(get(a)); after[a] = value;
  }
  const moved = layout && JSON.stringify(layout) !== JSON.stringify(sheet.layout) ? layout : undefined;
  if (!Object.keys(after).length && !moved) return render();
  undoStack.push({ before, after, was: moved && clone(sheet.layout), now: moved }); if (undoStack.length > 100) undoStack.shift();
  redoStack.length = 0;
  apply(after, moved);
}
function undo() { const e = undoStack.pop(); if (e) { redoStack.push(e); apply(e.before, e.was); } }
function redo() { const e = redoStack.pop(); if (e) { undoStack.push(e); apply(e.after, e.now); } }

// ── 範囲と書式 ──
// 選んだ範囲。結合したマスにかかるときは、そのマス全体まで広げる(行や列を丸ごと選んだときは広げない)
function bounds() {
  const b = { r1: Math.min(anchor[0], cursor[0]), r2: Math.max(anchor[0], cursor[0]), c1: Math.min(anchor[1], cursor[1]), c2: Math.max(anchor[1], cursor[1]) };
  if (filter || (b.r1 === 0 && b.r2 === ROWS - 1) || (b.c1 === 0 && b.c2 === COLS - 1)) return b;
  for (let grew = true; grew;) {
    grew = false;
    for (const m of merges()) {
      if (!touches(m, b) || (m.r1 >= b.r1 && m.r2 <= b.r2 && m.c1 >= b.c1 && m.c2 <= b.c2)) continue;
      Object.assign(b, { r1: Math.min(b.r1, m.r1), r2: Math.max(b.r2, m.r2), c1: Math.min(b.c1, m.c1), c2: Math.max(b.c2, m.c2) });
      grew = true;
    }
  }
  return b;
}
function selected() {
  const { r1, r2, c1, c2 } = bounds(), list = [];
  for (let r = r1; r <= r2; r++) if (!hidden.has(r)) for (let c = c1; c <= c2; c++) list.push(name(r, c));
  return list;
}
function restyle(edit) {
  if (!needSheet()) return;
  const next = {};
  for (const a of selected()) { next[a] = draft(a); edit(next[a].style); }
  change(next);
}
const style = (key, value) => restyle((s) => { if (value) s[key] = value; else delete s[key]; });
function toggle(key) {
  if (!needSheet()) return;
  const on = !selected().every((a) => get(a) && get(a).style && get(a).style[key]);
  restyle((s) => { s[key] = on; });
}

// ── 罫線。隣のマスの同じ辺も一緒に書き換える ──
function borders(kind) {
  if (!needSheet()) return;
  const { r1, r2, c1, c2 } = bounds(), next = {};
  const line = { line: $("line").value, color: $("linecolor").value };
  const cell = (r, c) => (next[name(r, c)] = next[name(r, c)] || draft(name(r, c)));
  const opposite = { top: [-1, 0, "bottom"], bottom: [1, 0, "top"], left: [0, -1, "right"], right: [0, 1, "left"] };
  const edge = (r, c, side, value) => {
    const [dy, dx, back] = opposite[side];
    for (const [y, x, s] of [[r, c, side], [r + dy, c + dx, back]]) {
      if (y < 0 || x < 0 || y >= ROWS || x >= COLS) continue;
      if (value) cell(y, x).style[s] = value; else delete cell(y, x).style[s];
    }
  };
  if (kind === "align" || kind === "restyle") return alignBorders(kind, line, edge, opposite, next);
  for (let r = r1; r <= r2; r++) for (let c = c1; c <= c2; c++) {
    const sides = { top: r === r1, bottom: r === r2, left: c === c1, right: c === c2 };
    for (const [side, outer] of Object.entries(sides)) {
      if (kind === "none") edge(r, c, side, null);
      else if (kind === "all" || (kind === "outer" && outer) || (kind === "inner" && !outer) || (kind === side && outer)) edge(r, c, side, line);
    }
  }
  change(next);
}

// 隣り合うマスの同じ辺がくい違っているところを、線のあるほうにそろえる(align)。
// restyle は、選んだ範囲の線を今選んでいる線の種類と色に直す。どちらも辺の両側を同じにする。
function alignBorders(kind, line, edge, opposite, next) {
  const { r1, r2, c1, c2 } = bounds(), same = (a, b) => JSON.stringify(a || null) === JSON.stringify(b || null);
  let fixed = 0;
  for (let r = r1; r <= r2; r++) for (let c = c1; c <= c2; c++) for (const [side, [dy, dx, back]] of Object.entries(opposite)) {
    const y = r + dy, x = c + dx;
    if (y < 0 || x < 0 || y >= ROWS || x >= COLS) continue;
    const mine = get(name(r, c)) && get(name(r, c)).style && get(name(r, c)).style[side];
    const theirs = get(name(y, x)) && get(name(y, x)).style && get(name(y, x)).style[back];
    const keep = kind === "restyle" ? (mine || theirs ? line : null) : (mine || theirs);
    if (!keep || (same(mine, keep) && same(theirs, keep))) continue;
    edge(r, c, side, keep); fixed++;
  }
  if (!fixed) return say(kind === "restyle" ? "直す線はありません / No lines to restyle" : "くい違っている線はありません / No mismatched lines");
  change(next);
  say(fixed + " 辺をそろえました / Aligned " + fixed + " edges");
}

// ── 行と列の挿入・削除、並べ替え、下へのコピー ──
// axis: 0=行, 1=列。選んでいる行(列)の数だけ、挿入(sign=1)か削除(sign=-1)する
function structure(axis, sign) {
  if (!needSheet() || filtering()) return;
  const b = bounds(), at = axis === 0 ? b.r1 : b.c1, size = (axis === 0 ? b.r2 : b.c2) - at + 1, count = sign * size;
  const limit = axis === 0 ? ROWS : COLS, made = {};
  for (const [a, cell] of Object.entries(sheet.cells)) {
    const p = position(a);
    if (sign < 0 && p[axis] >= at && p[axis] < at + size) continue;
    if (p[axis] >= at) p[axis] += count;
    if (p[axis] >= limit) {
      if (cell.value || cell.control) return say("表の端からはみ出すので挿入できません / Cannot insert: cells would fall off the sheet");
      continue;
    }
    const next = clone(cell);
    next.value = shiftReferences(next.value || "", axis, at, count);
    if (next.control && next.control.type === "button") {
      const target = shiftReferences("=" + next.control.target, axis, at, count).slice(1);
      if (isAddress(target)) next.control.target = target; else delete next.control;
    }
    made[name(...p)] = next;
  }
  const next = {};
  for (const a of new Set([...Object.keys(sheet.cells), ...Object.keys(made)])) next[a] = made[a] || null;
  change(next, shiftLayout(axis, at, count));
}
function newLayout() {
  const l = clone(sheet.layout) || {};
  return { widths: l.widths || {}, heights: l.heights || {}, freeze_rows: l.freeze_rows || 0, freeze_cols: l.freeze_cols || 0, print: l.print || "", merges: l.merges || [], rules: l.rules || [], charts: l.charts || [], hide_grid: Boolean(l.hide_grid) };
}
// 挿入・削除に合わせて、列幅か行高の番号をずらす
function shiftLayout(axis, at, count) {
  const layout = newLayout(), source = axis === 0 ? layout.heights : layout.widths, out = {};
  for (const [key, size] of Object.entries(source)) {
    let i = axis === 0 ? Number(key) - 1 : key.charCodeAt(0) - 65;
    if (count < 0 && i >= at && i < at - count) continue;
    if (i >= at) i += count;
    if (i < (axis === 0 ? ROWS : COLS)) out[axis === 0 ? i + 1 : String.fromCharCode(65 + i)] = size;
  }
  if (axis === 0) layout.heights = out; else layout.widths = out;
  const moved = (m) => shiftReferences("=" + m, axis, at, count).slice(1);
  const follow = (list) => list.map((r) => ({ ...r, range: moved(r.range) })).filter((r) => !r.range.includes("#"));
  layout.rules = follow(layout.rules);
  layout.charts = follow(layout.charts);
  layout.merges = layout.merges.map((m) => shiftReferences("=" + m, axis, at, count).slice(1)).filter((m) => { const [a, b] = m.split(":"); return !m.includes("#") && a !== b; });
  if (layout.print) { const moved = shiftReferences("=" + layout.print, axis, at, count).slice(1); layout.print = moved.includes("#") ? "" : moved; }
  return layout;
}
async function resize(axis) {
  if (!needSheet()) return;
  const b = bounds(), from = axis === 0 ? b.r1 : b.c1, to = axis === 0 ? b.r2 : b.c2;
  const a = await ask(axis === 0 ? "行の高さ(16〜400、空で標準)/ Row height" : "列の幅(20〜600、空で標準)/ Column width", [["点 / px", ""]]);
  if (!a) return;
  const text = a[0].trim(), size = Number(text), [low, high] = axis === 0 ? [16, 400] : [20, 600];
  if (text && !(Number.isInteger(size) && size >= low && size <= high)) return say("指定が正しくありません / Invalid");
  const layout = newLayout(), map = axis === 0 ? layout.heights : layout.widths;
  for (let i = from; i <= to; i++) { const key = axis === 0 ? i + 1 : String.fromCharCode(65 + i); if (text) map[key] = size; else delete map[key]; }
  change({}, layout);
}
function freeze(on) {
  if (!needSheet()) return;
  const layout = newLayout();
  if (on && (cursor[0] > 10 || cursor[1] > 5)) return say("固定できるのは10行と5列までです / Freeze at most 10 rows and 5 columns");
  layout.freeze_rows = on ? cursor[0] : 0; layout.freeze_cols = on ? cursor[1] : 0;
  change({}, layout);
}
// ── セルの結合 ──
function merges() {
  return ((sheet && sheet.layout && sheet.layout.merges) || []).map((text) => {
    const [a, b] = text.split(":").map(position);
    return { text, r1: a[0], r2: b[0], c1: a[1], c2: b[1] };
  });
}
const mergeAt = (r, c) => merges().find((m) => r >= m.r1 && r <= m.r2 && c >= m.c1 && c <= m.c2);
const touches = (a, b) => a.r1 <= b.r2 && b.r1 <= a.r2 && a.c1 <= b.c2 && b.c1 <= a.c2;
function mergedInside() {
  const b = bounds(), found = merges().some((m) => touches(m, b));
  if (found) say("結合したマスを含むので、先に結合を解除してください / Unmerge the cells first");
  return found;
}
function merge() {
  if (!needSheet() || filtering()) return;
  const b = bounds(), first = name(b.r1, b.c1), last = name(b.r2, b.c2);
  if (first === last) return say("結合するマスを2つ以上選んでください / Select two or more cells");
  const lost = selected().filter((a) => a !== first && get(a) && (get(a).value || get(a).control));
  if (lost.length && !confirm("左上のマス以外の " + lost.length + " マスの中身は消えます。結合しますか。 / Only the top-left content is kept. Merge?")) return;
  const next = {};
  for (const a of lost) { next[a] = draft(a); next[a].value = ""; delete next[a].control; }
  const layout = newLayout();
  layout.merges = [...merges().filter((m) => !touches(m, b)).map((m) => m.text), first + ":" + last];
  anchor = [b.r1, b.c1]; cursor = [b.r1, b.c1];
  change(next, layout);
}
function unmerge() {
  if (!needSheet()) return;
  const b = bounds(), layout = newLayout();
  const kept = merges().filter((m) => !touches(m, b)).map((m) => m.text);
  if (kept.length === layout.merges.length) return say("結合したマスがありません / No merged cells here");
  layout.merges = kept;
  change({}, layout);
}
// 絞り込み中は行が隠れるので、結合しないで表示する
function spread() {
  for (const row of tds) for (const td of row) { if (td.colSpan > 1) td.colSpan = 1; if (td.rowSpan > 1) td.rowSpan = 1; td.classList.remove("covered"); }
  if (filter) return;
  for (const m of merges()) {
    for (let r = m.r1; r <= m.r2; r++) for (let c = m.c1; c <= m.c2; c++) tds[r][c].classList.add("covered");
    const td = tds[m.r1][m.c1];
    td.classList.remove("covered"); td.colSpan = m.c2 - m.c1 + 1; td.rowSpan = m.r2 - m.r1 + 1;
  }
}
// 列幅・行高と固定。固定の位置は、描いたあとの実際の大きさから決める
function arrange() {
  spread();
  const layout = (sheet && sheet.layout) || {}, widths = layout.widths || {}, heights = layout.heights || {};
  const table = $("table"), head = table.tHead.rows[0], rows = table.tBodies[0].rows;
  table.classList.toggle("nogrid", Boolean(layout.hide_grid)); $("grid").checked = !layout.hide_grid;
  for (let c = 0; c < COLS; c++) {
    const w = widths[String.fromCharCode(65 + c)], px = w ? w + "px" : "";
    for (const cell of [head.cells[c + 1], ...tds.map((r) => r[c])]) Object.assign(cell.style, { width: px, minWidth: px, maxWidth: px });
    head.cells[c + 1].style.left = ""; head.cells[c + 1].style.zIndex = "";
  }
  for (let r = 0; r < ROWS; r++) {
    const h = heights[r + 1];
    if (h) for (const td of tds[r]) td.style.height = h + "px";
    rows[r].cells[0].style.top = ""; rows[r].cells[0].style.zIndex = "";
  }
  const stick = (cell, side, offset, level) => {
    cell.style.position = "sticky"; cell.style[side] = offset + "px"; cell.style.zIndex = String(Math.max(level, Number(cell.style.zIndex) || 0));
    if (cell.tagName === "TD" && !cell.style.backgroundColor) cell.style.backgroundColor = "#fff";
  };
  let top = head.offsetHeight;
  for (let r = 0; r < (layout.freeze_rows || 0); r++) {
    stick(rows[r].cells[0], "top", top, 3);
    for (let c = 0; c < COLS; c++) stick(tds[r][c], "top", top, c < (layout.freeze_cols || 0) ? 3 : 2);
    top += rows[r].offsetHeight;
  }
  let left = head.cells[0].offsetWidth;
  for (let c = 0; c < (layout.freeze_cols || 0); c++) {
    stick(head.cells[c + 1], "left", left, 4);
    for (let r = 0; r < ROWS; r++) stick(tds[r][c], "left", left, r < (layout.freeze_rows || 0) ? 3 : 1);
    left += head.cells[c + 1].offsetWidth;
  }
}
const BORDERS = ["top", "right", "bottom", "left"];
// 中身と書式を (r, c) へ写す。罫線は写し先のものを残し、相対参照は行の差だけずらす
function placed(source, r, c, delta) {
  const to = draft(name(r, c)), from = clone(source) || { value: "", style: {} };
  const style = {};
  for (const [k, v] of Object.entries(from.style || {})) if (!BORDERS.includes(k)) style[k] = v;
  for (const k of BORDERS) if (to.style[k]) style[k] = to.style[k];
  const out = { value: rewrite(from.value || "", (row, col, fixedRow) => [fixedRow ? row : row + delta, col]), style };
  if (from.control) out.control = from.control;
  return out;
}
function sortRows(direction) {
  if (!needSheet() || filtering()) return;
  const { r1, r2, c1, c2 } = bounds();
  if (mergedInside()) return;
  if (r1 === r2) return say("並べ替える行を2行以上選んでください(見出しは含めない)/ Select two or more rows, without the heading");
  const key = Math.max(c1, Math.min(c2, anchor[1]));
  const rows = [];
  for (let r = r1; r <= r2; r++) {
    const shown = display(name(r, key)), n = Number(shown);
    rows.push({ r, shown, n: shown !== "" && !Number.isNaN(n) ? n : null, cells: Array.from({ length: c2 - c1 + 1 }, (_, i) => clone(get(name(r, c1 + i)))) });
  }
  rows.sort((x, y) => {
    // 空は向きに関係なく最後。数は文字より前
    if (x.shown === "" || y.shown === "") return (x.shown === "") - (y.shown === "") || x.r - y.r;
    const order = x.n !== null && y.n !== null ? x.n - y.n : x.n !== null ? -1 : y.n !== null ? 1 : x.shown.localeCompare(y.shown, "ja");
    return order * direction || x.r - y.r;
  });
  const next = {};
  rows.forEach((row, i) => row.cells.forEach((cell, j) => { next[name(r1 + i, c1 + j)] = placed(cell, r1 + i, c1 + j, r1 + i - row.r); }));
  change(next);
}
function fillDown() {
  if (!needSheet() || filtering() || mergedInside()) return;
  const { r1, r2, c1, c2 } = bounds(), next = {};
  for (let r = r1 + 1; r <= r2; r++) for (let c = c1; c <= c2; c++) next[name(r, c)] = placed(get(name(r1, c)), r, c, r - r1);
  change(next);
}

// ── フィルター ──
function filtering() {
  if (filter) say("先にフィルターを解除してください / Clear the filter first");
  return Boolean(filter);
}
async function setFilter() {
  if (!needSheet()) return;
  const [r, c] = cursor, header = filter ? filter.header : r, columns = filter ? filter.columns : {};
  const a = await ask((header + 1) + " 行目を見出しにして " + String.fromCharCode(65 + c) + " 列を絞り込み(含む文字、または >100 =済 <>0。空で解除)/ Filter this column", [["条件 / Condition", columns[c] || ""]]);
  if (!a) return;
  const next = { ...columns };
  if (a[0]) next[c] = a[0]; else delete next[c];
  filter = Object.keys(next).length ? { header, columns: next } : null;
  render();
  say(filter ? hidden.size + " 行を隠しています / rows hidden" : "");
}
function clearFilter() { filter = null; if (sheet) render(); say(""); }
function applyFilter() {
  hidden.clear();
  if (sheet && filter) for (const r of filteredRows(filter.header, filter.columns)) hidden.add(r);
  const rows = $("table").tBodies[0].rows;
  for (let r = 0; r < ROWS; r++) {
    rows[r].hidden = hidden.has(r);
    for (let c = 0; c < COLS; c++) tds[r][c].classList.toggle("filtered", Boolean(filter && r === filter.header && c in filter.columns));
  }
  if (hidden.has(cursor[0])) { cursor = [filter.header, cursor[1]]; anchor = [...cursor]; }
}

// ── 表示 ──
const CSS_LINE = { thin: "1px solid", thick: "3px solid", double: "3px double", dashed: "1px dashed", dotted: "1px dotted" };
// ── 条件付き書式 ──
function highlight_(td, a) {
  for (const rule of highlights(a, sheet && sheet.layout && sheet.layout.rules)) {
    if (rule.fill) td.style.backgroundColor = rule.fill;
    if (rule.color) td.style.color = rule.color;
    if (rule.bold) td.style.fontWeight = "bold";
  }
}
async function addRule() {
  if (!needSheet()) return;
  const b = bounds(), range = name(b.r1, b.c1) + ":" + name(b.r2, b.c2);
  const a = await ask(range + " の条件(>100  <=0  =済  <>0  または含む文字)。色は上の「塗り」と「文字色」を使います / Condition", [["条件 / Condition", ">0"]]);
  if (!a || !a[0].trim()) return;
  const layout = newLayout(), text = $("color").value;
  layout.rules = [...layout.rules, { range, when: a[0].trim().slice(0, 60), fill: $("fill").value, color: text === "#000000" ? "" : text, bold: false }];
  change({}, layout);
}
function clearRules() {
  if (!needSheet()) return;
  const b = bounds(), layout = newLayout();
  const kept = layout.rules.filter((rule) => { const [from, to] = rule.range.split(":").map(position); return !touches({ r1: from[0], r2: to[0], c1: from[1], c2: to[1] }, b); });
  if (kept.length === layout.rules.length) return say("この範囲に条件付き書式はありません / No rules here");
  layout.rules = kept;
  change({}, layout);
}
function decorate(td, s, value) {
  if (s.font) td.style.fontFamily = ["serif", "sans-serif", "monospace"].includes(s.font) ? s.font : '"' + s.font + '"';
  if (s.size) { td.style.fontSize = s.size + "pt"; td.style.height = Math.max(22, s.size * 1.7) + "px"; }
  if (s.bold) td.style.fontWeight = "bold";
  if (s.italic) td.style.fontStyle = "italic";
  if (s.underline) td.style.textDecoration = "underline";
  if (s.color) td.style.color = s.color;
  if (s.fill) td.style.backgroundColor = s.fill;
  for (const side of ["top", "right", "bottom", "left"]) if (s[side]) td.style.setProperty("border-" + side, CSS_LINE[s[side].line] + " " + s[side].color);
  td.style.textAlign = s.align || (value !== "" && !Number.isNaN(Number(value)) ? "right" : "left");
}
function widget(a, data, value) {
  const control = data.control;
  if (isMedia(control)) return mediaThumb(a, control);
  if (control.type === "button") {
    const b = document.createElement("button");
    b.type = "button"; b.textContent = control.label;
    b.onclick = () => {
      const t = draft(control.target), n = Number(t.value || 0);
      if (Number.isNaN(n)) return say(control.target + " は数値ではありません / is not a number");
      t.value = String(Number((n + control.amount).toPrecision(15)));
      change({ [control.target]: t });
    };
    return b;
  }
  const input = document.createElement("input");
  input.type = control.type === "slider" ? "range" : control.type;
  input.setAttribute("aria-label", a);
  if (control.type === "slider") {
    input.min = control.min; input.max = control.max; input.step = control.step;
    input.value = value === "" ? control.min : value; input.title = value;
    input.onchange = () => { const next = draft(a); next.value = input.value; change({ [a]: next }); };
    return input;
  }
  input.checked = value === "TRUE"; input.name = control.group || a;
  input.onchange = () => {
    const next = {};
    if (control.type === "radio")
      for (const [other, o] of Object.entries(sheet.cells))
        if (o.control && o.control.type === "radio" && o.control.group === control.group) { next[other] = draft(other); next[other].value = ""; }
    next[a] = draft(a); next[a].value = input.checked ? "TRUE" : "";
    change(next);
  };
  return input;
}
function paint(r, c) {
  const a = name(r, c), td = tds[r][c], data = sheet && get(a);
  if (td.querySelector("input.editor")) return;
  const value = display(a);
  td.removeAttribute("style");
  decorate(td, (data && data.style) || {}, value);
  highlight_(td, a);
  if (data && data.control) td.replaceChildren(widget(a, data, value)); else td.textContent = formatValue(value, data && data.style && data.style.format);
}
function highlight() {
  const { r1, r2, c1, c2 } = bounds();
  for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
    tds[r][c].classList.toggle("selected", r >= r1 && r <= r2 && c >= c1 && c <= c2 && (r1 !== r2 || c1 !== c2));
    tds[r][c].classList.toggle("active", r === cursor[0] && c === cursor[1]);
  }
  const data = sheet && get(name(...cursor)), s = (data && data.style) || {};
  const whole = mergeAt(...cursor);
  const single = (r1 === r2 && c1 === c2) || (whole && whole.r1 === r1 && whole.r2 === r2 && whole.c1 === c1 && whole.c2 === c2);
  $("address").textContent = single ? name(...cursor) : name(r1, c1) + ":" + name(r2, c2);
  $("formula").value = (data && data.value) || "";
  $("font").value = s.font || ""; $("size").value = s.size || ""; $("align").value = s.align || ""; $("format").value = s.format || "";
  for (const k of ["bold", "italic", "underline"]) $(k).setAttribute("aria-pressed", String(Boolean(s[k])));
}
function render() { for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) paint(r, c); applyFilter(); arrange(); highlight(); if (typeof drawKept === "function") drawKept(); }
function select(r, c, extend) {
  // 隠れた行は、動いている向きへ飛ばす
  const step = r < cursor[0] ? -1 : 1;
  while (hidden.has(r)) r += step;
  cursor = [Math.max(0, Math.min(ROWS - 1, r)), Math.max(0, Math.min(COLS - 1, c))];
  const merged = !filter && mergeAt(...cursor);
  if (merged) cursor = [merged.r1, merged.c1];
  if (!extend) anchor = [...cursor];
  highlight();
  tds[cursor[0]][cursor[1]].scrollIntoView({ block: "nearest", inline: "nearest" });
}
function commit(a, value) { const next = draft(a); next.value = value; change({ [a]: next }); }
function edit(initial) {
  if (!needSheet()) return;
  const [r, c] = cursor, a = name(r, c), td = tds[r][c];
  if (get(a) && get(a).control) return;
  const input = document.createElement("input");
  input.className = "editor"; input.value = initial === undefined ? (get(a) && get(a).value) || "" : initial;
  let done = false;
  const finish = (save, move) => {
    if (done) return; done = true;
    const value = input.value; input.remove(); paint(r, c); arrange();
    if (save) commit(a, value);
    if (move) { $("wrap").focus(); select(r + move[0], c + move[1]); }
  };
  input.onkeydown = (e) => {
    e.stopPropagation();
    if (e.isComposing) return;
    if (e.key === "Enter") { e.preventDefault(); finish(true, [e.shiftKey ? -1 : 1, 0]); }
    else if (e.key === "Tab") { e.preventDefault(); finish(true, [0, e.shiftKey ? -1 : 1]); }
    else if (e.key === "Escape") { finish(false); $("wrap").focus(); }
  };
  input.onblur = () => finish(true);
  td.replaceChildren(input); input.focus();
}

function build() {
  const table = $("table"), head = table.createTHead().insertRow();
  head.append(document.createElement("th"));
  for (let c = 0; c < COLS; c++) {
    const th = document.createElement("th"); th.textContent = String.fromCharCode(65 + c);
    th.onclick = () => { anchor = [0, c]; cursor = [ROWS - 1, c]; highlight(); $("wrap").focus({ preventScroll: true }); };
    head.append(th);
  }
  const body = table.createTBody();
  for (let r = 0; r < ROWS; r++) {
    const tr = body.insertRow(), th = document.createElement("th");
    th.textContent = r + 1;
    th.onclick = () => { anchor = [r, 0]; cursor = [r, COLS - 1]; highlight(); $("wrap").focus({ preventScroll: true }); };
    tr.append(th);
    tds.push([]);
    for (let c = 0; c < COLS; c++) {
      const td = tr.insertCell(); tds[r].push(td);
      td.onmousedown = (e) => {
        if (e.button !== 0 || e.target !== td) return;
        e.preventDefault();
        $("wrap").focus({ preventScroll: true });
        dragging = true; select(r, c, e.shiftKey);
      };
      td.onmouseenter = () => { if (dragging) select(r, c, true); };
      td.ondblclick = (e) => { if (e.target === td) edit(); };
    }
  }
  $("wrap").tabIndex = 0;
}
document.addEventListener("mouseup", () => { dragging = false; });

$("wrap").addEventListener("keydown", (e) => {
  if (e.target !== $("wrap") || e.isComposing || !sheet) return;
  const key = e.key.toLowerCase(), mod = e.ctrlKey || e.metaKey;
  const move = { arrowup: [-1, 0], arrowdown: [1, 0], arrowleft: [0, -1], arrowright: [0, 1], enter: [e.shiftKey ? -1 : 1, 0], tab: [0, e.shiftKey ? -1 : 1] }[key];
  let handled = true;
  if (move) {
    const extend = e.shiftKey && key.startsWith("arrow");
    if (mod) select(move[0] ? (move[0] < 0 ? 0 : ROWS - 1) : cursor[0], move[1] ? (move[1] < 0 ? 0 : COLS - 1) : cursor[1], extend);
    else {
      // 結合したマスからは、その外側へ出る
      const m = !filter && mergeAt(...cursor);
      const r = m && move[0] ? (move[0] > 0 ? m.r2 : m.r1) : cursor[0], c = m && move[1] ? (move[1] > 0 ? m.c2 : m.c1) : cursor[1];
      select(r + move[0], c + move[1], extend);
    }
  } else if (mod && key === "&") borders("outer");
  else if (mod && key === "_") borders("none");
  else if (mod && key === "z") undo();
  else if (mod && key === "y") redo();
  else if (mod && key === "b") toggle("bold");
  else if (mod && key === "i") toggle("italic");
  else if (mod && key === "u") toggle("underline");
  else if (mod && key === "p") run(printSetup);
  else if (mod && key === "d") fillDown();
  else if (mod && key === "a") { anchor = [0, 0]; cursor = [ROWS - 1, COLS - 1]; highlight(); }
  else if (key === "delete" || key === "backspace") {
    const next = {};
    for (const a of selected()) if (get(a)) { next[a] = draft(a); next[a].value = ""; }
    change(next);
  } else if (key === "f2") edit();
  else if (!mod && !e.altKey && e.key.length === 1) edit(e.key);
  else handled = false;
  if (handled) e.preventDefault();
});

// 複数マスの貼り付けと写し(タブ区切り。表計算ソフトとやり取りできる)
$("wrap").addEventListener("copy", (e) => {
  if (e.target !== $("wrap") || !sheet) return;
  const { r1, r2, c1, c2 } = bounds(), lines = [];
  for (let r = r1; r <= r2; r++) if (!hidden.has(r)) lines.push(Array.from({ length: c2 - c1 + 1 }, (_, i) => display(name(r, c1 + i))).join("\t"));
  e.clipboardData.setData("text/plain", lines.join("\n")); e.preventDefault();
});
$("wrap").addEventListener("paste", (e) => {
  if (e.target !== $("wrap") || !sheet) return;
  e.preventDefault();
  if (filtering()) return;
  const { r1, c1 } = bounds(), next = {};
  e.clipboardData.getData("text/plain").replace(/\r?\n$/, "").split(/\r?\n/).forEach((line, i) => line.split("\t").forEach((value, j) => {
    const m = mergeAt(r1 + i, c1 + j);
    if (r1 + i < ROWS && c1 + j < COLS && (!m || (m.r1 === r1 + i && m.c1 === c1 + j))) { const a = name(r1 + i, c1 + j); next[a] = draft(a); next[a].value = value; }
  }));
  change(next);
});

// ── 部品とフォーム入力 ──
function ask(title, fields) {
  $("title").textContent = title;
  $("inputs").replaceChildren(...fields.map(([label, value]) => {
    const l = document.createElement("label"), input = document.createElement("input");
    input.value = value; l.append(label + " ", input); return l;
  }));
  const dialog = $("dialog"); dialog.returnValue = "";
  dialog.showModal();
  return new Promise((done) => { dialog.onclose = () => done(dialog.returnValue === "ok" ? [...$("inputs").querySelectorAll("input")].map((i) => i.value) : null); });
}
async function control(type) {
  if (!needSheet()) return;
  let spec = null;
  if (type === "checkbox") spec = { type };
  if (type === "radio") { const a = await ask("ラジオボタン / Radio", [["グループ名 / Group", "group1"]]); if (!a) return; spec = { type, group: a[0] }; }
  if (type === "slider") {
    const a = await ask("スライダー / Slider", [["最小 / Min", "0"], ["最大 / Max", "100"], ["刻み / Step", "1"]]);
    if (!a) return;
    spec = { type, min: Number(a[0]), max: Number(a[1]), step: Number(a[2]) };
    if (!(spec.min < spec.max && spec.step > 0)) return say("値の指定が正しくありません / Invalid numbers");
  }
  if (type === "button") {
    const a = await ask("ボタン / Button", [["表示名 / Label", "+1"], ["足す先のマス / Target cell", "A1"], ["足す数 / Amount", "1"]]);
    if (!a) return;
    spec = { type, label: a[0], target: a[1].toUpperCase(), amount: Number(a[2]) };
    if (!isAddress(spec.target) || !Number.isFinite(spec.amount)) return say("指定が正しくありません / Invalid");
  }
  const next = {};
  for (const a of selected()) { next[a] = draft(a); if (spec) next[a].control = spec; else delete next[a].control; next[a].value = ""; }
  change(next);
}
// フォーム入力: 1行目を見出しとして、次の空き行へ1件ずつ入力する
async function form() {
  if (!needSheet()) return;
  const headers = [];
  for (let c = 0; c < COLS && display(name(0, c)) !== ""; c++) headers.push(display(name(0, c)));
  if (!headers.length) return say("1行目(A1 から)に見出しを入れてください / Put headings in row 1");
  let row = 1;
  for (const [a, cell] of Object.entries(sheet.cells)) { const [r, c] = position(a); if (c < headers.length && cell.value) row = Math.max(row, r + 1); }
  if (row >= ROWS) return say("空きの行がありません / No empty row");
  const values = await ask("フォーム入力 / Form (" + (row + 1) + " 行目)", headers.map((h) => [h, ""]));
  if (!values) return;
  const next = {};
  values.forEach((v, c) => { const a = name(row, c); next[a] = draft(a); next[a].value = v; });
  change(next);
}

// ── 印刷。設定はこのブラウザに表ごとに保存する ──
const PAPER = { A3: 297, A4: 210, A5: 148, B4: 257, B5: 182, letter: 216, legal: 216 };
const LONG = { A3: 420, A4: 297, A5: 210, B4: 364, B5: 257, letter: 279, legal: 356 };
function settings() {
  const f = $("printdialog").querySelector("form").elements, out = {};
  for (const e of f) if (e.name) out[e.name] = e.type === "checkbox" ? e.checked : e.value;
  return out;
}
function printRange(text) {
  text = text.trim() || (sheet.layout && sheet.layout.print) || "";
  if (text) {
    const m = text.trim().toUpperCase().split(":");
    if (m.length > 2 || !m.every(isAddress)) throw new Error("印刷範囲は A1:D20 の形で入れてください / Range must look like A1:D20");
    const a = position(m[0]), b = position(m[m.length - 1]);
    return [Math.min(a[0], b[0]), Math.max(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[1], b[1])];
  }
  // 隣のマスに写した上・左の線だけのマスは数えない(白い列や行が増えないように)
  const used = Object.entries(sheet.cells)
    .filter(([, c]) => c.value || c.control || (c.style && (c.style.fill || c.style.bottom || c.style.right)))
    .map(([a]) => position(a));
  if (!used.length) throw new Error("印刷する内容がありません / Nothing to print");
  return [0, Math.max(...used.map((p) => p[0])), 0, Math.max(...used.map((p) => p[1]))];
}
function pageRule(s) {
  const css = document.styleSheets[0];
  for (let i = css.cssRules.length - 1; i >= 0; i--) if (css.cssRules[i].cssText.startsWith("@page")) css.deleteRule(i);
  const margin = Math.max(0, Math.min(50, Number(s.margin) || 0));
  css.insertRule("@page { size: " + s.paper + " " + s.orientation + "; margin: " + margin + "mm; }", css.cssRules.length);
  return (s.orientation === "landscape" ? LONG[s.paper] : PAPER[s.paper]) - margin * 2;
}
function buildPrint(s) {
  const [r1, r2, c1, c2] = printRange(s.range);
  const width = pageRule(s);
  const area = $("printarea"), table = document.createElement("table");
  area.className = [s.gridlines ? "" : "nolines", s.mono ? "mono" : "", s.center ? "center" : ""].join(" ");
  const thead = table.createTHead(), tbody = table.createTBody(), span = c2 - c1 + 1 + (s.headings ? 1 : 0);
  const note = (section, text, cls) => { if (!text) return; const td = section.insertRow().insertCell(); td.colSpan = span; td.className = cls; td.textContent = text; };
  note(thead, s.header, "headline");
  if (s.headings) {
    const tr = thead.insertRow(); tr.append(document.createElement("th"));
    for (let c = c1; c <= c2; c++) { const th = document.createElement("th"); th.textContent = String.fromCharCode(65 + c); tr.append(th); }
  }
  const repeat = Math.max(0, Math.min(10, Math.floor(Number(s.repeat) || 0)));
  const breaks = new Set(s.breaks.split(",").map((x) => Number(x.trim())));
  const row = (section, r) => {
    const tr = section.insertRow();
    if (section === tbody && breaks.has(r + 1)) tr.className = "pagebreak";
    if (s.headings) { const th = document.createElement("th"); th.textContent = r + 1; tr.append(th); }
    for (let c = c1; c <= c2; c++) {
      // 結合は、印刷範囲の中に左上があるものだけ。はみ出す分は切る
      const m = !hidden.size && mergeAt(r, c), joined = m && m.r1 >= r1 && m.c1 >= c1;
      if (joined && (m.r1 !== r || m.c1 !== c)) continue;
      const a = name(r, c), td = tr.insertCell(), data = get(a), value = display(a);
      decorate(td, (data && data.style) || {}, value);
      highlight_(td, a);
      if (joined) { td.colSpan = Math.min(m.c2, c2) - c + 1; td.rowSpan = Math.min(m.r2, r2) - r + 1; }
      const kind = data && data.control && data.control.type;
      if (kind === "checkbox") td.textContent = value === "TRUE" ? "☑" : "☐";
      else if (kind === "radio") td.textContent = value === "TRUE" ? "◉" : "○";
      else if (data && data.control && isMedia(data.control)) td.textContent = mediaLabel(data.control);
      else if (kind !== "button") td.textContent = formatValue(value, data && data.style && data.style.format);
    }
  };
  // 繰り返す見出し行は thead に置くと、各ページの先頭に出る
  for (let r = r1; r <= r2; r++) if (!hidden.has(r)) row(r < r1 + repeat ? thead : tbody, r);
  if (s.footer) note(table.createTFoot(), s.footer, "footline");
  area.replaceChildren(table);
  // 表の下に置いたグラフは、表の後に印刷する
  if (s.charts) for (const chart of (sheet.layout && sheet.layout.charts) || []) {
    const [from, to] = chart.range.split(":").map(position), data = chartData(chartRows({ r1: from[0], r2: to[0], c1: from[1], c2: to[1] }));
    if (!data) continue;
    const figure = document.createElement("figure");
    figure.append(drawChartSvg(data, chart.kind));
    area.append(figure);
  }
  let scale = Math.max(25, Math.min(200, Number(s.scale) || 100)) / 100;
  if (s.fit) {
    area.style.cssText = "display:block;position:absolute;visibility:hidden";
    const natural = table.offsetWidth, available = width * 96 / 25.4;
    area.style.cssText = "";
    if (natural > available) scale = available / natural;
  }
  table.style.zoom = String(scale);
  return table;
}
async function printSetup() {
  if (!needSheet()) return;
  const dialog = $("printdialog"), f = dialog.querySelector("form").elements, key = "rkintone.print." + sheet.sheet;
  dialog.querySelector("form").reset();
  try {
    for (const [k, v] of Object.entries(JSON.parse(localStorage.getItem(key) || "{}"))) if (f[k]) { if (f[k].type === "checkbox") f[k].checked = v; else f[k].value = v; }
  } catch { /* 壊れた設定は使わない */ }
  dialog.returnValue = "";
  dialog.showModal();
  await new Promise((done) => { dialog.onclose = done; });
  const action = dialog.returnValue;
  if (action !== "print" && action !== "preview") return;
  const s = settings();
  localStorage.setItem(key, JSON.stringify(s));
  const table = buildPrint(s);
  if (action === "print") return window.print();
  const close = document.createElement("button");
  close.textContent = "閉じる / Close";
  const box = document.createElement("dialog");
  box.append(close, ...[...$("printarea").children].map((e) => e.cloneNode(true)));
  box.id = "previewbox";
  close.onclick = () => box.remove();
  box.onclose = () => box.remove();
  document.body.append(box);
  box.showModal();
}

// ── 起動 ──
async function load(id) {
  sheet = await call("Sheets/Get", { sheet: Number(id) });
  for (const c of Object.values(sheet.cells)) c.style = c.style || {};
  undoStack.length = redoStack.length = 0;
  filter = null;
  say("");
  drawTabs();
  render();
}
async function list(id) {
  tabs = (await call("Sheets/List", {})).sheets;
  const wanted = id || (sheet && sheet.sheet);
  const found = tabs.find((t) => t.sheet === wanted) || tabs[0];
  if (found) await load(found.sheet); else { sheet = null; drawTabs(); render(); }
}

// ── 下の見出し(タブ) ──
const current = () => tabs.findIndex((t) => sheet && t.sheet === sheet.sheet);
const open = (id) => run(async () => { await saving; await load(id); });
function step(delta) { const next = tabs[current() + delta]; if (next) open(next.sheet); }
function unused(base) {
  for (let n = 1; ; n++) { const candidate = base + n; if (!tabs.some((t) => t.name === candidate)) return candidate; }
}
async function move(id, to) { await saving; await call("Sheets/Move", { sheet: id, to: Math.max(0, to) }); await list(id); }
async function rename(tab) {
  const a = await ask("名前の変更 / Rename", [["表の名前 / Name", tab.name]]);
  if (!a) return;
  await saving; await call("Sheets/Rename", { sheet: tab.sheet, name: a[0] }); await list(tab.sheet);
}
async function menu(tab) {
  const dialog = $("tabdialog");
  $("tabtitle").textContent = tab.name; $("tabcolor").value = tab.color || "#00b050";
  dialog.returnValue = ""; dialog.showModal();
  await new Promise((done) => { dialog.onclose = done; });
  const action = dialog.returnValue, at = tabs.findIndex((t) => t.sheet === tab.sheet);
  if (action === "rename") return rename(tab);
  if (action === "left" || action === "right") return move(tab.sheet, at + (action === "left" ? -1 : 1));
  await saving;
  if (action === "copy") { const { sheet: id } = await call("Sheets/Copy", { sheet: tab.sheet, name: unused(tab.name + " ") }); await call("Sheets/Move", { sheet: id, to: at + 1 }); return list(id); }
  if (action === "color" || action === "nocolor") { await call("Sheets/Color", { sheet: tab.sheet, color: action === "color" ? $("tabcolor").value : null }); return list(); }
  if (action === "delete") {
    const a = await ask("削除すると戻せません。表の名前を入れると削除します / Type the name to delete: " + tab.name, [["名前 / Name", ""]]);
    if (!a) return;
    if (a[0] !== tab.name) return say("名前が違うので削除しませんでした / Name did not match; not deleted");
    await call("Sheets/Delete", { sheet: tab.sheet });
    const near = tabs[at + 1] || tabs[at - 1];
    if (sheet && sheet.sheet === tab.sheet) sheet = null;
    return list(near && near.sheet);
  }
}
function drawTabs() {
  $("tabs").replaceChildren(...tabs.map((tab, i) => {
    const b = document.createElement("button");
    b.type = "button"; b.textContent = tab.name; b.draggable = true; b.setAttribute("role", "tab");
    b.setAttribute("aria-selected", String(Boolean(sheet && sheet.sheet === tab.sheet)));
    if (tab.color) b.style.borderBottomColor = tab.color;
    b.onclick = () => { if (!sheet || sheet.sheet !== tab.sheet) open(tab.sheet); };
    b.ondblclick = () => run(() => rename(tab));
    b.oncontextmenu = (e) => { e.preventDefault(); run(() => menu(tab)); };
    b.ondragstart = (e) => e.dataTransfer.setData("application/x-rkintone-tab", String(tab.sheet));
    b.ondragover = (e) => e.preventDefault();
    b.ondrop = (e) => { e.preventDefault(); const id = Number(e.dataTransfer.getData("application/x-rkintone-tab")); if (id && id !== tab.sheet) run(() => move(id, i)); };
    return b;
  }));
}
document.addEventListener("keydown", (e) => {
  if (e.altKey && (e.key === "PageUp" || e.key === "PageDown")) { e.preventDefault(); step(e.key === "PageUp" ? -1 : 1); }
});

build();
$("font").append(new Option("フォント / Font", ""), ...FONTS.map((f) => new Option(f, f)));
$("size").append(new Option("大きさ", ""), ...[6, 8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48, 72].map((n) => new Option(n + "pt", n)));
$("palette").append(...PALETTE.map((color) => {
  const b = document.createElement("button");
  b.type = "button"; b.className = "swatch"; b.title = color; b.setAttribute("aria-label", color);
  b.style.backgroundColor = color;
  b.onclick = (e) => style(e.shiftKey ? "color" : "fill", color);
  return b;
}));
$("font").onchange = () => style("font", $("font").value);
$("size").onchange = () => style("size", Number($("size").value));
$("align").onchange = () => style("align", $("align").value);
$("format").onchange = () => style("format", $("format").value);
$("colwidth").onclick = () => run(() => resize(1));
$("rowheight").onclick = () => run(() => resize(0));
$("freeze").onclick = () => freeze(true);
$("merge").onclick = merge;
$("addrule").onclick = () => run(addRule);
$("clearrules").onclick = clearRules;
$("unmerge").onclick = unmerge;
$("unfreeze").onclick = () => freeze(false);
$("color").onchange = () => style("color", $("color").value);
$("fill").onchange = () => style("fill", $("fill").value);
$("nocolor").onclick = () => style("color", "");
$("nofill").onclick = () => style("fill", "");
for (const k of ["bold", "italic", "underline"]) $(k).onclick = () => toggle(k);
for (const b of document.querySelectorAll("[data-border]")) b.onclick = () => borders(b.dataset.border);
for (const b of document.querySelectorAll("[data-control]")) b.onclick = () => run(() => control(b.dataset.control));
for (const b of document.querySelectorAll("[data-structure]")) b.onclick = () => { const [axis, sign] = b.dataset.structure.split(",").map(Number); structure(axis, sign); };
$("sortup").onclick = () => sortRows(1);
$("sortdown").onclick = () => sortRows(-1);
$("filldown").onclick = fillDown;
$("filter").onclick = () => run(setFilter);
$("unfilter").onclick = clearFilter;
$("grid").onchange = () => {
  if (!sheet) return $("table").classList.toggle("nogrid", !$("grid").checked);
  const layout = newLayout(); layout.hide_grid = !$("grid").checked;
  change({}, layout);
};
$("undo").onclick = undo; $("redo").onclick = redo;
$("form").onclick = () => run(form);
$("printsetup").onclick = () => run(printSetup);
$("formula").onkeydown = (e) => { if (e.key === "Enter" && !e.isComposing && sheet) { commit(name(...cursor), $("formula").value); $("wrap").focus(); } };
$("addtab").onclick = () => run(async () => { await saving; const { sheet: id } = await call("Sheets/Create", { name: unused("Sheet") }); await list(id); });
$("prevtab").onclick = () => step(-1);
$("nexttab").onclick = () => step(1);
const start = async () => { await permit(); await list(); };
$("token").onchange = () => run(start);
// 後ろのスクリプト(media.js など)が読み込まれてから描く
document.addEventListener("DOMContentLoaded", () => run(start));
