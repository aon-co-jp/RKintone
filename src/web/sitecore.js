"use strict";
// ホームページの組み立て(編集画面と書き出しで共通)とひな形。文字はすべて textContent で入れる。
const KINDS = {
  hero: "大見出し帯 / Hero", heading: "見出し / Heading", text: "文章 / Text", image: "写真 / Image", button: "ボタン / Button",
  list: "箇条書き / List", table: "表 / Table", cards: "横並びカード / Cards", gallery: "写真ギャラリー / Gallery", map: "地図 / Map", news: "お知らせ / News", steps: "ご利用の流れ / Steps", faq: "よくある質問 / FAQ", split: "写真と文章 / Image and text", video: "動画 / Video", contact: "お問い合わせ / Contact",
  records: "アプリの一覧 / App records", entry: "登録フォーム / Entry form", board: "登録データの一覧と削除 / Data list with delete", divider: "区切り線 / Divider", spacer: "余白 / Spacer",
};
// 今日の日付(その場所の時刻で)
function today() {
  const d = new Date(), two = (n) => String(n).padStart(2, "0");
  return d.getFullYear() + "-" + two(d.getMonth() + 1) + "-" + two(d.getDate());
}
function newBlock(kind) {
  const b = { kind, title: "", text: "", label: "", link: "", media: 0, items: [], align: "", color: "", background: "", size: 0, provider: null, video: "", app: 0 };
  if (kind === "hero") Object.assign(b, { title: "ようこそ", text: "ここに紹介文を書きます。", label: "詳しく見る", align: "center", background: "#eaf2fb" });
  if (kind === "heading") b.title = "見出し";
  if (kind === "text") b.text = "ここに文章を書きます。";
  if (kind === "image") b.size = 100;
  if (kind === "button") Object.assign(b, { label: "ボタン", align: "center" });
  if (kind === "list") b.text = "項目1\n項目2\n項目3";
  if (kind === "table") b.text = "品名|価格\nコーヒー|400円\n紅茶|400円";
  if (kind === "cards") b.items = [1, 2, 3].map((n) => ({ title: "特長 " + n, text: "説明を書きます。", media: 0, link: "" }));
  if (kind === "contact") Object.assign(b, { title: "お問い合わせ", text: "お気軽にご連絡ください。", label: "メールを送る", link: "mailto:info@example.com" });
  if (kind === "entry") Object.assign(b, { title: "新規登録", label: "登録する" });
  if (kind === "board") b.title = "登録データ";
  if (kind === "spacer") b.size = 40;
  if (kind === "split") Object.assign(b, { title: "私たちについて", text: "写真の横に説明を書きます。", align: "left" });
  if (kind === "faq") Object.assign(b, { title: "よくある質問", items: [{ title: "予約は必要ですか。", text: "予約なしでもご利用いただけます。", media: 0, link: "" }, { title: "駐車場はありますか。", text: "3台分あります。", media: 0, link: "" }] });
  if (kind === "gallery") b.title = "ギャラリー";
  if (kind === "news") Object.assign(b, { title: "お知らせ", items: [{ title: today(), text: "ホームページを公開しました。", media: 0, link: "" }] });
  if (kind === "steps") Object.assign(b, { title: "ご利用の流れ", items: [["お問い合わせ", "メールか電話でご連絡ください。"], ["お打ち合わせ", "ご希望をうかがいます。"], ["お届け", "内容を確認してお渡しします。"]].map(([title, text]) => ({ title, text, media: 0, link: "" })) });
  if (kind === "map") Object.assign(b, { title: "アクセス", text: "東京都千代田区千代田1-1", label: "地図で開く" });
  return b;
}

const block = (kind, values) => Object.assign(newBlock(kind), values);
const page = (slug, title, blocks) => ({ slug, title, blocks });
function site(accent, footer, pages) {
  return { theme: { accent, background: "#ffffff", text: "#222222", font: "sans-serif", width: 960 }, footer, pages };
}
const SITE_TEMPLATES = {
  blank: ["白紙 / Blank", () => site("#2e6fba", "", [page("index", "ホーム", [])])],
  company: ["会社案内 / Company", () => site("#1f4e79", "© 株式会社サンプル", [
    page("index", "ホーム", [block("hero", { title: "株式会社サンプル", text: "確かな技術で、暮らしを支えます。", link: "page:contact" }), block("cards", {})]),
    page("about", "会社概要", [block("heading", { title: "会社概要" }), block("table", { text: "項目|内容\n社名|株式会社サンプル\n設立|2020年\n所在地|東京都" })]),
    page("contact", "お問い合わせ", [block("contact", {})]),
  ])],
  shop: ["お店 / Shop", () => site("#b5651d", "© サンプル珈琲店", [
    page("index", "ホーム", [block("hero", { title: "サンプル珈琲店", text: "自家焙煎の一杯をどうぞ。", label: "メニューを見る", link: "page:menu", background: "#fbf1e6" }), block("heading", { title: "営業時間" }), block("text", { text: "平日 10:00〜19:00\n土日祝 9:00〜20:00\n水曜定休" })]),
    page("menu", "メニュー", [block("heading", { title: "メニュー" }), block("table", {})]),
    page("access", "アクセス", [block("heading", { title: "アクセス" }), block("text", { text: "最寄り駅から徒歩5分" }), block("button", { label: "地図を開く", link: "https://www.openstreetmap.org/" })]),
  ])],
  factory: ["工場・製造業 / Factory", () => site("#2f6b3c", "© サンプル製作所", [
    page("index", "ホーム", [block("hero", { title: "サンプル製作所", text: "精密加工と品質管理。", label: "設備を見る", link: "page:equipment", background: "#eaf4ec" }), block("cards", { items: [{ title: "品質", text: "全数検査と記録。", media: 0, link: "" }, { title: "納期", text: "工程を見える化。", media: 0, link: "" }, { title: "安全", text: "毎日の点検。", media: 0, link: "" }] })]),
    page("equipment", "設備", [block("heading", { title: "主な設備" }), block("list", { text: "旋盤\nマシニングセンタ\n三次元測定機" })]),
    page("contact", "お問い合わせ", [block("contact", { title: "見積もりのご相談" })]),
  ])],
  profile: ["個人・作品集 / Portfolio", () => site("#6a3d9a", "", [
    page("index", "ホーム", [block("hero", { title: "山田 花子", text: "デザイナーです。", label: "作品を見る", link: "page:works" })]),
    page("works", "作品", [block("heading", { title: "作品" }), block("cards", {})]),
  ])],
};

// ワンクリックで切り替える配色 [名前, 主な色, 背景, 文字]
const PALETTES = [
  ["紺 / Navy", "#1f4e79", "#ffffff", "#222222"], ["緑 / Green", "#2f6b3c", "#ffffff", "#1f2a1f"], ["茶 / Brown", "#8a4b1f", "#fffaf4", "#3a2a1c"],
  ["紫 / Purple", "#6a3d9a", "#ffffff", "#241a33"], ["赤 / Red", "#a8262f", "#ffffff", "#2b1b1c"], ["黒 / Dark", "#3b6ea5", "#16181c", "#e8e8e8"],
];

