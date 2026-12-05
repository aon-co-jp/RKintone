"use strict";
// マスの番地と計算式。表の画面と、出力した画面の両方で使う。式の解析は自前で、eval は使わない。
const ROWS = 200;
const name = (r, c) => String.fromCharCode(65 + c) + (r + 1);
const position = (a) => [Number(a.slice(1)) - 1, a.charCodeAt(0) - 65];
const isAddress = (a) => /^[A-Z][1-9]\d*$/.test(a) && position(a)[0] < ROWS;

// 文字列、参照($ 付きも)、数、名前、2文字の演算子、その他1文字
const TOKEN = /"(?:[^"]|"")*"?|\$?[A-Za-z]\$?\d+(?![A-Za-z0-9_])|\d+(?:\.\d+)?|[A-Za-z][A-Za-z0-9_.]*|<=|>=|<>|#REF!|\s+|./g;
const REF = /^(\$?)([A-Za-z])(\$?)(\d+)$/;
class Fault extends Error {}
const fault = (code) => new Fault(code);

function parseFormula(text) {
  const tokens = (text.match(TOKEN) || []).filter((t) => !/^\s+$/.test(t));
  let i = 0, depth = 0;
  const peek = () => tokens[i];
  const take = (t) => { if (tokens[i] !== t) throw fault("#ERROR"); i++; };
  const address = (t) => { const m = REF.exec(t || ""); const a = m && m[2].toUpperCase() + m[4]; return a && isAddress(a) ? a : null; };
  function atom() {
    const t = tokens[i++];
    if (t === undefined || ++depth > 100) throw fault("#ERROR");
    let node;
    if (t === "-" || t === "+") node = { sign: t, value: atom() };
    else if (t === "(") { node = expression(); take(")"); }
    else if (t[0] === '"') { if (t.length < 2 || !t.endsWith('"')) throw fault("#ERROR"); node = { literal: t.slice(1, -1).replace(/""/g, '"') }; }
    else if (/^\d/.test(t)) node = { literal: Number(t) };
    else if (t === "#REF!") throw fault("#REF!");
    else if (REF.test(t)) {
      const a = address(t);
      if (!a) throw fault("#REF!");
      if (peek() === ":") { i++; const b = address(tokens[i++]); if (!b) throw fault("#REF!"); node = { range: [a, b] }; }
      else node = { ref: a };
    } else if (/^[A-Za-z]/.test(t)) {
      const word = t.toUpperCase();
      if (word === "TRUE" || word === "FALSE") node = { literal: word === "TRUE" };
      else {
        if (peek() !== "(") throw fault("#NAME?");
        i++;
        const args = [];
        if (peek() !== ")") for (;;) { args.push(expression()); if (peek() !== ",") break; i++; }
        take(")");
        node = { call: word, args };
      }
    } else throw fault("#ERROR");
    depth--;
    return node;
  }
  const level = (operators, next) => () => {
    let node = next();
    for (let n = 0; operators.includes(peek()); n++) { if (n > 500) throw fault("#ERROR"); const op = tokens[i++]; node = { op, left: node, right: next() }; }
    return node;
  };
  const power = level(["^"], atom);
  const product = level(["*", "/"], power);
  const sum = level(["+", "-"], product);
  const join = level(["&"], sum);
  const expression = level(["=", "<>", "<", "<=", ">", ">="], join);
  const tree = expression();
  if (i !== tokens.length) throw fault("#ERROR");
  return tree;
}

