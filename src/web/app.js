"use strict";
const $ = (id) => document.getElementById(id);

async function call(method, body) {
  const headers = { "content-type": "application/json", "x-rkintone": "1" };
  if ($("token").value) headers.authorization = "Bearer " + $("token").value;
  const response = await fetch("/rkintone." + method, { method: "POST", headers, body: JSON.stringify(body) });
  const data = await response.json().catch(() => ({ message: response.statusText }));
  if (!response.ok) throw new Error(data.message);
  return data;
}

const say = (text) => { $("message").textContent = text; };

function element(tag, text) {
  const e = document.createElement(tag);
  if (text !== undefined) e.textContent = text;
  return e;
}

function button(text, action) {
  const b = element("button", text);
  b.type = "button";
  b.onclick = () => run(action);
  return b;
}

async function run(action) {
  $("message").textContent = "";
  try {
    await action();
  } catch (e) {
    $("message").textContent = e.message;
  }
}

let current = null;
let records = [];
let editing = null; // 編集中のレコード
let copying = null; // 内容を写して新しく作るときの元のレコード
let order = null; // 見出しのクリックで決めた並び順。null は一覧の順のまま

// 見出しのボタン。押すたびに 昇順 → 降順 → 元の順
function sortHead(label, key) {
  const th = element("th");
  const b = button(label, () => {
    order = order?.key !== key ? { key, sign: 1 } : order.sign === 1 ? { key, sign: -1 } : null;
    for (const other of th.parentNode.querySelectorAll("th[aria-sort]")) other.removeAttribute("aria-sort");
    for (const mark of th.parentNode.querySelectorAll(".mark")) mark.textContent = "";
    if (order) { th.setAttribute("aria-sort", order.sign === 1 ? "ascending" : "descending"); mark.textContent = order.sign === 1 ? " ▲" : " ▼"; }
    drawRows();
  });
  const mark = element("span");
  mark.className = "mark";
  b.append(mark);
  th.append(b);
  return th;
}

// 空欄はいつも後ろ。数どうしは数として、ほかは日本語の辞書順で比べる
function sortRows(rows) {
  if (!order) return rows;
  const read = (r) => order.key === "#id" ? String(r.id) : order.key === "#status" ? statusOf(r) : r.values[order.key] || "";
  return [...rows].sort((a, b) => {
    const x = read(a), y = read(b);
    if (!x || !y) return !x - !y;
    const n = Number(x), m = Number(y);
    return order.sign * (Number.isFinite(n) && Number.isFinite(m) ? n - m : x.localeCompare(y, "ja", { numeric: true }));
  });
}
let me = {};
const statusOf = (r) => (current.process.statuses.includes(r.status) ? r.status : current.process.statuses[0]);

// 申請・承認の設定は文章で書く。1行目が状態(末尾の ! は編集不可)、2行目からが「操作,元,先,実行できる人|…」
function processText(p) {
  if (!p) return "";
  const first = p.statuses.map((s) => ((p.locked || []).includes(s) ? s + "!" : s)).join(",");
  return [first, ...p.actions.map((a) => [a.name, a.from, a.to, ...(a.by ? [a.by.join("|")] : [])].join(","))].join("\n");
}
function parseProcess(text) {
  const lines = text.split("\n").map((l) => l.trim()).filter(Boolean);
  if (!lines.length) return null;
  const split = (l) => l.split(",").map((s) => s.trim());
  const marked = split(lines[0]).filter(Boolean);
  return {
    statuses: marked.map((s) => s.replace(/!$/, "")),
    locked: marked.filter((s) => s.endsWith("!")).map((s) => s.slice(0, -1)),
    actions: lines.slice(1).map((l) => {
      const [name, from, to, by] = split(l);
      if (!to) throw new Error("操作の行は「操作,元の状態,先の状態」です / Action lines are name,from,to: " + l);
      return { name, from, to, by: by ? by.split("|").map((s) => s.trim()).filter(Boolean) : [] };
    }),
  };
}

// 権限を聞いて、使えないものを隠す。判定はサーバーでも行う
async function session() {
  me = await call("Session/Me", {});
  document.body.classList.toggle("limited", me.limited);
  document.body.classList.toggle("readonly", !me.write);
  $("who").textContent = me.name ? "利用者 / User: " + me.name + (me.write ? "" : "(読み取り専用 / read only)") : me.write ? "" : "読み取り専用 / Read only";
}