// ── 組み立て ──
// h = { doc, style(要素, 指定), media(番号) → URL, href(リンク) → URL, records(番号) → 行の配列, edit(要素, ブロック, 鍵) }
function make(h, tag, text, style, name) {
  const e = h.doc.createElement(tag);
  if (text !== undefined) e.textContent = text;
  if (name) e.className = name;
  if (style) h.style(e, style);
  return e;
}
function anchor(h, label, link, name) {
  const a = make(h, "a", label, null, name);
  if (link) a.setAttribute("href", h.href(link));
  return a;
}
function image(h, id, alt, width) {
  const img = make(h, "img", undefined, width ? { width: width + "%" } : null);
  img.setAttribute("alt", alt);
  h.media(img, id);
  return img;
}
function table(h, rows) {
  const t = make(h, "table");
  rows.forEach((cells, i) => { const tr = make(h, "tr"); tr.append(...cells.map((c) => make(h, i ? "td" : "th", c))); t.append(tr); });
  const scroll = make(h, "div", undefined, null, "scroll");
  scroll.append(t);
  return scroll;
}
// アプリの項目のうち、フォームと一覧に出すもの(写真・動画・自動計算は除く)
const dbFields = (info) => info.fields.filter((f) => !["photo", "video", "calc"].includes(f.type));
function entryForm(h, b, info) {
  const form = make(h, "form", undefined, null, "entry");
  form.setAttribute("data-rk", "add"); form.setAttribute("data-app", String(b.app));
  for (const f of dbFields(info)) {
    const label = make(h, "label", f.label + (f.required ? " *" : ""));
    let control;
    if (f.type === "choice") {
      control = make(h, "select");
      control.append(make(h, "option", ""));
      for (const o of f.options || []) { const option = make(h, "option", o); option.setAttribute("value", o); control.append(option); }
    } else {
      control = make(h, "input");
      control.setAttribute("type", f.type === "number" ? "number" : f.type === "date" ? "date" : "text");
      if (f.type === "number") control.setAttribute("step", "any");
    }
    control.setAttribute("name", f.code);
    if (f.required) control.setAttribute("required", "");
    label.append(control); form.append(label);
  }
  const send = make(h, "button", b.label || "登録する", null, "btn");
  send.setAttribute("type", "submit");
  const note = make(h, "p", "", null, "rk-msg");
  note.setAttribute("role", "status");
  const cancel = make(h, "button", "やめる / Cancel", null, "btn");
  cancel.setAttribute("type", "button"); cancel.setAttribute("data-rk", "cancel"); cancel.setAttribute("hidden", "");
  form.append(send, " ", cancel, note);
  return form;
}
function boardTable(h, b, info) {
  const fields = dbFields(info), t = make(h, "table");
  t.setAttribute("data-rk", "board"); t.setAttribute("data-app", String(b.app)); t.setAttribute("data-fields", JSON.stringify(fields.map((f) => f.code)));
  const head = make(h, "tr");
  head.append(...fields.map((f) => make(h, "th", f.label)), make(h, "th", "操作"));
  const body = make(h, "tbody");
  for (const r of info.records) {
    const tr = make(h, "tr");
    tr.append(...fields.map((f) => make(h, "td", r.values[f.code] || "")));
    const cell = make(h, "td"), edit = make(h, "button", "編集", null, "btn"), del = make(h, "button", "削除", null, "btn danger");
    for (const [button, act] of [[edit, "edit"], [del, "delete"]]) {
      button.setAttribute("type", "button"); button.setAttribute("data-rk", act); button.setAttribute("data-id", String(r.id));
      if (r.revision !== undefined) button.setAttribute("data-revision", String(r.revision));
    }
    cell.append(edit, " ", del); tr.append(cell); body.append(tr);
  }
  const top = make(h, "thead");
  top.append(head); t.append(top, body);
  const scroll = make(h, "div", undefined, null, "scroll");
  scroll.append(t);
  return scroll;
}
// 登録フォームと一覧に動きをつける。ビルダーの画面と、書き出したサイトの db.js で同じものを使う。
// call(パス, 本文) は Connect の呼び出し(例 call("Records/Add", {...}))
function bindDatabase(root, call) {
  const refill = async (table) => {
    const codes = JSON.parse(table.getAttribute("data-fields")), app = Number(table.getAttribute("data-app"));
    const found = await call("Records/List", { app, limit: 500 }), body = table.tBodies[0] || table.createTBody();
    body.replaceChildren(...found.records.map((r) => {
      const tr = document.createElement("tr");
      for (const code of codes) { const td = document.createElement("td"); td.textContent = r.values[code] || ""; tr.append(td); }
      const cell = document.createElement("td");
      for (const [act, label, cls] of [["edit", "編集", "btn"], ["delete", "削除", "btn danger"]]) {
        const button = document.createElement("button");
        button.type = "button"; button.className = cls; button.textContent = label; button.setAttribute("data-rk", act); button.setAttribute("data-id", String(r.id));
        if (r.revision !== undefined) button.setAttribute("data-revision", String(r.revision));
        cell.append(button, " ");
      }
      tr.append(cell);
      return tr;
    }));
    applyFilter(table);
  };
  // 一覧の検索(画面内で絞り込む。サーバーには問い合わせない)
  const PAGE = 20, pages = new WeakMap();
  const applyFilter = (table, reset) => {
    const parent = table.parentElement, box = parent && parent.querySelector('input[data-rk="search"]');
    const word = box ? box.value.trim().toLowerCase() : "";
    const rows = [...(table.tBodies[0] ? table.tBodies[0].rows : [])].filter((tr) => {
      const hit = word === "" || tr.textContent.toLowerCase().includes(word);
      if (!hit) tr.hidden = true;
      return hit;
    });
    const last = Math.max(0, Math.ceil(rows.length / PAGE) - 1);
    const page = reset ? 0 : Math.min(pages.get(table) || 0, last);
    pages.set(table, page);
    rows.forEach((tr, i) => { tr.hidden = i < page * PAGE || i >= (page + 1) * PAGE; });
    const nav = parent && parent.querySelector('[data-rk="pager"]');
    if (nav) {
      nav.hidden = rows.length <= PAGE;
      nav.querySelector("span").textContent = (page + 1) + " / " + (last + 1) + "(" + rows.length + ")";
      nav.querySelector('[data-rk="prev"]').disabled = page === 0;
      nav.querySelector('[data-rk="next"]').disabled = page >= last;
    }
  };
  for (const table of root.querySelectorAll('table[data-rk="board"]')) {
    const parent = table.parentElement;
    if (!parent || parent.querySelector('input[data-rk="search"]')) continue;
    const box = document.createElement("input");
    box.type = "search"; box.placeholder = "検索 / Search"; box.setAttribute("data-rk", "search"); box.setAttribute("aria-label", "検索 / Search");
    box.addEventListener("input", () => applyFilter(table, true));
    parent.insertBefore(box, table);
    const nav = document.createElement("p");
    nav.setAttribute("data-rk", "pager"); nav.hidden = true;
    const prev = document.createElement("button"), next = document.createElement("button"), label = document.createElement("span");
    for (const [b, k, t, d] of [[prev, "prev", "前へ / Prev", -1], [next, "next", "次へ / Next", 1]]) {
      b.type = "button"; b.setAttribute("data-rk", k); b.textContent = t;
      b.addEventListener("click", () => { pages.set(table, (pages.get(table) || 0) + d); applyFilter(table); });
    }
    nav.append(prev, " ", label, " ", next);
    parent.append(nav);
    applyFilter(table, true);
  }
  const stopEditing = (form) => {
    form.removeAttribute("data-editing"); form.removeAttribute("data-revision"); form.reset();
    form.querySelector('[data-rk="cancel"]').hidden = true;
    form.querySelector('button[type="submit"]').textContent = form.getAttribute("data-label");
  };
  const boards = (app) => [...root.querySelectorAll('table[data-rk="board"]')].filter((t) => Number(t.getAttribute("data-app")) === app);
  const refresh = (app) => Promise.all(boards(app).map(refill)).catch(() => {});
  for (const form of root.querySelectorAll('form[data-rk="add"]')) {
    form.setAttribute("data-label", form.querySelector('button[type="submit"]').textContent);
    form.onsubmit = async (e) => {
      e.preventDefault();
      const note = form.querySelector(".rk-msg"), app = Number(form.getAttribute("data-app")), values = {};
      for (const el of form.elements) if (el.name && el.value !== "") values[el.name] = el.value;
      try {
        const id = form.getAttribute("data-editing");
        if (id) {
          const body = { app, id: Number(id), values }, revision = form.getAttribute("data-revision");
          if (revision) body.revision = Number(revision);
          await call("Records/Update", body);
          stopEditing(form);
          note.textContent = "更新しました / Updated";
        } else { await call("Records/Add", { app, values }); form.reset(); note.textContent = "登録しました / Saved"; }
        await refresh(app);
      } catch (err) { note.textContent = err.message; }
    };
    form.querySelector('[data-rk="cancel"]').onclick = () => stopEditing(form);
  }
  for (const table of root.querySelectorAll('table[data-rk="board"]')) {
    table.onclick = async (e) => {
      const app = Number(table.getAttribute("data-app")), editor = e.target.closest('[data-rk="edit"]');
      if (editor) {
        // 同じアプリの登録フォームに、この行の値を入れて、更新のしかたに切り替える
        const form = [...root.querySelectorAll('form[data-rk="add"]')].find((f) => Number(f.getAttribute("data-app")) === app);
        if (!form) return;
        const row = editor.closest("tr"), codes = JSON.parse(table.getAttribute("data-fields"));
        codes.forEach((code, i) => { if (form.elements[code]) form.elements[code].value = row.cells[i].textContent; });
        form.setAttribute("data-editing", editor.getAttribute("data-id"));
        if (editor.hasAttribute("data-revision")) form.setAttribute("data-revision", editor.getAttribute("data-revision")); else form.removeAttribute("data-revision");
        form.querySelector('[data-rk="cancel"]').hidden = false;
        form.querySelector('button[type="submit"]').textContent = "更新する / Update";
        form.scrollIntoView({ block: "nearest" });
        return;
      }
      const button = e.target.closest('[data-rk="delete"]');
      if (!button || !confirm("削除しますか。元に戻せません。 / Delete this record? This cannot be undone.")) return;
      try { await call("Records/Delete", { app, id: Number(button.getAttribute("data-id")) }); await refresh(app); } catch (err) { alert(err.message); }
    };
    refill(table).catch(() => {});
  }
}
// 書き出したサイトの db.js(同じ origin の Connect を呼ぶ)
const DB_SCRIPT = "(" + bindDatabase.toString() + ")(document, async (path, body) => {\n  const r = await fetch('/rkintone.' + path, { method: 'POST', headers: { 'content-type': 'application/json', 'x-rkintone': '1' }, body: JSON.stringify(body) });\n  const j = await r.json().catch(() => ({}));\n  if (!r.ok) throw new Error(j.message || j.error || String(r.status));\n  return j;\n});\n";
function renderBlock(h, b) {
  const style = {};
  if (b.align && b.kind !== "split") style.textAlign = b.align;
  if (b.color) style.color = b.color;
  if (b.background) style.backgroundColor = b.background;
  const box = make(h, "section", undefined, style, "b b-" + b.kind);
  const text = (tag, key, name) => { const e = make(h, tag, b[key], null, name); h.edit(e, b, key); return e; };
  const button = () => { const a = anchor(h, b.label, b.link, "btn"); h.edit(a, b, "label"); return a; };
  const lines = () => b.text.split("\n").filter((l) => l.trim());
  if (b.kind === "hero") {
    if (b.media) box.append(image(h, b.media, b.title, 100));
    box.append(text("h1", "title"), text("p", "text", "pre"));
    if (b.label) box.append(button());
  } else if (b.kind === "heading") box.append(text(b.size === 1 ? "h1" : b.size === 3 ? "h3" : "h2", "title"));
  else if (b.kind === "text") box.append(text("p", "text", "pre"));
  else if (b.kind === "image") {
    if (!b.media) box.append(make(h, "p", "(右の欄で写真を選びます / Choose a photo)", null, "hint"));
    else if (b.link) { const a = anchor(h, "", b.link); a.append(image(h, b.media, b.title, b.size || 100)); box.append(a); }
    else box.append(image(h, b.media, b.title, b.size || 100));
    if (b.text) box.append(text("p", "text", "caption"));
  } else if (b.kind === "button") box.append(button());
  else if (b.kind === "list") { const ul = make(h, "ul"); ul.append(...lines().map((l) => make(h, "li", l))); box.append(ul); }
  else if (b.kind === "table") box.append(table(h, lines().map((l) => l.split("|"))));
  else if (b.kind === "cards") {
    const grid = make(h, "div", undefined, null, "grid");
    for (const item of b.items) {
      const card = make(h, "div", undefined, null, "card");
      if (item.media) card.append(image(h, item.media, item.title, 100));
      const title = make(h, "h3", item.title), body = make(h, "p", item.text, null, "pre");
      h.edit(title, item, "title"); h.edit(body, item, "text");
      card.append(title, body);
      if (item.link) card.append(anchor(h, "詳しく / More", item.link));
      grid.append(card);
    }
    box.append(grid);
  } else if (b.kind === "news") {
    if (b.title) box.append(text("h2", "title"));
    const list = make(h, "dl", undefined, null, "news");
    for (const item of b.items) {
      const date = make(h, "dt", item.title), body = make(h, "dd"), words = make(h, "span", item.text, null, "pre");
      h.edit(date, item, "title"); h.edit(words, item, "text");
      body.append(words);
      if (item.link) body.append(" ", anchor(h, "詳しく / More", item.link));
      list.append(date, body);
    }
    box.append(list);
  } else if (b.kind === "steps") {
    if (b.title) box.append(text("h2", "title"));
    const list = make(h, "ol", undefined, null, "steps");
    for (const item of b.items) {
      const entry = make(h, "li"), title = make(h, "h3", item.title), body = make(h, "p", item.text, null, "pre");
      h.edit(title, item, "title"); h.edit(body, item, "text");
      entry.append(title, body);
      if (item.link) entry.append(anchor(h, "詳しく / More", item.link));
      list.append(entry);
    }
    box.append(list);
  } else if (b.kind === "map") {
    // 地図は埋め込まず、押したときだけ地図のサイトを開く
    box.append(text("h2", "title"), text("p", "text", "pre"));
    if (b.text.trim()) box.append(anchor(h, b.label || "地図で開く", "https://www.google.com/maps/search/?api=1&query=" + encodeURIComponent(b.text.trim().replace(/\s+/g, " ")), "btn"));
  } else if (b.kind === "gallery") {
    if (b.title) box.append(text("h2", "title"));
    const grid = make(h, "div", undefined, null, "gallery");
    for (const item of b.items) {
      if (!item.media) continue;
      const shot = make(h, "figure"), caption = make(h, "figcaption", item.title);
      h.edit(caption, item, "title");
      if (h.editing) shot.append(image(h, item.media, item.title), caption);
      else {
        // 写真を押すと大きく表示し、もう一度押すと戻る(スクリプトは使わない)
        const zoom = make(h, "label"), check = make(h, "input", undefined, null, "zoom");
        check.setAttribute("type", "checkbox");
        zoom.append(check, image(h, item.media, item.title));
        shot.append(zoom, caption);
      }
      grid.append(shot);
    }
    box.append(grid.childElementCount ? grid : make(h, "p", "(右の欄で写真を追加します / Add photos)", null, "hint"));
  } else if (b.kind === "split") {
    // そろえが右なら、写真を右に置く
    const row = make(h, "div", undefined, null, b.align === "right" ? "split reverse" : "split"), side = make(h, "div"), words = make(h, "div");
    side.append(b.media ? image(h, b.media, b.title, 100) : make(h, "p", "(右の欄で写真を選びます / Choose a photo)", null, "hint"));
    words.append(text("h2", "title"), text("p", "text", "pre"));
    if (b.label) words.append(button());
    row.append(side, words);
    box.append(row);
  } else if (b.kind === "faq") {
    if (b.title) box.append(text("h2", "title"));
    for (const item of b.items) {
      // 編集画面では文字を直せるように、開いたままの形にする
      const entry = make(h, h.editing ? "div" : "details", undefined, null, "faq");
      const question = make(h, h.editing ? "div" : "summary", item.title, null, "question"), answer = make(h, "p", item.text, null, "pre");
      h.edit(question, item, "title"); h.edit(answer, item, "text");
      entry.append(question, answer);
      box.append(entry);
    }
  } else if (b.kind === "video") {
    if (b.video) {
      const frame = make(h, "iframe", undefined, null, "movie");
      frame.setAttribute("title", b.title || "video");
      frame.setAttribute("allow", "fullscreen; encrypted-media; picture-in-picture");
      frame.setAttribute("referrerpolicy", "strict-origin-when-cross-origin");
      frame.setAttribute("src", { youtube: "https://www.youtube-nocookie.com/embed/", vimeo: "https://player.vimeo.com/video/", niconico: "https://embed.nicovideo.jp/watch/" }[b.provider] + b.video);
      box.append(frame);
    } else if (b.media) {
      const video = make(h, "video", undefined, null, "movie");
      video.setAttribute("controls", "");
      h.media(video, b.media);
      box.append(video);
    } else box.append(make(h, "p", "(右の欄で動画の URL かファイルを指定します / Set a video)", null, "hint"));
  } else if (b.kind === "contact") box.append(text("h2", "title"), text("p", "text", "pre"), button());
  else if (b.kind === "records") {
    if (b.title) box.append(text("h2", "title"));
    const rows = h.records(b.app);
    box.append(rows ? table(h, rows) : make(h, "p", "(右の欄でアプリを選びます / Choose an app)", null, "hint"));
  } else if (b.kind === "entry" || b.kind === "board") {
    if (b.title) box.append(text("h2", "title"));
    const info = b.app ? h.info(b.app) : null;
    if (!info) box.append(make(h, "p", "(右の欄でアプリを選びます / Choose an app)", null, "hint"));
    else box.append(b.kind === "entry" ? entryForm(h, b, info) : boardTable(h, b, info));
  } else if (b.kind === "divider") box.append(make(h, "hr"));
  else if (b.kind === "spacer") box.append(make(h, "div", undefined, { height: (b.size || 40) + "px" }));
  return box;
}
function renderHeader(h, name, content, current) {
  const header = make(h, "header"), nav = make(h, "nav");
  // 狭い画面では「メニュー」を押すと開く(スクリプトは使わない)
  const toggle = make(h, "input", undefined, null, "toggle"), label = make(h, "label", "☰ メニュー", null, "menu");
  toggle.type = "checkbox"; toggle.id = "menu-toggle"; label.htmlFor = "menu-toggle";
  header.append(make(h, "strong", name), toggle, label, nav);
  content.pages.forEach((p, i) => { const a = anchor(h, p.title, "page:" + p.slug, i === current ? "here" : ""); nav.append(a); });
  return header;
}