// 値は数・文字列・真偽値。空のマスは null。
function cellValue(a, seen) {
  const raw = (sheet && get(a) && get(a).value) || "";
  if (raw === "") return null;
  if (raw.startsWith("'")) return raw.slice(1);
  if (raw.startsWith("=")) {
    if (seen.has(a) || seen.size > 200) throw fault("#CIRC!");
    seen.add(a);
    try { return run_(parseFormula(raw.slice(1)), seen); } finally { seen.delete(a); }
  }
  if (raw === "TRUE" || raw === "FALSE") return raw === "TRUE";
  return /^\s*[-+]?(\d+(\.\d*)?|\.\d+)([eE][-+]?\d+)?\s*$/.test(raw) ? Number(raw) : raw;
}
const toNumber = (v) => {
  if (v === null) return 0;
  if (typeof v === "boolean") return v ? 1 : 0;
  const n = typeof v === "number" ? v : v.trim() === "" ? NaN : Number(v);
  if (!Number.isFinite(n)) throw fault("#VALUE!");
  return n;
};
const toText = (v) => (v === null ? "" : typeof v === "boolean" ? (v ? "TRUE" : "FALSE") : typeof v === "number" ? String(Number(v.toPrecision(15))) : v);
const truth = (v) => { if (typeof v === "string" && /^(true|false)$/i.test(v)) return v.toUpperCase() === "TRUE"; return toNumber(v) !== 0; };
function compare(a, b) {
  if (a === null) a = typeof b === "string" ? "" : 0;
  if (b === null) b = typeof a === "string" ? "" : 0;
  if (typeof a === "string" && typeof b === "string") { a = a.toUpperCase(); b = b.toUpperCase(); }
  else if (typeof a === "string") return 1;
  else if (typeof b === "string") return -1;
  return a < b ? -1 : a > b ? 1 : 0;
}
// 範囲は行の並び
function grid(node, seen) {
  if (!node || !(node.range || node.ref)) throw fault("#VALUE!");
  const [from, to] = node.range || [node.ref, node.ref], a = position(from), b = position(to), rows = [];
  for (let r = Math.min(a[0], b[0]); r <= Math.max(a[0], b[0]); r++) {
    const row = [];
    for (let c = Math.min(a[1], b[1]); c <= Math.max(a[1], b[1]); c++) row.push(cellValue(name(r, c), seen));
    rows.push(row);
  }
  return rows;
}
// 条件 ">=10" "<>x" "abc" に合うか
function matches(value, criterion) {
  const m = /^(<=|>=|<>|=|<|>)?([\s\S]*)$/.exec(toText(criterion));
  const op = m[1] || "=", wanted = m[2];
  const number = wanted.trim() !== "" && Number.isFinite(Number(wanted));
  if (number && typeof value !== "number") return op === "<>";
  if (!number && op !== "=" && op !== "<>" && typeof value !== "string") return false;
  const c = number ? compare(value, Number(wanted)) : compare(toText(value), wanted);
  return { "=": c === 0, "<>": c !== 0, "<": c < 0, "<=": c <= 0, ">": c > 0, ">=": c >= 0 }[op];
}
function round(x, digits, how) {
  const d = Math.trunc(digits);
  if (Math.abs(d) > 15) throw fault("#VALUE!");
  const scaled = Number((Math.abs(x) * 10 ** d).toPrecision(15));
  return (Math.sign(x) * how(scaled)) / 10 ** d;
}
function call_(f, args, seen) {
  const need = (min, max = min) => { if (args.length < min || args.length > max) throw fault("#VALUE!"); };
  const value = (i) => run_(args[i], seen);
  const num = (i) => toNumber(value(i));
  const str = (i) => toText(value(i));
  // 範囲の中の数だけを集める。直接書いた値は数に直す
  const numbers = () => args.flatMap((a) => (a.range || a.ref ? grid(a, seen).flat().filter((v) => typeof v === "number") : [toNumber(run_(a, seen))]));
  const count = (i) => { const n = Math.trunc(num(i)); if (n < 0) throw fault("#VALUE!"); return n; };
  switch (f) {
    case "SUM": return numbers().reduce((x, y) => x + y, 0);
    case "AVERAGE": { const v = numbers(); if (!v.length) throw fault("#DIV/0!"); return v.reduce((x, y) => x + y, 0) / v.length; }
    case "MIN": { const v = numbers(); return v.length ? Math.min(...v) : 0; }
    case "MAX": { const v = numbers(); return v.length ? Math.max(...v) : 0; }
    case "COUNT": return numbers().length;
    case "COUNTA": return args.flatMap((a) => (a.range || a.ref ? grid(a, seen).flat() : [run_(a, seen)])).filter((v) => v !== null && v !== "").length;
    case "INT": need(1); return Math.floor(Number(num(0).toPrecision(12)));
    case "ABS": need(1); return Math.abs(num(0));
    case "MOD": { need(2); const a = num(0), b = num(1); if (b === 0) throw fault("#DIV/0!"); return a - b * Math.floor(a / b); }
    case "ROUND": need(2); return round(num(0), num(1), Math.round);
    case "ROUNDUP": need(2); return round(num(0), num(1), Math.ceil);
    case "ROUNDDOWN": need(2); return round(num(0), num(1), Math.floor);
    case "IF": need(2, 3); return truth(value(0)) ? value(1) : args.length > 2 ? value(2) : false;
    case "IFERROR": need(2); try { return value(0); } catch (e) { if (e instanceof Fault && e.message !== "#CIRC!") return value(1); throw e; }
    case "AND": case "OR": { need(1, 255); const all = args.map((_, i) => truth(value(i))); return f === "AND" ? all.every(Boolean) : all.some(Boolean); }
    case "NOT": need(1); return !truth(value(0));
    case "COUNTIF": { need(2); const c = value(1); return grid(args[0], seen).flat().filter((v) => matches(v, c)).length; }
    case "SUMIF": {
      need(2, 3);
      const keys = grid(args[0], seen), c = value(1), values = args.length > 2 ? grid(args[2], seen) : keys;
      return keys.reduce((total, row, r) => total + row.reduce((t, v, k) => { const x = values[r] && values[r][k]; return t + (matches(v, c) && typeof x === "number" ? x : 0); }, 0), 0);
    }
    case "VLOOKUP": {
      need(3, 4);
      const key = value(0), table = grid(args[1], seen), column = Math.trunc(num(2)), near = args.length < 4 || truth(value(3));
      if (column < 1 || column > table[0].length) throw fault("#REF!");
      let found = null;
      for (const row of table) {
        if (row[0] === null || typeof row[0] !== typeof key) continue;
        const c = compare(row[0], key);
        if (c === 0) { found = row; break; }
        if (near && c < 0) found = row; else if (near) break;
      }
      if (!found) throw fault("#N/A");
      return found[column - 1];
    }
    case "LEN": need(1); return [...str(0)].length;
    case "LEFT": need(1, 2); return [...str(0)].slice(0, args.length > 1 ? count(1) : 1).join("");
    case "RIGHT": { need(1, 2); const s = [...str(0)], n = args.length > 1 ? count(1) : 1; return s.slice(Math.max(0, s.length - n)).join(""); }
    case "MID": { need(3); const from = count(1); if (from < 1) throw fault("#VALUE!"); return [...str(0)].slice(from - 1, from - 1 + count(2)).join(""); }
    case "CONCAT": case "CONCATENATE": return args.flatMap((a) => (a.range ? grid(a, seen).flat() : [run_(a, seen)])).map(toText).join("");
    case "TRIM": need(1); return str(0).replace(/ +/g, " ").replace(/^ | $/g, "");
    case "UPPER": need(1); return str(0).toUpperCase();
    case "LOWER": need(1); return str(0).toLowerCase();
    case "TODAY": { need(0); const d = new Date(), two = (n) => String(n).padStart(2, "0"); return d.getFullYear() + "-" + two(d.getMonth() + 1) + "-" + two(d.getDate()); }
    default: throw fault("#NAME?");
  }
}
function run_(node, seen) {
  if ("literal" in node) return node.literal;
  if (node.ref) return cellValue(node.ref, seen);
  if (node.range) throw fault("#VALUE!");
  if (node.sign) { const v = toNumber(run_(node.value, seen)); return node.sign === "-" ? -v : v; }
  if (node.call) { const out = call_(node.call, node.args, seen); if (typeof out === "string" && out.length > 4096) throw fault("#VALUE!"); return out; }
  const a = run_(node.left, seen), b = run_(node.right, seen);
  if (node.op === "&") { const out = toText(a) + toText(b); if (out.length > 4096) throw fault("#VALUE!"); return out; }
  if (["=", "<>", "<", "<=", ">", ">="].includes(node.op)) {
    const c = compare(a, b);
    return { "=": c === 0, "<>": c !== 0, "<": c < 0, "<=": c <= 0, ">": c > 0, ">=": c >= 0 }[node.op];
  }
  const x = toNumber(a), y = toNumber(b);
  if (node.op === "/" && y === 0) throw fault("#DIV/0!");
  const out = node.op === "+" ? x + y : node.op === "-" ? x - y : node.op === "*" ? x * y : node.op === "/" ? x / y : x ** y;
  if (!Number.isFinite(out)) throw fault("#NUM!");
  return out;
}
function display(a) {
  const value = (sheet && get(a) && get(a).value) || "";
  // 先頭の ' は「式ではなく文字」の印
  if (value.startsWith("'")) return value.slice(1);
  if (!value.startsWith("=")) return value;
  try { const out = cellValue(a, new Set()); return out === null ? "0" : toText(out); }
  catch (e) { return e instanceof Fault ? e.message : "#ERROR"; }
}