async function listApps() {
  const { apps } = await call("Apps/List", {});
  $("apps").replaceChildren(...apps.map((a) => {
    const li = element("li");
    li.append(button(a.name, () => open(a.app)));
    return li;
  }));
}

// 一覧のマス。写真と動画は表紙を出す
function cell(field, value) {
  if (!value || (field.type !== "photo" && field.type !== "video")) return element("td", value);
  const [site, video] = value.split(":");
  const control = video ? { type: "link", provider: site, video } : { type: field.type, media: Number(value) };
  const td = element("td");
  td.append(thumbnail(control, field.label));
  return td;
}

// 入力欄の値を集める。ファイルはここで送る
async function collect() {
  const values = {};
  for (const input of $("inputs").querySelectorAll("input[name], select")) {
    if (input.type !== "file") { values[input.name] = input.value; continue; }
    const link = $("inputs").querySelector('input[data-link="' + CSS.escape(input.name) + '"]');
    const url = link ? link.value.trim() : "";
    if (input.files[0] && url) throw new Error("動画はファイルか URL のどちらか一方にしてください / Choose a file or a URL, not both");
    if (url) {
      const found = parseVideoUrl(url);
      if (!found) throw new Error("対応していない URL です / Unsupported URL");
      values[input.name] = found.provider + ":" + found.video;
    } else if (input.files[0]) values[input.name] = String(await upload(input.files[0]));
    else {
      // 何も選ばなければ元のまま。URL 欄を消した動画は外す
      const before = (editing || copying)?.values[input.name] || "";
      values[input.name] = before.includes(":") ? "" : before;
    }
  }
  return values;
}

async function open(app, view = current && current.app === app ? $("view").value : "") {
  current = await call("Apps/Get", { app });
  const found = await call("Records/List", { app, limit: 500, ...(view ? { view } : {}) });
  drawViews(view);
  records = found.records;
  editing = null;
  copying = null;
  order = null;
  $("search").value = "";
  $("records").dataset.total = found.total;
  $("records").hidden = false;
  $("appname").textContent = current.name;
  const head = element("tr");
  head.append(sortHead("ID", "#id"), ...(current.process ? [sortHead("状態 / Status", "#status")] : []), ...current.fields.map((f) => f.type === "photo" || f.type === "video" ? element("th", f.label) : sortHead(f.label, f.code)), element("th"));
  $("processtext").value = processText(current.process);
  const table = $("records").querySelector("table");
  table.tHead.replaceChildren(head);
  drawRows();
  drawForm();
  const groupable = current.fields.filter((f) => ["text", "choice", "date"].includes(f.type));
  $("group").replaceChildren(new Option("(全体のみ / Overall only)", ""), ...groupable.map((f) => new Option(f.label, f.code)));
  if ($("summary").open) await drawSummary();
}

// 集計の表。行はまとまりと数の項目、列は件数・合計・平均・最小・最大
async function drawSummary() {
  const app = current.app, group = $("group").value;
  const result = await call("Records/Summary", { app, group: group || null });
  if (current.app !== app || $("group").value !== group) return;
  const head = element("tr");
  head.append(...["まとまり / Group", "件数 / Records", "項目 / Field", "合計 / Sum", "平均 / Average", "最小 / Min", "最大 / Max"].map((t) => element("th", t)));
  const label = (code) => current.fields.find((f) => f.code === code).label;
  const rows = [];
  for (const g of [...result.groups, { key: null, count: result.count, totals: result.totals }]) {
    const name = g.key === null ? "全体 / All" : g.key || "(空欄 / empty)";
    const codes = result.fields.filter((c) => g.totals[c]);
    for (const code of codes.length ? codes : [null]) {
      const t = code ? g.totals[code] : null;
      const tr = element("tr");
      tr.append(...[name, g.count, code ? label(code) : "", ...["sum", "average", "min", "max"].map((k) => t ? t[k].toLocaleString("ja-JP", { maximumFractionDigits: 4 }) : "")].map((v) => element("td", v)));
      rows.push(tr);
    }
  }
  const table = $("summary").querySelector("table");
  table.tHead.replaceChildren(head);
  table.tBodies[0].replaceChildren(...rows);
  const field = $("chartfield").value;
  $("chartfield").replaceChildren(...result.fields.map((c) => new Option(label(c), c)));
  if (result.fields.includes(field)) $("chartfield").value = field;
  lastSummary = result;
  drawChart();
}