// 公開するページと編集画面で使う見た目。`root` はその外枠のセレクター
function siteStyle(theme, root) {
  const r = (s) => s.split(",").map((x) => root + " " + x.trim()).join(",");
  return [
    root + "{container-type:inline-size;background:" + theme.background + ";color:" + theme.text + ";font-family:" + theme.font + ";line-height:1.7;margin:0}",
    r("header") + "{display:flex;flex-wrap:wrap;gap:8px 24px;align-items:center;padding:12px 20px;background:" + theme.accent + ";color:#fff}",
    r("nav") + "{display:flex;flex-wrap:wrap;gap:4px 16px}",
    r("nav a") + "{color:#fff;text-decoration:none}", r("nav a.here") + "{border-bottom:2px solid #fff}",
    r("main") + "{max-width:" + theme.width + "px;margin:0 auto;padding:0 12px}",
    r(".b") + "{padding:12px 8px;overflow-wrap:anywhere}", r(".b-hero") + "{padding:48px 16px}",
    r("h1,h2,h3") + "{margin:.3em 0;line-height:1.3}", r("h2") + "{border-left:6px solid " + theme.accent + ";padding-left:10px}", r(".b-hero h2,.b-contact h2") + "{border:0;padding:0}",
    r(".pre") + "{white-space:pre-wrap}", r("img") + "{max-width:100%;height:auto}", r("a") + "{color:" + theme.accent + "}",
    r("a.btn") + "{display:inline-block;background:" + theme.accent + ";color:#fff;padding:10px 28px;border-radius:6px;text-decoration:none}",
    r(".grid") + "{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:16px}",
    r(".card") + "{border:1px solid #ccc;border-radius:8px;padding:12px;background:#fff;color:#222}",
    r(".scroll") + "{overflow-x:auto}", r("table") + "{border-collapse:collapse;width:100%;text-align:left}", r("th,td") + "{border:1px solid #bbb;padding:6px 10px}", r("th") + "{background:#f0f0f0;color:#222}",
    r(".split") + "{display:flex;flex-wrap:wrap;gap:20px;align-items:center}", r(".split.reverse") + "{flex-direction:row-reverse}", r(".split > div") + "{flex:1 1 260px;min-width:0}",
    r(".toggle") + "{position:absolute;opacity:0;width:1px;height:1px}", r(".menu") + "{display:none;margin-left:auto;cursor:pointer;border:1px solid #fff;border-radius:6px;padding:2px 10px}", r(".toggle:focus-visible + .menu") + "{outline:2px solid #fff}",
    "@container (max-width:600px){" + r(".menu") + "{display:block}" + r("header nav") + "{display:none;flex-basis:100%;flex-direction:column}" + r(".toggle:checked ~ nav") + "{display:flex}}",
    r(".gallery") + "{display:grid;grid-template-columns:repeat(auto-fill,minmax(140px,1fr));gap:10px}", r(".gallery figure") + "{margin:0;text-align:center;font-size:.9em}",
    r(".gallery img") + "{width:100%;aspect-ratio:4/3;object-fit:cover;display:block}", r(".gallery label") + "{display:block;cursor:zoom-in}",
    r(".zoom") + "{position:absolute;opacity:0;width:1px;height:1px}", r(".zoom:focus-visible + img") + "{outline:3px solid " + theme.accent + "}",
    r(".zoom:checked + img") + "{position:fixed;inset:0;width:100%;height:100%;aspect-ratio:auto;object-fit:contain;background:rgba(0,0,0,.92);z-index:10;cursor:zoom-out}",
    r(".news") + "{display:grid;grid-template-columns:max-content 1fr;gap:0 16px}", r(".news dt,.news dd") + "{margin:0;padding:8px 0;border-bottom:1px solid #ccc}", r(".news dt") + "{font-weight:bold}",
    "@container (max-width:600px){" + r(".news") + "{display:block}" + r(".news dt") + "{border:0;padding-bottom:0}}",
    r(".entry") + "{max-width:480px}", r(".entry label") + "{display:block;margin:8px 0;font-weight:bold}", r(".entry input,.entry select") + "{display:block;width:100%;box-sizing:border-box;padding:6px;margin-top:4px;font:inherit}",
    r("button.btn") + "{background:" + theme.accent + ";color:#fff;border:0;padding:10px 28px;border-radius:6px;cursor:pointer;font:inherit}", r("button.danger") + "{background:#b3261e;padding:4px 12px}", r(".rk-msg") + "{min-height:1.2em;opacity:.8}",
    r(".steps li") + "{border-left:3px solid " + theme.accent + ";padding:0 0 4px 12px;margin-bottom:12px}", r(".steps li::marker") + "{font-weight:bold}", r(".steps h3,.steps p") + "{margin:4px 0}",
    r(".faq") + "{border-bottom:1px solid #ccc;padding:8px 0}", r(".question") + "{font-weight:bold;cursor:pointer}",
    r(".movie") + "{width:100%;aspect-ratio:16/9;border:0}", r(".caption") + "{font-size:.9em;opacity:.8}", r("footer") + "{text-align:center;padding:24px;opacity:.8;white-space:pre-wrap}",
  ].join("\n");
}

