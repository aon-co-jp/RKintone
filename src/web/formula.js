"use strict";
// マスの番地と計算式。表の画面と、出力した画面の両方で使う。
const ROWS = 200;
const name = (r, c) => String.fromCharCode(65 + c) + (r + 1);
const position = (a) => [Number(a.slice(1)) - 1, a.charCodeAt(0) - 65];
const isAddress = (a) => /^[A-Z][1-9]\d*$/.test(a) && position(a)[0] < ROWS;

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