let lastSummary = null;
// まとまりごとの横棒グラフ。0 を基準に、負の値は左へ伸ばす
function drawChart() {
  const code = $("chartfield").value, key = $("chartvalue").value;
  const bars = (lastSummary ? lastSummary.groups : []).filter((g) => g.totals[code]).map((g) => [g.key || "(空欄)", g.totals[code][key]]);
  if (!bars.length) return $("chart").replaceChildren();
  const low = Math.min(0, ...bars.map((b) => b[1])), high = Math.max(0, ...bars.map((b) => b[1]));
  const left = 160, width = 360, step = 24, x = (v) => left + (v - low) / (high - low || 1) * width;
  const draw = (tag, attributes, text) => {
    const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, v);
    if (text !== undefined) e.textContent = text;
    return e;
  };
  const full = left + width + 110, height = bars.length * step;
  const svg = draw("svg", { width: full, height, viewBox: "0 0 " + full + " " + height, role: "img", "aria-label": "棒グラフ / Bar chart" });
  bars.forEach(([name, value], i) => {
    const y = i * step;
    svg.append(
      draw("text", { x: left - 8, y: y + 16, "text-anchor": "end", fill: "currentColor" }, name.length > 12 ? name.slice(0, 11) + "…" : name),
      draw("rect", { x: Math.min(x(0), x(value)), y: y + 4, width: Math.abs(x(value) - x(0)), height: step - 8, fill: value < 0 ? "#c0392b" : "#2e6fba" }),
      draw("text", { x: Math.max(x(0), x(value)) + 6, y: y + 16, fill: "currentColor" }, value.toLocaleString("ja-JP", { maximumFractionDigits: 4 })),
    );
  });
  $("chart").replaceChildren(svg);
}

// 一覧の条件と検索に合うレコード
function shownRecords() {
  const word = $("search").value.trim().toLowerCase();
  return records.filter((r) => !word || [...Object.values(r.values), current.process ? statusOf(r) : ""].some((v) => v.toLowerCase().includes(word)));
}

let calendarMonth = null; // その月の1日
// 月のカレンダー。日付の項目があるアプリだけに出す
function drawCalendar() {
  const dates = current.fields.filter((f) => f.type === "date");
  $("calendar").hidden = !dates.length;
  if (!dates.length) return;
  const code = dates.some((f) => f.code === $("calfield").value) ? $("calfield").value : dates[0].code;
  $("calfield").replaceChildren(...dates.map((f) => new Option(f.label, f.code)));
  $("calfield").value = code;
  const now = new Date();
  calendarMonth ||= new Date(now.getFullYear(), now.getMonth(), 1);
  const year = calendarMonth.getFullYear(), month = calendarMonth.getMonth();
  const two = (n) => String(n).padStart(2, "0"), prefix = year + "-" + two(month + 1) + "-";
  $("calmonth").textContent = year + "年" + (month + 1) + "月";
  const byDay = new Map();
  for (const r of shownRecords()) {
    const value = r.values[code] || "";
    if (value.startsWith(prefix)) byDay.set(value, [...(byDay.get(value) || []), r]);
  }
  const name = current.fields.find((f) => f.type === "text" || f.type === "choice");
  const head = element("tr");
  head.append(...["日", "月", "火", "水", "木", "金", "土"].map((d) => element("th", d)));
  const cells = Array.from({ length: calendarMonth.getDay() }, () => element("td"));
  for (let day = 1; day <= new Date(year, month + 1, 0).getDate(); day++) {
    const date = prefix + two(day), td = element("td");
    const add = button(String(day), () => {
      editing = null; copying = null; drawForm();
      $("inputs").querySelector('[name="' + CSS.escape(code) + '"]').value = date;
      $("formtitle").scrollIntoView({ block: "nearest" });
    });
    add.className = "day";
    add.disabled = document.body.classList.contains("readonly");
    td.append(add, ...(byDay.get(date) || []).map((r) => {
      const entry = button((name && r.values[name.code]) || "ID " + r.id, () => {
        if (current.process && (current.process.locked || []).includes(statusOf(r))) throw new Error("この状態のレコードは編集できません / Locked");
        editing = r; copying = null; drawForm(); $("formtitle").scrollIntoView({ block: "nearest" });
      });
      entry.className = "entry";
      entry.title = "ID " + r.id;
      entry.disabled = document.body.classList.contains("readonly");
      return entry;
    }));
    cells.push(td);
  }
  while (cells.length % 7) cells.push(element("td"));
  const weeks = [];
  for (let i = 0; i < cells.length; i += 7) { const tr = element("tr"); tr.append(...cells.slice(i, i + 7)); weeks.push(tr); }
  const table = $("calendar").querySelector("table");
  table.tHead.replaceChildren(head);
  table.tBodies[0].replaceChildren(...weeks);
}
function moveMonth(step) {
  calendarMonth = new Date(calendarMonth.getFullYear(), calendarMonth.getMonth() + step, 1);
  drawCalendar();
}
$("calprev").onclick = () => moveMonth(-1);
$("calnext").onclick = () => moveMonth(1);
$("calfield").onchange = drawCalendar;