// 公開する前に直したほうがよい所
function siteProblems(content) {
  const slugs = new Set(content.pages.map((p) => "page:" + p.slug)), found = [];
  for (const p of content.pages) {
    const say = (text) => found.push("「" + p.title + "」: " + text);
    if (!p.description) say("ページの説明がありません / no page description");
    if (!p.blocks.length) say("部品がありません / the page is empty");
    p.blocks.forEach((b, i) => {
      const at = i + 1 + "番目の" + KINDS[b.kind].split(" / ")[0] + ": ";
      if ((b.kind === "image" || b.kind === "split") && !b.media) say(at + "写真がありません / no photo");
      if (b.kind === "image" && b.media && !b.title) say(at + "写真の説明(代替文字)がありません / no alt text");
      if ((b.kind === "button" || b.kind === "contact" || ((b.kind === "hero" || b.kind === "split") && b.label)) && !b.link) say(at + "ボタンのリンク先がありません / the button has no link");
      if (b.kind === "video" && !b.video && !b.media) say(at + "動画がありません / no video");
      for (const link of [b.link, ...b.items.map((x) => x.link)]) {
        if (!link) continue;
        if (link.startsWith("page:") && !slugs.has(link)) say(at + "無いページへのリンクです / links to a missing page");
        if (/@example\.(com|jp)$/.test(link)) say(at + "見本のメールアドレスのままです / still the sample e-mail address");
      }
    });
  }
  return found;
}