// ── 式の中の参照の書き換え(行や列の挿入・削除、下へのコピー、並べ替え) ──
// move(行, 列, 行が固定か, 列が固定か) は新しい [行, 列] か、無くなったとき null を返す。
function rewrite(value, move) {
  if (!value.startsWith("=")) return value;
  const one = (token) => {
    const m = REF.exec(token), to = move(Number(m[4]) - 1, m[2].toUpperCase().charCodeAt(0) - 65, m[3] === "$", m[1] === "$");
    if (!to || to[0] < 0 || to[0] >= ROWS || to[1] < 0 || to[1] >= 26) return "#REF!";
    return m[1] + String.fromCharCode(65 + to[1]) + m[3] + (to[0] + 1);
  };
  return "=" + (value.slice(1).match(TOKEN) || []).map((t) => (t[0] !== '"' && REF.test(t) ? one(t) : t)).join("");
}
// 行または列の挿入(count > 0)・削除(count < 0)で、式の参照を直す。範囲の端が消えるときは範囲を縮める
function shiftReferences(value, axis, at, count) {
  if (!value.startsWith("=")) return value;
  const tokens = value.slice(1).match(TOKEN) || [], removed = -count;
  const index = (m) => (axis === 0 ? Number(m[4]) - 1 : m[2].toUpperCase().charCodeAt(0) - 65);
  const gone = (n) => count < 0 && n >= at && n < at + removed;
  const moved = (n) => (n < at ? n : count < 0 && n < at + removed ? at : n + count);
  const write = (m, n) => {
    if (n < 0 || n >= (axis === 0 ? ROWS : 26)) return "#REF!";
    return axis === 0 ? m[1] + m[2].toUpperCase() + m[3] + (n + 1) : m[1] + String.fromCharCode(65 + n) + m[3] + m[4];
  };
  const out = [...tokens];
  for (let i = 0; i < tokens.length; i++) {
    const m = tokens[i][0] !== '"' && REF.exec(tokens[i]);
    if (!m) continue;
    const end = tokens[i + 1] === ":" && REF.exec(tokens[i + 2] || "");
    if (end) {
      let a = index(m), b = index(end);
      const low = Math.min(a, b), high = Math.max(a, b);
      if (gone(low) && gone(high)) { out[i] = "#REF!"; out[i + 1] = ""; out[i + 2] = ""; }
      else {
        const fix = (n) => (gone(n) ? (n === low ? at : at - 1) : moved(n));
        a = fix(a); b = fix(b);
        out[i] = write(m, a); out[i + 2] = write(end, b);
      }
      i += 2;
    } else out[i] = gone(index(m)) ? "#REF!" : write(m, moved(index(m)));
  }
  return "=" + out.join("");
}