function drawRows() {
  const app = current.app;
  const shown = shownRecords();
  drawCalendar();
  const total = Number($("records").dataset.total);
  $("count").textContent = shown.length + " / " + total + " 件" + (total > records.length ? "(先頭 " + records.length + " 件を表示・検索)" : "");
  $("records").querySelector("table").tBodies[0].replaceChildren(...sortRows(shown).map((r) => {
    const row = element("tr");
    const last = element("td");
    last.className = "writer";
    const process = current.process, status = process ? statusOf(r) : "";
    if (process) last.append(...process.actions.filter((a) => a.from === status && (!a.by || !me.name || a.by.includes(me.name))).map((a) => button(a.name, async () => {
      if (!confirm("ID " + r.id + ": " + a.name + "(" + a.from + " → " + a.to + ") / Run this action?")) return;
      await call("Records/Act", { app, id: r.id, revision: r.revision, action: a.name });
      await open(app);
    })));
    last.append(button("複製 / Copy", () => { editing = null; copying = r; drawForm(); $("formtitle").scrollIntoView({ block: "nearest" }); }));
    if (!process || !(process.locked || []).includes(status)) last.append(button("編集 / Edit", () => { editing = r; copying = null; drawForm(); $("formtitle").scrollIntoView({ block: "nearest" }); }), button("削除 / Delete", async () => {
      if (!confirm("ID " + r.id + " を削除します。戻せません。 / Delete this record?")) return;
      await call("Records/Delete", { app, id: r.id });
      await open(app);
    }));
    const state = element("td", status);
    state.title = (r.history || []).map((s) => new Date(s.at * 1000).toLocaleString("ja-JP") + " " + (s.by || "-") + " " + s.action + "(" + s.from + " → " + s.to + ")").join("\n");
    const talk = button("コメント / Comments" + (r.comments ? " (" + r.comments.length + ")" : ""), () => showComments(app, r));
    const first = element("td");
    first.append(element("div", r.id), talk);
    row.append(first, ...(process ? [state] : []), ...current.fields.map((f) => cell(f, r.values[f.code] || "")), last);
    return row;
  }));
}

// コメントの窓。閲覧のみの利用者は読むだけ
function showComments(app, record) {
  $("commenttitle").textContent = "ID " + record.id + " のコメント / Comments";
  $("commentlist").replaceChildren(...(record.comments || []).map((c) => {
    const li = element("li");
    li.append(element("small", new Date(c.at * 1000).toLocaleString("ja-JP") + " " + (c.by || "")), element("div", c.text));
    return li;
  }));
  $("commenttext").value = "";
  $("commentsend").onclick = () => run(async () => {
    const text = $("commenttext").value.trim();
    if (!text) return;
    const { record: saved } = await call("Records/Comment", { app, id: record.id, text });
    Object.assign(record, saved);
    drawRows();
    showComments(app, record);
  });
  if (!$("comments").open) $("comments").showModal();
}