// 書き出すファイルの一覧 [名前, 内容]。media(番号) は { name, bytes } を返す
// 書き出した静的サイトを、選んだ言語・フレームワークのサーバーで配る雛形。どれも 127.0.0.1 だけで待ち受け、../public を配る。
const STACKS = {
  fastapi: ["Python・FastAPI", {
    "fastapi/main.py": `"""書き出したサイトを配る。登録(Add)・一覧(List)・更新(Update)・削除(Delete)だけを受ける窓口つき
Serves the exported site and accepts only Add, List, Update and Delete on the stored apps."""
import json
import math
import re
import threading
from pathlib import Path

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from fastapi.staticfiles import StaticFiles

ROOT = Path(__file__).resolve().parent.parent
DB_FILE = ROOT / "data" / "db.json"
MAX_BODY = 64 * 1024
MAX_RECORDS = 5000
DATE = re.compile(r"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$")
lock = threading.Lock()


def load():
    try:
        data = json.loads(DB_FILE.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError):
        return {}


DB = load()
app = FastAPI(docs_url=None, redoc_url=None, openapi_url=None)


def fail(status, code, message):
    return JSONResponse({"code": code, "message": message}, status_code=status)


def save():
    temp = DB_FILE.with_suffix(".json.tmp")
    temp.write_text(json.dumps(DB, ensure_ascii=False), encoding="utf-8")
    temp.replace(DB_FILE)


def check(field, value):
    code = field.get("code", "")
    if len(value) > 2000:
        return code + ": too long"
    kind = field.get("type", "text")
    if kind == "number":
        try:
            if not math.isfinite(float(value)):
                raise ValueError
        except ValueError:
            return code + ": not a number"
    elif kind == "date" and not DATE.match(value):
        return code + ": not a date (YYYY-MM-DD)"
    elif kind == "choice" and value not in field.get("options", []):
        return code + ": not one of the options"
    return None


def validate(entry, values):
    fields = {f.get("code"): f for f in entry.get("fields", [])}
    for name, value in values.items():
        if name not in fields or not isinstance(value, str):
            return name + ": unknown field or not text"
        if value:
            problem = check(fields[name], value)
            if problem:
                return problem
    for name, field in fields.items():
        if field.get("required") and not values.get(name):
            return name + ": required"
    return None


@app.post("/rkintone.Records/{method}")
async def records(method: str, request: Request):
    if request.headers.get("x-rkintone") != "1":
        return fail(403, "permission_denied", "missing x-rkintone header")
    if not request.headers.get("content-type", "").startswith("application/json"):
        return fail(415, "invalid_argument", "content-type must be application/json")
    size, chunks = 0, []
    async for chunk in request.stream():
        size += len(chunk)
        if size > MAX_BODY:
            return fail(413, "invalid_argument", "body too large")
        chunks.append(chunk)
    try:
        q = json.loads(b"".join(chunks))
    except ValueError:
        return fail(400, "invalid_argument", "invalid JSON")
    if not isinstance(q, dict):
        return fail(400, "invalid_argument", "body must be an object")
    number = q.get("app")
    key = str(number) if isinstance(number, int) and not isinstance(number, bool) else ""
    with lock:
        entry = DB.get(key)
        if not isinstance(entry, dict):
            return fail(404, "not_found", "unknown app")
        rows = entry.get("records", [])
        if method == "List":
            limit = q.get("limit", 500)
            limit = min(limit, 500) if isinstance(limit, int) and limit >= 0 else 500
            return {"records": rows[:limit], "total": len(rows)}
        if method == "Add":
            values = q.get("values")
            if not isinstance(values, dict):
                return fail(400, "invalid_argument", "values must be an object")
            problem = validate(entry, values)
            if problem:
                return fail(400, "invalid_argument", problem)
            if len(rows) >= MAX_RECORDS:
                return fail(400, "invalid_argument", "too many records")
            number = max(int(entry.get("next", 1)), 1)
            record = {"id": number, "values": values}
            rows.append(record)
            entry["records"], entry["next"] = rows, number + 1
            try:
                save()
            except OSError:
                return fail(500, "internal", "could not save")
            return {"record": record}
        if method == "Update":
            target, values = q.get("id"), q.get("values")
            if not isinstance(target, int) or isinstance(target, bool) or not isinstance(values, dict):
                return fail(400, "invalid_argument", "id and values are required")
            problem = validate(entry, values)
            if problem:
                return fail(400, "invalid_argument", problem)
            for index, row in enumerate(rows):
                if row.get("id") == target:
                    rows[index] = {"id": target, "values": values}
                    entry["records"] = rows
                    try:
                        save()
                    except OSError:
                        return fail(500, "internal", "could not save")
                    return {"record": rows[index]}
            return fail(404, "not_found", "no such record")
        if method == "Delete":
            target = q.get("id")
            if not isinstance(target, int) or isinstance(target, bool):
                return fail(400, "invalid_argument", "id is required")
            kept = [r for r in rows if r.get("id") != target]
            if len(kept) == len(rows):
                return fail(404, "not_found", "no such record")
            entry["records"] = kept
            try:
                save()
            except OSError:
                return fail(500, "internal", "could not save")
            return {}
    return fail(404, "not_found", "unknown method")


@app.middleware("http")
async def nosniff(request, call_next):
    response = await call_next(request)
    response.headers["X-Content-Type-Options"] = "nosniff"
    return response


app.mount("/", StaticFiles(directory=ROOT / "public", html=True), name="site")
`,
    "fastapi/requirements.txt": "fastapi>=0.115\nuvicorn>=0.30\n",
  }, "cd fastapi && pip install -r requirements.txt && uvicorn main:app --host 127.0.0.1 --port 8080"],
  axum: ["Rust・axum", {
    "axum/Cargo.toml": `[package]
name = "site"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.8"
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "net"] }
tower-http = { version = "0.6", features = ["fs", "set-header"] }
`,
    "axum/src/main.rs": `//! 書き出したサイトを配る。登録(Add)・一覧(List)・更新(Update)・削除(Delete)だけを受ける窓口つき
//! / Serves the exported site and accepts only Add, List, Update and Delete on the stored apps.
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

const DB_FILE: &str = "../data/db.json";
const MAX_RECORDS: usize = 5000;
type Db = Arc<Mutex<Value>>;
type Reply = (StatusCode, Json<Value>);

fn reply(status: StatusCode, code: &str, message: &str) -> Reply {
    (status, Json(json!({ "code": code, "message": message })))
}

fn load() -> Value {
    std::fs::read_to_string(DB_FILE).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}))
}

fn save(db: &Value) -> std::io::Result<()> {
    let temp = format!("{DB_FILE}.tmp");
    std::fs::write(&temp, db.to_string())?;
    std::fs::rename(temp, DB_FILE)
}

fn is_date(v: &str) -> bool {
    let p: Vec<&str> = v.split('-').collect();
    p.len() == 3
        && p[0].len() == 4
        && p[1].len() == 2
        && p[2].len() == 2
        && p.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit()))
        && (1..=12).contains(&p[1].parse::<u32>().unwrap_or(0))
        && (1..=31).contains(&p[2].parse::<u32>().unwrap_or(0))
}

fn check(field: &Value, value: &str) -> Result<(), String> {
    let code = field["code"].as_str().unwrap_or("");
    if value.chars().count() > 2000 {
        return Err(format!("{code}: too long"));
    }
    match field["type"].as_str().unwrap_or("text") {
        "number" if value.parse::<f64>().map_or(true, |n| !n.is_finite()) => Err(format!("{code}: not a number")),
        "date" if !is_date(value) => Err(format!("{code}: not a date (YYYY-MM-DD)")),
        "choice" if !field["options"].as_array().is_some_and(|o| o.iter().any(|x| x.as_str() == Some(value))) => Err(format!("{code}: not one of the options")),
        _ => Ok(()),
    }
}

fn validate(fields: &[Value], values: &serde_json::Map<String, Value>) -> Result<(), String> {
    for (key, value) in values {
        let known = fields.iter().find(|f| f["code"].as_str() == Some(key.as_str()));
        let (Some(field), Some(text)) = (known, value.as_str()) else {
            return Err(format!("{key}: unknown field or not text"));
        };
        if !text.is_empty() {
            check(field, text)?;
        }
    }
    for field in fields {
        let code = field["code"].as_str().unwrap_or("");
        if field["required"].as_bool() == Some(true) && values.get(code).and_then(Value::as_str).unwrap_or("").is_empty() {
            return Err(format!("{code}: required"));
        }
    }
    Ok(())
}

async fn records(State(db): State<Db>, Path(method): Path<String>, headers: HeaderMap, body: Bytes) -> Reply {
    if headers.get("x-rkintone").and_then(|v| v.to_str().ok()) != Some("1") {
        return reply(StatusCode::FORBIDDEN, "permission_denied", "missing x-rkintone header");
    }
    if !headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|t| t.starts_with("application/json")) {
        return reply(StatusCode::UNSUPPORTED_MEDIA_TYPE, "invalid_argument", "content-type must be application/json");
    }
    let Ok(q) = serde_json::from_slice::<Value>(&body) else {
        return reply(StatusCode::BAD_REQUEST, "invalid_argument", "invalid JSON");
    };
    let app = q["app"].as_u64().map(|n| n.to_string()).unwrap_or_default();
    let mut all = db.lock().unwrap_or_else(|e| e.into_inner());
    let Some(entry) = all.get_mut(&app) else {
        return reply(StatusCode::NOT_FOUND, "not_found", "unknown app");
    };
    let list = entry["records"].as_array().cloned().unwrap_or_default();
    match method.as_str() {
        "List" => {
            let limit = q["limit"].as_u64().unwrap_or(500).min(500) as usize;
            let total = list.len();
            (StatusCode::OK, Json(json!({ "records": list.into_iter().take(limit).collect::<Vec<_>>(), "total": total })))
        }
        "Add" => {
            let Some(values) = q["values"].as_object() else {
                return reply(StatusCode::BAD_REQUEST, "invalid_argument", "values must be an object");
            };
            let fields = entry["fields"].as_array().cloned().unwrap_or_default();
            if let Err(message) = validate(&fields, values) {
                return reply(StatusCode::BAD_REQUEST, "invalid_argument", &message);
            }
            if list.len() >= MAX_RECORDS {
                return reply(StatusCode::BAD_REQUEST, "invalid_argument", "too many records");
            }
            let id = entry["next"].as_u64().unwrap_or(1).max(1);
            let record = json!({ "id": id, "values": values });
            let mut next = list;
            next.push(record.clone());
            entry["records"] = Value::Array(next);
            entry["next"] = json!(id + 1);
            match save(&all) {
                Ok(()) => (StatusCode::OK, Json(json!({ "record": record }))),
                Err(_) => reply(StatusCode::INTERNAL_SERVER_ERROR, "internal", "could not save"),
            }
        }
        "Update" => {
            let (Some(id), Some(values)) = (q["id"].as_u64(), q["values"].as_object()) else {
                return reply(StatusCode::BAD_REQUEST, "invalid_argument", "id and values are required");
            };
            let fields = entry["fields"].as_array().cloned().unwrap_or_default();
            if let Err(message) = validate(&fields, values) {
                return reply(StatusCode::BAD_REQUEST, "invalid_argument", &message);
            }
            let mut next = list;
            let Some(slot) = next.iter_mut().find(|r| r["id"].as_u64() == Some(id)) else {
                return reply(StatusCode::NOT_FOUND, "not_found", "no such record");
            };
            *slot = json!({ "id": id, "values": values });
            let record = slot.clone();
            entry["records"] = Value::Array(next);
            match save(&all) {
                Ok(()) => (StatusCode::OK, Json(json!({ "record": record }))),
                Err(_) => reply(StatusCode::INTERNAL_SERVER_ERROR, "internal", "could not save"),
            }
        }
        "Delete" => {
            let Some(id) = q["id"].as_u64() else {
                return reply(StatusCode::BAD_REQUEST, "invalid_argument", "id is required");
            };
            let kept: Vec<Value> = list.iter().filter(|r| r["id"].as_u64() != Some(id)).cloned().collect();
            if kept.len() == list.len() {
                return reply(StatusCode::NOT_FOUND, "not_found", "no such record");
            }
            entry["records"] = Value::Array(kept);
            match save(&all) {
                Ok(()) => (StatusCode::OK, Json(json!({}))),
                Err(_) => reply(StatusCode::INTERNAL_SERVER_ERROR, "internal", "could not save"),
            }
        }
        _ => reply(StatusCode::NOT_FOUND, "not_found", "unknown method"),
    }
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(load()));
    let app = Router::new()
        .route("/rkintone.Records/{method}", post(records))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(db)
        .fallback_service(ServeDir::new("../public"))
        .layer(SetResponseHeaderLayer::overriding(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.expect("bind 127.0.0.1:8080");
    axum::serve(listener, app).await.expect("serve");
}
`,
  }, "cd axum && cargo run --release"],
  go: ["Go・net/http", {
    "go/go.mod": "module site\n\ngo 1.22\n",
    "go/main.go": `// 書き出したサイトを配る。登録(Add)・一覧(List)・更新(Update)・削除(Delete)だけを受ける窓口つき
// Serves the exported site and accepts only Add, List, Update and Delete on the stored apps.
package main

import (
	"encoding/json"
	"errors"
	"io"
	"log"
	"net/http"
	"os"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"unicode/utf8"
)

const dbFile = "../data/db.json"
const maxRecords = 5000

var (
	mu     sync.Mutex
	db     = map[string]any{}
	dateRe = regexp.MustCompile("^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$")
)

func reply(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func fail(w http.ResponseWriter, status int, code, message string) {
	reply(w, status, map[string]any{"code": code, "message": message})
}

func save() error {
	data, err := json.Marshal(db)
	if err != nil {
		return err
	}
	if err := os.WriteFile(dbFile+".tmp", data, 0o600); err != nil {
		return err
	}
	return os.Rename(dbFile+".tmp", dbFile)
}

func check(f map[string]any, value string) error {
	code, _ := f["code"].(string)
	if utf8.RuneCountInString(value) > 2000 {
		return errors.New(code + ": too long")
	}
	switch kind, _ := f["type"].(string); kind {
	case "number":
		if n, err := strconv.ParseFloat(value, 64); err != nil || n != n || n-n != 0 {
			return errors.New(code + ": not a number")
		}
	case "date":
		if !dateRe.MatchString(value) {
			return errors.New(code + ": not a date (YYYY-MM-DD)")
		}
	case "choice":
		options, _ := f["options"].([]any)
		for _, o := range options {
			if s, _ := o.(string); s == value {
				return nil
			}
		}
		return errors.New(code + ": not one of the options")
	}
	return nil
}

func validate(entry map[string]any, values map[string]any) error {
	fields := map[string]map[string]any{}
	all, _ := entry["fields"].([]any)
	for _, x := range all {
		if f, ok := x.(map[string]any); ok {
			if code, ok := f["code"].(string); ok {
				fields[code] = f
			}
		}
	}
	for key, v := range values {
		f, known := fields[key]
		text, isText := v.(string)
		if !known || !isText {
			return errors.New(key + ": unknown field or not text")
		}
		if text != "" {
			if err := check(f, text); err != nil {
				return err
			}
		}
	}
	for code, f := range fields {
		if required, _ := f["required"].(bool); required {
			if text, _ := values[code].(string); text == "" {
				return errors.New(code + ": required")
			}
		}
	}
	return nil
}

func records(w http.ResponseWriter, r *http.Request) {
	if r.Header.Get("x-rkintone") != "1" {
		fail(w, 403, "permission_denied", "missing x-rkintone header")
		return
	}
	if !strings.HasPrefix(r.Header.Get("Content-Type"), "application/json") {
		fail(w, 415, "invalid_argument", "content-type must be application/json")
		return
	}
	r.Body = http.MaxBytesReader(w, r.Body, 64*1024)
	raw, err := io.ReadAll(r.Body)
	if err != nil {
		var big *http.MaxBytesError
		if errors.As(err, &big) {
			fail(w, 413, "invalid_argument", "body too large")
		} else {
			fail(w, 400, "invalid_argument", "could not read the body")
		}
		return
	}
	var q map[string]any
	if json.Unmarshal(raw, &q) != nil {
		fail(w, 400, "invalid_argument", "invalid JSON")
		return
	}
	n, _ := q["app"].(float64)
	mu.Lock()
	defer mu.Unlock()
	entry, ok := db[strconv.FormatInt(int64(n), 10)].(map[string]any)
	if !ok {
		fail(w, 404, "not_found", "unknown app")
		return
	}
	list, _ := entry["records"].([]any)
	switch r.PathValue("method") {
	case "List":
		limit := 500
		if l, ok := q["limit"].(float64); ok && l >= 0 && l < 500 {
			limit = int(l)
		}
		out := list
		if len(out) > limit {
			out = out[:limit]
		}
		if out == nil {
			out = []any{}
		}
		reply(w, 200, map[string]any{"records": out, "total": len(list)})
	case "Add":
		values, ok := q["values"].(map[string]any)
		if !ok {
			fail(w, 400, "invalid_argument", "values must be an object")
			return
		}
		if err := validate(entry, values); err != nil {
			fail(w, 400, "invalid_argument", err.Error())
			return
		}
		if len(list) >= maxRecords {
			fail(w, 400, "invalid_argument", "too many records")
			return
		}
		next, _ := entry["next"].(float64)
		if next < 1 {
			next = 1
		}
		record := map[string]any{"id": next, "values": values}
		entry["records"] = append(list, record)
		entry["next"] = next + 1
		if save() != nil {
			fail(w, 500, "internal", "could not save")
			return
		}
		reply(w, 200, map[string]any{"record": record})
	case "Update":
		id, hasID := q["id"].(float64)
		values, hasValues := q["values"].(map[string]any)
		if !hasID || !hasValues {
			fail(w, 400, "invalid_argument", "id and values are required")
			return
		}
		if err := validate(entry, values); err != nil {
			fail(w, 400, "invalid_argument", err.Error())
			return
		}
		var record map[string]any
		for i, x := range list {
			if rec, ok := x.(map[string]any); ok {
				if rid, _ := rec["id"].(float64); rid == id {
					record = map[string]any{"id": id, "values": values}
					list[i] = record
					break
				}
			}
		}
		if record == nil {
			fail(w, 404, "not_found", "no such record")
			return
		}
		entry["records"] = list
		if save() != nil {
			fail(w, 500, "internal", "could not save")
			return
		}
		reply(w, 200, map[string]any{"record": record})
	case "Delete":
		id, ok := q["id"].(float64)
		if !ok {
			fail(w, 400, "invalid_argument", "id is required")
			return
		}
		kept := []any{}
		for _, x := range list {
			if rec, ok := x.(map[string]any); ok {
				if rid, _ := rec["id"].(float64); rid == id {
					continue
				}
			}
			kept = append(kept, x)
		}
		if len(kept) == len(list) {
			fail(w, 404, "not_found", "no such record")
			return
		}
		entry["records"] = kept
		if save() != nil {
			fail(w, 500, "internal", "could not save")
			return
		}
		reply(w, 200, map[string]any{})
	default:
		fail(w, 404, "not_found", "unknown method")
	}
}

func main() {
	if data, err := os.ReadFile(dbFile); err == nil {
		_ = json.Unmarshal(data, &db)
	}
	mux := http.NewServeMux()
	mux.HandleFunc("POST /rkintone.Records/{method}", records)
	mux.Handle("/", http.FileServer(http.Dir("../public")))
	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("X-Content-Type-Options", "nosniff")
		mux.ServeHTTP(w, r)
	})
	log.Fatal(http.ListenAndServe("127.0.0.1:8080", handler))
}
`,
  }, "cd go && go run ."],
  php: ["PHP", {
    "php/router.php": `<?php
// 書き出したサイトを配る / Serves the exported site (public/).
header("X-Content-Type-Options: nosniff");
return false;
`,
  }, "php -S 127.0.0.1:8080 -t public php/router.php"],
};