// 表示形式。数でない値(文字やエラー)はそのまま返す / number formats; non-numbers pass through
function formatValue(value, kind) {
  const n = Number(value);
  if (!kind || value === "" || !Number.isFinite(n)) return value;
  const text = (v, digits, group) => v.toLocaleString("en-US", { minimumFractionDigits: digits, maximumFractionDigits: digits, useGrouping: group });
  if (kind === "integer") return text(n, 0, false);
  if (kind === "decimal") return text(n, 2, false);
  if (kind === "comma") return n.toLocaleString("en-US", { maximumFractionDigits: 10 });
  if (kind === "yen") return (n < 0 && Math.round(n) !== 0 ? "-¥" : "¥") + text(Math.abs(n), 0, true);
  if (kind === "percent") return n.toLocaleString("en-US", { maximumFractionDigits: 2, useGrouping: false, style: "percent" });
  return value;
}

// フィルター。見出し行の下の、空の行までを対象に、条件に合わない行の番号(0始まり)を返す。
// 条件が = <> < <= > >= で始まれば比較、それ以外は「含む」(大文字小文字を区別しない)
// マスが条件に合うか。記号で始まらなければ「その文字を含む」
function meets(a, text) {
  const shown = display(a);
  if (!/^(<=|>=|<>|=|<|>)/.test(text)) return shown.toLowerCase().includes(text.toLowerCase());
  let value;
  try { value = cellValue(a, new Set()); } catch { value = shown; }
  return matches(value, text);
}
// マスに当てはまる条件付き書式。空のマスには当てない
function highlights(a, rules) {
  if (display(a) === "") return [];
  const [r, c] = position(a);
  return (rules || []).filter((rule) => {
    const [from, to] = rule.range.split(":").map(position);
    return r >= from[0] && r <= to[0] && c >= from[1] && c <= to[1] && meets(a, rule.when);
  });
}
function filteredRows(header, filters) {
  const used = new Set(Object.keys(sheet.cells).filter((a) => sheet.cells[a].value).map((a) => position(a)[0]));
  const hidden = [];
  for (let r = header + 1; r < ROWS && used.has(r); r++) {
    const keep = Object.entries(filters).every(([c, text]) => {
      return meets(name(r, Number(c)), text);
    });
    if (!keep) hidden.push(r);
  }
  return hidden;
}
