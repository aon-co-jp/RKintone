"use strict";
const $ = (id) => document.getElementById(id);
const COLS = 26, ROWS = 200;
const FONTS = ["sans-serif", "serif", "monospace", "Meiryo", "Yu Gothic", "Yu Mincho", "Arial", "Times New Roman"];
const PALETTE = ["#000000", "#ffffff", "#c00000", "#ff0000", "#ffc000", "#ffff00", "#92d050", "#00b050", "#00b0f0", "#0070c0", "#002060", "#7030a0", "#d9d9d9", "#fce4d6", "#fff2cc", "#e2efda", "#ddebf7"];
let sheet = null, anchor = [0, 0], cursor = [0, 0], dragging = false;
const undoStack = [], redoStack = [], tds = [];
let saving = Promise.resolve();
let tabs = [];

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
const name = (r, c) => String.fromCharCode(65 + c) + (r + 1);
const position = (a) => [Number(a.slice(1)) - 1, a.charCodeAt(0) - 65];
const isAddress = (a) => /^[A-Z][1-9]\d*$/.test(a) && position(a)[0] < ROWS;
const clone = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));
const get = (a) => sheet.cells[a];
const draft = (a) => { const c = clone(get(a)) || { value: "" }; c.style = c.style || {}; return c; };
const empty = (c) => !c.value && !c.control && !Object.values(c.style || {}).some(Boolean);
const needSheet = () => { if (!sheet) say("下の ＋ で表を作ってください / Add a sheet with ＋ below"); return Boolean(sheet); };

// ── 計算式(+ - * / かっこ、セル参照、SUM AVERAGE MIN MAX COUNT)。eval は使わない ──
function evaluate(text, seen) {
  const tokens = text.toUpperCase().match(/\d+(\.\d+)?|[A-Z]+\d*|[-+*/():,]|\S/g) || [];
  let i = 0;
  const take = (t) => { if (tokens[i] !== t) throw new Error("#ERROR"); i++; };
  const isRef = (t) => Boolean(t) && isAddress(t);
  const number = (a) => {
    const v = display(a, seen);
    if (v.startsWith("#")) throw new Error(v);
    if (v === "") return 0;
    if (v === "TRUE") return 1;
    const n = Number(v);
    if (Number.isNaN(n)) throw new Error("#VALUE!");
    return n;
  };
  function range(values) {
    const a = position(tokens[i]); i += 2;
    if (!isRef(tokens[i])) throw new Error("#REF!");
    const b = position(tokens[i++]);
    for (let r = Math.min(a[0], b[0]); r <= Math.max(a[0], b[0]); r++)
      for (let c = Math.min(a[1], b[1]); c <= Math.max(a[1], b[1]); c++) {
        const v = display(name(r, c), seen);
        if (v.startsWith("#")) throw new Error(v);
        if (v !== "" && !Number.isNaN(Number(v))) values.push(Number(v));
      }
  }
  function call_(f) {
    take("(");
    const values = [];
    for (;;) {
      if (isRef(tokens[i]) && tokens[i + 1] === ":") range(values); else values.push(sum());
      if (tokens[i] !== ",") break;
      i++;
    }
    take(")");
    const total = values.reduce((x, y) => x + y, 0);
    if (f === "SUM") return total;
    if (f === "COUNT") return values.length;
    if (f === "INT") { if (values.length !== 1) throw new Error("#VALUE!"); return Math.floor(Number(values[0].toPrecision(12))); }
    if (!values.length) { if (f === "AVERAGE") throw new Error("#DIV/0!"); return 0; }
    if (f === "AVERAGE") return total / values.length;
    return f === "MIN" ? Math.min(...values) : Math.max(...values);
  }
  function atom() {
    const t = tokens[i++];
    if (t === "-") return -atom();
    if (t === "+") return atom();
    if (t === "(") { const v = sum(); take(")"); return v; }
    if (/^\d/.test(t || "")) return Number(t);
    if (isRef(t)) return number(t);
    if (["SUM", "AVERAGE", "MIN", "MAX", "COUNT", "INT"].includes(t)) return call_(t);
    throw new Error("#NAME?");
  }
  function product() {
    let v = atom();
    while (tokens[i] === "*" || tokens[i] === "/") {
      if (tokens[i++] === "*") v *= atom();
      else { const d = atom(); if (d === 0) throw new Error("#DIV/0!"); v /= d; }
    }
    return v;
  }
  function sum() {
    let v = product();
    while (tokens[i] === "+" || tokens[i] === "-") v = tokens[i++] === "+" ? v + product() : v - product();
    return v;
  }
  const result = sum();
  if (i !== tokens.length) throw new Error("#ERROR");
  return String(Number(result.toPrecision(15)));
}
function display(a, seen = new Set()) {
  const value = (sheet && get(a) && get(a).value) || "";
  // 先頭の ' は「式ではなく文字」の印
  if (value.startsWith("'")) return value.slice(1);
  if (!value.startsWith("=")) return value;
  if (seen.has(a) || seen.size > 200) return "#CIRC!";
  seen.add(a);
  try { return evaluate(value.slice(1), seen); }
  catch (e) { return e.message.startsWith("#") ? e.message : "#ERROR"; }
  finally { seen.delete(a); }
}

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
function apply(cells) {
  say("");
  for (const [a, c] of Object.entries(cells)) { if (c) sheet.cells[a] = clone(c); else delete sheet.cells[a]; }
  render();
  persist(Object.keys(cells));
}
function change(next) {
  if (!needSheet()) return;
  const before = {}, after = {};
  for (const [a, c] of Object.entries(next)) {
    const value = !c || empty(c) ? undefined : c;
    if (JSON.stringify(value) === JSON.stringify(get(a))) continue;
    before[a] = clone(get(a)); after[a] = value;
  }
  if (!Object.keys(after).length) return render();
  undoStack.push({ before, after }); if (undoStack.length > 100) undoStack.shift();
  redoStack.length = 0;
  apply(after);
}
function undo() { const e = undoStack.pop(); if (e) { redoStack.push(e); apply(e.before); } }
function redo() { const e = redoStack.pop(); if (e) { undoStack.push(e); apply(e.after); } }