// 選んだサーバーの雛形を足す。選ばなければ、今までどおり静的ファイルだけ
function withStacks(files, chosen) {
  const picked = chosen.filter((id) => STACKS[id]);
  const data = files.find(([n]) => n === "db.json");
  files = files.filter(([n]) => n !== "db.json");
  if (!picked.length) return files;
  const hasGate = picked.some((id) => id === "axum" || id === "go" || id === "fastapi");
  const guide = ["# 書き出したサイト / Exported site", "", "`public/` が公開用のファイルです。下のどれかで、http://127.0.0.1:8080/ に配れます。外へ公開するときは、Web サーバーやリバースプロキシの後ろに置いてください。",
    "`public/` holds the site. Serve it at http://127.0.0.1:8080/ with any of these; put it behind a web server or reverse proxy to publish.", ""];
  for (const id of picked) guide.push("- " + STACKS[id][0] + ": `" + STACKS[id][2] + "`");
  if (data) guide.push("", hasGate ? "登録フォームと一覧は、Rust・axum、Go、FastAPI のサーバーが `data/db.json` に保存します。受けるのは登録(Add)・一覧(List)・更新(Update)・削除(Delete)だけです。公開するときは、前に Web サーバーを置き、書き込みを許す相手を絞ってください。 / With the Rust, Go or FastAPI server, the entry form and list store data in `data/db.json` and accept only Add, List, Update and Delete. Put a web server in front and limit who may write." : "登録フォームと一覧を動かすには Rust・axum、Go、FastAPI のどれかを選んでください(PHP は未対応です)(いまの選択では動きません)。 / Choose Rust, Go or FastAPI (not PHP) to make the entry form and list work (they will not work with this choice).");
  return [...files.filter(([n]) => n !== "PUBLISH.txt").map(([n, d]) => ["public/" + n, d]),
    ...(data && hasGate ? [["data/db.json", data[1]]] : []),
    ...picked.flatMap((id) => Object.entries(STACKS[id][1])), ["README.md", guide.join("\n") + "\n"]];
}