function drawForm() {
  const old = (editing || copying)?.values || {};
  $("formtitle").textContent = editing ? "ID " + editing.id + " を編集 / Editing" : copying ? "ID " + copying.id + " を複製して新規 / New copy" : "新しいレコード / New record";
  $("submit").textContent = editing ? "保存 / Save" : "レコードを追加 / Add record";
  $("cancel").hidden = !editing && !copying;
  $("inputs").replaceChildren(...current.fields.filter((f) => f.type !== "calc").map((f) => {
    const p = element("p", f.label + ": ");
    let input;
    if (f.type === "choice") {
      input = element("select");
      input.append(element("option", ""), ...f.options.map((o) => element("option", o)));
    } else {
      input = element("input");
      input.type = f.type === "date" ? "date" : f.type === "photo" || f.type === "video" ? "file" : "text";
      if (input.type === "file") input.accept = f.type === "photo" ? "image/png,image/jpeg,image/gif,image/webp" : "video/mp4,video/webm";
    }
    input.name = f.code;
    input.required = f.required && f.type !== "video" && !(f.type === "photo" && old[f.code]);
    const before = old[f.code] || "";
    if (input.type !== "file") input.value = before;
    else if (before) p.append("(登録済み。選ぶと差し替え) ");
    input.dataset.type = f.type;
    p.append(input);
    if (f.type === "video") {
      const url = element("input");
      url.dataset.link = f.code;
      url.placeholder = "または動画の URL / or a video URL";
      url.size = 40;
      if (before.includes(":")) url.value = { youtube: "https://youtu.be/", vimeo: "https://vimeo.com/", niconico: "https://nico.ms/" }[before.split(":")[0]] + before.split(":")[1];
      p.append(" ", url);
    }
    return p;
  }));
}

function fields(text) {
  return text.split("\n").map((line) => line.trim()).filter(Boolean).map((line) => {
    const [code, label, type = "text", required] = line.split(",").map((s) => s.trim());
    const [kind, options] = type.split(":");
    return { code, label: label || code, type: kind, required: required === "required", options: !options ? [] : kind === "calc" ? [type.slice(5)] : options.split("|") };
  });
}

$("create").onsubmit = (event) => {
  event.preventDefault();
  const form = event.target;
  run(async () => {
    const { app } = await call("Apps/Create", { name: form.elements.name.value, fields: fields(form.elements.fields.value) });
    await listApps();
    await open(app);
  });
};

$("add").onsubmit = (event) => {
  event.preventDefault();
  const app = current.app, target = editing;
  run(async () => {
    const values = await collect();
    if (target) await call("Records/Update", { app, id: target.id, revision: target.revision, values });
    else await call("Records/Add", { app, values });
    await open(app);
  });
};