// ── 範囲と書式 ──
const bounds = () => ({ r1: Math.min(anchor[0], cursor[0]), r2: Math.max(anchor[0], cursor[0]), c1: Math.min(anchor[1], cursor[1]), c2: Math.max(anchor[1], cursor[1]) });
function selected() {
  const { r1, r2, c1, c2 } = bounds(), list = [];
  for (let r = r1; r <= r2; r++) for (let c = c1; c <= c2; c++) list.push(name(r, c));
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
  for (let r = r1; r <= r2; r++) for (let c = c1; c <= c2; c++) {
    const sides = { top: r === r1, bottom: r === r2, left: c === c1, right: c === c2 };
    for (const [side, outer] of Object.entries(sides)) {
      if (kind === "none") edge(r, c, side, null);
      else if (kind === "all" || (kind === "outer" && outer) || (kind === "inner" && !outer) || (kind === side && outer)) edge(r, c, side, line);
    }
  }
  change(next);
}

// ── 表示 ──
const CSS_LINE = { thin: "1px solid", thick: "3px solid", double: "3px double", dashed: "1px dashed", dotted: "1px dotted" };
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
  if (data && data.control) td.replaceChildren(widget(a, data, value)); else td.textContent = value;
}
function highlight() {
  const { r1, r2, c1, c2 } = bounds();
  for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
    tds[r][c].classList.toggle("selected", r >= r1 && r <= r2 && c >= c1 && c <= c2 && (r1 !== r2 || c1 !== c2));
    tds[r][c].classList.toggle("active", r === cursor[0] && c === cursor[1]);
  }
  const data = sheet && get(name(...cursor)), s = (data && data.style) || {};
  $("address").textContent = r1 === r2 && c1 === c2 ? name(...cursor) : name(r1, c1) + ":" + name(r2, c2);
  $("formula").value = (data && data.value) || "";
  $("font").value = s.font || ""; $("size").value = s.size || ""; $("align").value = s.align || "";
  for (const k of ["bold", "italic", "underline"]) $(k).setAttribute("aria-pressed", String(Boolean(s[k])));
}
function render() { for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) paint(r, c); highlight(); }
function select(r, c, extend) {
  cursor = [Math.max(0, Math.min(ROWS - 1, r)), Math.max(0, Math.min(COLS - 1, c))];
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
    const value = input.value; input.remove(); paint(r, c);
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
    else select(cursor[0] + move[0], cursor[1] + move[1], extend);
  } else if (mod && key === "&") borders("outer");
  else if (mod && key === "_") borders("none");
  else if (mod && key === "z") undo();
  else if (mod && key === "y") redo();
  else if (mod && key === "b") toggle("bold");
  else if (mod && key === "i") toggle("italic");
  else if (mod && key === "u") toggle("underline");
  else if (mod && key === "p") run(printSetup);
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
  for (let r = r1; r <= r2; r++) lines.push(Array.from({ length: c2 - c1 + 1 }, (_, i) => display(name(r, c1 + i))).join("\t"));
  e.clipboardData.setData("text/plain", lines.join("\n")); e.preventDefault();
});
$("wrap").addEventListener("paste", (e) => {
  if (e.target !== $("wrap") || !sheet) return;
  e.preventDefault();
  const { r1, c1 } = bounds(), next = {};
  e.clipboardData.getData("text/plain").replace(/\r?\n$/, "").split(/\r?\n/).forEach((line, i) => line.split("\t").forEach((value, j) => {
    if (r1 + i < ROWS && c1 + j < COLS) { const a = name(r1 + i, c1 + j); next[a] = draft(a); next[a].value = value; }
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
  if (text.trim()) {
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
      const a = name(r, c), td = tr.insertCell(), data = get(a), value = display(a);
      decorate(td, (data && data.style) || {}, value);
      const kind = data && data.control && data.control.type;
      if (kind === "checkbox") td.textContent = value === "TRUE" ? "☑" : "☐";
      else if (kind === "radio") td.textContent = value === "TRUE" ? "◉" : "○";
      else if (kind !== "button") td.textContent = value;
    }
  };
  // 繰り返す見出し行は thead に置くと、各ページの先頭に出る
  for (let r = r1; r <= r2; r++) row(r < r1 + repeat ? thead : tbody, r);
  if (s.footer) note(table.createTFoot(), s.footer, "footline");
  area.replaceChildren(table);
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
  box.append(close, table.cloneNode(true));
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
$("color").onchange = () => style("color", $("color").value);
$("fill").onchange = () => style("fill", $("fill").value);
$("nocolor").onclick = () => style("color", "");
$("nofill").onclick = () => style("fill", "");
for (const k of ["bold", "italic", "underline"]) $(k).onclick = () => toggle(k);
for (const b of document.querySelectorAll("[data-border]")) b.onclick = () => borders(b.dataset.border);
for (const b of document.querySelectorAll("[data-control]")) b.onclick = () => run(() => control(b.dataset.control));
$("grid").onchange = () => $("table").classList.toggle("nogrid", !$("grid").checked);
$("undo").onclick = undo; $("redo").onclick = redo;
$("form").onclick = () => run(form);
$("printsetup").onclick = () => run(printSetup);
$("formula").onkeydown = (e) => { if (e.key === "Enter" && !e.isComposing && sheet) { commit(name(...cursor), $("formula").value); $("wrap").focus(); } };
$("addtab").onclick = () => run(async () => { await saving; const { sheet: id } = await call("Sheets/Create", { name: unused("Sheet") }); await list(id); });
$("prevtab").onclick = () => step(-1);
$("nexttab").onclick = () => step(1);
$("token").onchange = () => run(() => list());
run(() => list());