async function siteFiles(name, content, media, records, info) {
  const files = [], assets = new Map(), tables = new Map(), infos = new Map(), rules = new Map();
  let database = false;
  for (const p of content.pages) for (const b of p.blocks) {
    for (const id of [b.media, ...b.items.map((i) => i.media)]) if (id && !assets.has(id)) assets.set(id, await media(id));
    if (b.kind === "records" && b.app && !tables.has(b.app)) tables.set(b.app, await records(b.app));
    if ((b.kind === "entry" || b.kind === "board") && b.app) { database = true; if (!infos.has(b.app)) infos.set(b.app, await info(b.app)); }
  }
  if (content.icon) assets.set(content.icon, await media(content.icon));
  const file = (slug) => slug + ".html";
  // 最初のページは、名前にかかわらず index.html
  const slugs = new Map(content.pages.map((p, i) => [p.slug, i ? p.slug : "index"]));
  for (const [i, p] of content.pages.entries()) {
    const doc = document.implementation.createHTMLDocument("");
    const h = {
      doc,
      // 指定ごとにクラスを作り、見た目は style.css にまとめる
      style(e, style) {
        const text = Object.entries(style).map(([k, v]) => k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase()) + ":" + v).join(";");
        if (!text) return;
        if (!rules.has(text)) rules.set(text, "s" + (rules.size + 1));
        e.classList.add(rules.get(text));
      },
      media: (e, id) => e.setAttribute("src", "media/" + assets.get(id).name),
      href: (link) => link.startsWith("page:") ? file(slugs.get(link.slice(5)) || "index") : link,
      records: (app) => tables.get(app),
      info: (app) => infos.get(app),
      edit() {},
    };
    doc.documentElement.lang = "ja";
    const meta = (attributes) => { const m = doc.createElement("meta"); for (const [k, v] of Object.entries(attributes)) m.setAttribute(k, v); return m; };
    const css = doc.createElement("link");
    css.rel = "stylesheet"; css.setAttribute("href", "style.css");
    const title = doc.createElement("title");
    title.textContent = i ? p.title + " | " + name : name;
    doc.head.replaceChildren(meta({ charset: "utf-8" }), meta({ name: "viewport", content: "width=device-width, initial-scale=1" }), title, css,
      meta({ property: "og:title", content: title.textContent }), meta({ property: "og:type", content: "website" }));
    if (p.blocks.some((b) => (b.kind === "entry" || b.kind === "board") && b.app)) { const script = doc.createElement("script"); script.setAttribute("src", "db.js"); script.setAttribute("defer", ""); doc.head.append(script); }
    if (p.description) doc.head.append(meta({ name: "description", content: p.description }), meta({ property: "og:description", content: p.description }));
    if (content.icon) { const icon = doc.createElement("link"); icon.rel = "icon"; icon.setAttribute("href", "media/" + assets.get(content.icon).name); doc.head.append(icon); }
    doc.body.className = "site";
    const main = doc.createElement("main");
    main.append(...p.blocks.map((b) => renderBlock(h, b)));
    doc.body.append(renderHeader(h, name, content, i), main);
    if (content.footer) doc.body.append(make(h, "footer", content.footer));
    files.push([file(i ? p.slug : "index"), "<!doctype html>\n" + doc.documentElement.outerHTML]);
  }
  // 後に書いた指定が勝つように、ブロックごとの見た目は最後に置く
  const own = [...rules].map(([text, cls]) => ".site ." + cls + "{" + text + "}");
  files.push(["style.css", "body{margin:0}\n" + siteStyle(content.theme, ".site").replace(/^\.site\{/, "body.site{") + "\n" + own.join("\n") + "\n"]);
  for (const a of assets.values()) files.push(["media/" + a.name, a.bytes]);
  if (database) {
    files.push(["db.js", DB_SCRIPT]);
    const apps = {};
    for (const [app, v] of infos) {
      const fields = dbFields(v), codes = new Set(fields.map((f) => f.code));
      apps[app] = {
        fields: fields.map((f) => ({ code: f.code, type: f.type, required: Boolean(f.required), options: f.options || [] })),
        next: v.records.reduce((m, r) => Math.max(m, r.id), 0) + 1,
        records: v.records.map((r) => ({ id: r.id, values: Object.fromEntries(Object.entries(r.values).filter(([k]) => codes.has(k))) })),
      };
    }
    files.push(["db.json", JSON.stringify(apps)]);
  }
  files.push(["PUBLISH.txt", [
    "公開の手順 / How to publish", "",
    "1. この ZIP を展開します。 / Unzip this file.",
    "2. PUBLISH.txt 以外の中身(index.html・style.css・media など)を、Web サーバーの公開フォルダーへ、フォルダーの形のまま置きます(FTP・SFTP・サーバー会社のファイル管理画面など)。 / Upload everything except PUBLISH.txt to your web root, keeping folders.",
    "3. ブラウザでそのアドレスを開いて確認します。 / Open the address and check.",
    "直すときは、ビルダーで直してもう一度書き出し、同じ場所へ上書きします。 / To update, export again and overwrite.", "",
  ].join("\r\n")]);
  return files;
}