let appTemplates = [];
async function listTemplates() {
  appTemplates = (await call("AppTemplates/List", {})).templates;
  const groups = new Map();
  for (const t of appTemplates) {
    if (!groups.has(t.group)) { const g = element("optgroup"); g.label = t.group; groups.set(t.group, g); }
    groups.get(t.group).append(new Option(t.name, t.id));
  }
  $("apptemplate").replaceChildren(new Option("ひな形を選ぶ(" + appTemplates.length + "種類)/ Choose", ""), ...groups.values());
}
$("apptemplate").onchange = () => {
  const t = appTemplates.find((t) => t.id === $("apptemplate").value);
  $("templatefields").textContent = t ? "項目: " + t.fields.map((f) => f.label + (f.type === "calc" ? "(自動計算)" : "")).join("、") : "";
};
$("useapptemplate").onclick = () => run(async () => {
  const template = $("apptemplate").value;
  if (!template) throw new Error("ひな形を選んでください / Choose a template");
  const { app } = await call("AppTemplates/Use", { template });
  await listApps();
  await open(app);
});
$("processexample").onclick = () => { $("processtext").value = "下書き,申請中,承認!,差戻し\n申請,下書き,申請中\n承認する,申請中,承認\n差し戻す,申請中,差戻し\n再申請,差戻し,申請中"; };
$("processsave").onclick = () => run(async () => {
  if (!current) return;
  const app = current.app;
  await call("Process/Set", { app, process: parseProcess($("processtext").value) });
  await open(app);
  say("申請・承認の設定を保存しました / Process saved");
});
const OPS = [["eq", "=(同じ)"], ["ne", "≠(違う)"], ["contains", "含む"], ["gt", ">"], ["ge", "≥"], ["lt", "<"], ["le", "≤"]];
function fieldOptions() {
  return [new Option("—", ""), ...(current.process ? [new Option("状態 / Status", "$status")] : []), ...current.fields.map((f) => new Option(f.label, f.code))];
}
// 一覧の選び直しと、条件の欄を作る。欄には選んでいる一覧の内容を入れる
function drawViews(name) {
  const views = current.views || [], view = views.find((v) => v.name === name);
  $("view").replaceChildren(new Option("すべて / All", ""), ...views.map((v) => new Option(v.name, v.name)));
  $("view").value = view ? name : "";
  $("viewname").value = view ? name : "";
  $("conditions").replaceChildren(...[0, 1, 2].map((i) => {
    const row = element("p"), field = element("select"), op = element("select"), value = element("input");
    const f = view && (view.filters || [])[i];
    field.append(...fieldOptions()); op.append(...OPS.map(([v, t]) => new Option(t, v)));
    if (f) { field.value = f.field; op.value = f.op; value.value = f.value; }
    row.append("条件 / Condition " + (i + 1) + ": ", field, " ", op, " ", value);
    return row;
  }));
  $("sort").replaceChildren(...fieldOptions());
  $("sort").value = (view && view.sort) || "";
  $("sortdesc").checked = Boolean(view && view.desc);
}
async function saveViews(views, show) {
  const app = current.app;
  await call("Views/Set", { app, views });
  await open(app, show);
}
$("view").onchange = () => run(() => open(current.app, $("view").value));
$("viewsave").onclick = () => run(async () => {
  const name = $("viewname").value.trim();
  if (!name) throw new Error("一覧の名前を入れてください / Name the view");
  // 3つより多い条件を持つ一覧は、欄に無い分を残す
  const old = (current.views || []).find((v) => v.name === name);
  const filters = [...$("conditions").children].map((row) => { const [field, op] = row.querySelectorAll("select"); return { field: field.value, op: op.value, value: row.querySelector("input").value }; }).filter((f) => f.field);
  const view = { name, filters: [...filters, ...((old && old.filters) || []).slice(3)], sort: $("sort").value || null, desc: $("sortdesc").checked };
  await saveViews(old ? current.views.map((v) => (v.name === name ? view : v)) : [...(current.views || []), view], name);
});
$("viewdelete").onclick = () => run(async () => {
  const name = $("view").value;
  if (!name || !confirm("一覧「" + name + "」を削除しますか / Delete this view?")) return;
  await saveViews(current.views.filter((v) => v.name !== name), "");
});
$("commentclose").onclick = () => $("comments").close();
$("search").oninput = drawRows;
$("group").onchange = () => run(drawSummary);
$("chartfield").onchange = $("chartvalue").onchange = drawChart;
$("summary").ontoggle = () => { if ($("summary").open && current) run(drawSummary); };
$("cancel").onclick = () => { editing = null; copying = null; drawForm(); };

$("prunemedia").onclick = () => run(async () => {
  if (!confirm("どのレコード・表・テンプレートからも使われていない写真・動画を削除します。戻せません。 / Remove unused files? This cannot be undone.")) return;
  const { removed } = await call("Media/Prune", {});
  say(removed + " 件を削除しました / removed");
});

$("export").onclick = () => run(async () => {
  const { csv } = await call("Records/Export", { app: current.app });
  const link = element("a");
  // 先頭の BOM は、表計算ソフトが UTF-8 と分かるようにするため
  link.href = URL.createObjectURL(new Blob(["﻿", csv], { type: "text/csv" }));
  link.download = "rkintone-app" + current.app + ".csv";
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
});

$("import").onchange = (event) => {
  const input = event.target;
  const file = input.files[0];
  input.value = "";
  if (!file) return;
  run(async () => {
    const app = current.app;
    let csv;
    try {
      csv = new TextDecoder("utf-8", { fatal: true }).decode(await file.arrayBuffer());
    } catch {
      throw new Error("CSV は UTF-8 で保存してください / Save the CSV as UTF-8");
    }
    const { added } = await call("Records/Import", { app, csv });
    await open(app);
    $("message").textContent = added + " 件を登録しました / records added";
  });
};

