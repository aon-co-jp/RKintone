// 出力した表の画面。式の計算は formula.js と同じもの。
const config = JSON.parse(document.getElementById("config").textContent);
var sheet = { cells: config.cells };
const get = (a) => sheet.cells[a];
const CSS_LINE = { thin: "1px solid", thick: "3px solid", double: "3px double", dashed: "1px dashed", dotted: "1px dotted" };

function size() {
  let rows = 1, cols = 1;
  for (const a of Object.keys(sheet.cells)) { const [r, c] = position(a); rows = Math.max(rows, r + 1); cols = Math.max(cols, c + 1); }
  return [rows, cols];
}
function entry(a) { return (sheet.cells[a] = sheet.cells[a] || { value: "", style: {} }); }
function widget(a, cell, value) {
  const control = cell.control;
  if (control.type === "photo" || control.type === "video") { const s = document.createElement("span"); s.textContent = control.type === "photo" ? "[写真 / photo]" : "[動画 / video]"; return s; }
  if (control.type === "link") {
    const l = document.createElement("a");
    l.href = { youtube: "https://www.youtube.com/watch?v=", vimeo: "https://vimeo.com/", niconico: "https://www.nicovideo.jp/watch/" }[control.provider] + encodeURIComponent(control.video);
    l.textContent = "[動画 / video]"; l.target = "_blank"; l.rel = "noopener noreferrer";
    return l;
  }
  if (control.type === "button") {
    const b = document.createElement("button");
    b.type = "button"; b.textContent = control.label;
    b.onclick = () => { const t = entry(control.target), n = Number(t.value || 0); if (!Number.isNaN(n)) { t.value = String(Number((n + control.amount).toPrecision(15))); draw(); } };
    return b;
  }
  const input = document.createElement("input");
  input.type = control.type === "slider" ? "range" : control.type;
  input.setAttribute("aria-label", a);
  if (control.type === "slider") {
    input.min = control.min; input.max = control.max; input.step = control.step; input.value = value === "" ? control.min : value; input.title = value;
    input.onchange = () => { cell.value = input.value; draw(); };
  } else {
    input.checked = value === "TRUE"; input.name = control.group || a;
    input.onchange = () => {
      if (control.type === "radio") for (const o of Object.values(sheet.cells)) if (o.control && o.control.type === "radio" && o.control.group === control.group) o.value = "";
      cell.value = input.checked ? "TRUE" : ""; draw();
    };
  }
  return input;
}
function draw() {
  const [rows, cols] = size(), table = document.getElementById("table");
  table.replaceChildren();
  for (let r = 0; r < rows; r++) {
    const tr = table.insertRow();
    for (let c = 0; c < cols; c++) {
      const a = name(r, c), td = tr.insertCell(), cell = get(a);
      const layout = config.layout || {}, width = (layout.widths || {})[String.fromCharCode(65 + c)], height = (layout.heights || {})[r + 1];
      if (width) td.style.width = td.style.minWidth = width + "px";
      if (height) td.style.height = height + "px";
      if (!cell) continue;
      const s = cell.style || {}, value = display(a);
      if (s.font) td.style.fontFamily = ["serif", "sans-serif", "monospace"].includes(s.font) ? s.font : '"' + s.font + '"';
      if (s.size) td.style.fontSize = s.size + "pt";
      if (s.bold) td.style.fontWeight = "bold";
      if (s.italic) td.style.fontStyle = "italic";
      if (s.underline) td.style.textDecoration = "underline";
      if (s.color) td.style.color = s.color;
      if (s.fill) td.style.backgroundColor = s.fill;
      for (const side of ["top", "right", "bottom", "left"]) if (s[side]) td.style.setProperty("border-" + side, CSS_LINE[s[side].line] + " " + s[side].color);
      td.style.textAlign = s.align || (value !== "" && !Number.isNaN(Number(value)) ? "right" : "left");
      if (cell.control) td.append(widget(a, cell, value));
      else if (!(cell.value || "").startsWith("=") && value !== "" && !Number.isNaN(Number(value))) {
        // 入力欄(数値)は書き換えると再計算する
        const input = document.createElement("input");
        input.value = value; input.size = 8; input.style.textAlign = "right"; input.setAttribute("aria-label", a);
        input.onchange = () => { cell.value = input.value; draw(); };
        td.append(input);
      } else td.textContent = formatValue(value, s.format);
    }
  }
}
document.title = config.name;
document.getElementById("title").textContent = config.name;
document.documentElement.lang = config.languages[0];
draw();