// ── データベース(名前の表示・変更・バックアップ・中身を空に) ──
async function loadDatabase() {
  const info = await call("Database/Get", {});
  $("dbname").value = info.name;
  $("dbinfo").textContent = "アプリ " + info.apps + "・レコード " + info.records + "・表 " + info.sheets + "・サイト " + info.sites + "・テンプレート " + info.templates +
    " / apps " + info.apps + ", records " + info.records + ", sheets " + info.sheets + ", sites " + info.sites + ", templates " + info.templates;
  const subject = encodeURIComponent(info.name + " のバックアップ / backup"), body = encodeURIComponent("ダウンロードしたバックアップのファイルを添付してください。 / Attach the downloaded backup file.");
  $("dbgmail").href = "https://mail.google.com/mail/?view=cm&fs=1&su=" + subject + "&body=" + body;
  $("dboutlook").href = "https://outlook.live.com/mail/0/deeplink/compose?subject=" + subject + "&body=" + body;
}
$("dbrename").onclick = () => run(async () => { await call("Database/Rename", { name: $("dbname").value }); await loadDatabase(); $("message").textContent = "名前を変更しました / Renamed"; });
$("dbbackup").onclick = () => run(() => exportPackage({}));
$("dbclear").onclick = () => run(async () => {
  const name = $("dbname").value;
  const typed = prompt("すべてのアプリ・レコード・表・サイト・テンプレートを消します。元に戻せません。続けるには、データベースの名前を入力してください。\nThis deletes everything and cannot be undone. Type the database name to continue:\n" + name);
  if (typed === null) return;
  await call("Database/Clear", { confirm: typed });
  await listApps(); await loadDatabase();
  $("message").textContent = "中身を消しました / Cleared";
});

// ── Access の取り込み ──
function bytesToBase64(bytes) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}
$("importaccess").onchange = (event) => {
  const file = event.target.files[0];
  event.target.value = "";
  if (!file) return;
  run(async () => {
    if (file.size > 35 * 1024 * 1024) throw new Error("ファイルが大きすぎます(約35MBまで) / The file is too large (about 35 MB)");
    $("message").textContent = "取り込み中 / Importing";
    const body = { data_base64: bytesToBase64(new Uint8Array(await file.arrayBuffer())) };
    if ($("accesspassword").value) body.password = $("accesspassword").value;
    const done = await call("Access/Import", body);
    await listApps(); await loadDatabase();
    const box = $("accessreport");
    box.replaceChildren();
    const add = (tag, text) => { const e = element(tag, text); box.append(e); return e; };
    add("h3", "取り込みの報告 / Import report");
    const notes = add("pre", done.notes.join("\n"));
    notes.style.whiteSpace = "pre-wrap";
    for (const [title, list, key] of [["保存済みのクエリ(SQL) / Saved queries", done.queries, "sql"], ["VBA のソース(pl2pl vba2py で Python にできます) / VBA source", done.vba, "source"]]) {
      if (!list.length) continue;
      const details = add("details", "");
      details.append(element("summary", title + ": " + list.length));
      for (const item of list) { details.append(element("h4", item.name)); const pre = element("pre", item[key]); pre.style.whiteSpace = "pre-wrap"; details.append(pre); }
    }
    box.hidden = false;
    $("message").textContent = done.apps + " 個のアプリを取り込みました / apps imported";
  });
};

async function exportPackage(only) {
  const { package: data } = await call("Data/Export", only);
  const link = element("a");
  link.href = URL.createObjectURL(new Blob([JSON.stringify(data)], { type: "application/json" }));
  link.download = "rkintone-" + new Date().toISOString().slice(0, 10) + ".json";
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}
$("exportall").onclick = () => run(() => exportPackage({}));
$("exportapp").onclick = () => run(() => { if (!current) throw new Error("先にアプリを開いてください / Open an app first"); return exportPackage({ app: current.app }); });
$("importall").onchange = (event) => {
  const file = event.target.files[0];
  event.target.value = "";
  if (!file) return;
  run(async () => {
    const added = await call("Data/Import", { package: JSON.parse(await file.text()) });
    await listApps();
    $("message").textContent = "読み込みました / Imported: アプリ " + added.apps + "、表 " + added.sheets + "、テンプレート " + added.templates;
  });
};

async function start() {
  // 前の利用者の画面を残さない
  current = null; $("records").hidden = true; $("apps").replaceChildren(); $("who").textContent = "";
  await session(); await listApps(); await listTemplates(); await loadDatabase();
}
$("token").onchange = () => run(start);
run(start);

// スクリプトの変換(Scripts/Convert)。結果は文字として表示するだけで、実行しない。
$("convrun").onclick = () => run(async () => {
  const done = await call("Scripts/Convert", { from: $("convfrom").value, to: $("convto").value, source: $("convsource").value });
  const out = $("convout");
  out.textContent = done.code;
  out.hidden = false;
  say("変換しました / Converted");
});
