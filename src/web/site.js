"use strict";
// ホームページビルダーの編集画面。主な操作はマウスで、変更は自動で保存する。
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
const run = (action) => Promise.resolve().then(() => { say(""); return action(); }).catch((e) => say(e.message));
const copy = (v) => JSON.parse(JSON.stringify(v));

let doc = null; // { site, revision, name, content }
let pageAt = 0, selected = -1, dragged = null, apps = [];
const undoStack = [], redoStack = [], tables = new Map();
let last = "", timer = 0, saving = Promise.resolve(), dirty = false;
const style = new CSSStyleSheet();
document.adoptedStyleSheets = [style];

const current = () => doc.content.pages[pageAt];
const snapshot = () => JSON.stringify({ name: doc.name, content: doc.content });
const status = (text) => { $("status").textContent = text; };

// ── 保存と元に戻す ──
function schedule() {
  dirty = true; status("未保存 / Unsaved");
  clearTimeout(timer);
  timer = setTimeout(flush, 800);
}
function flush() {
  clearTimeout(timer);
  if (!doc || !dirty) return saving;
  const target = doc;
  dirty = false;
  saving = saving.then(async () => {
    const { revision } = await call("Sites/Save", { site: target.site, revision: target.revision, name: target.name, content: target.content });
    target.revision = revision;
    const option = [...$("sites").options].find((o) => o.value === String(target.site));
    if (option) option.textContent = target.name;
    if (!dirty) status("保存しました / Saved");
  }).catch((e) => { dirty = true; status("保存できません / Not saved"); say(e.message); });
  return saving;
}
// 変更を1つの手順として記録して保存する
function commit() {
  const now = snapshot();
  if (now === last) return;
  undoStack.push(last); if (undoStack.length > 100) undoStack.shift();
  redoStack.length = 0; last = now;
  schedule();
}
function change(edit) { if (readonly()) return say("閲覧のみです / Read only"); edit(); commit(); draw(); }
function travel(from, to) {
  commit();
  if (!from.length) return;
  to.push(last); last = from.pop();
  Object.assign(doc, JSON.parse(last));
  pageAt = Math.min(pageAt, doc.content.pages.length - 1);
  selected = -1; schedule(); draw();
}

// ── 部品の操作 ──
function insert(kind, at) {
  const blocks = current().blocks;
  change(() => { blocks.splice(at, 0, newBlock(kind)); selected = at; });
}
function move(from, to) {
  const blocks = current().blocks;
  if (to < 0 || to > blocks.length || to === from) return;
  change(() => { const [b] = blocks.splice(from, 1); selected = to > from ? to - 1 : to; blocks.splice(selected, 0, b); });
}
const up = (i) => move(i, i - 1), down = (i) => move(i, i + 2);
function duplicate(i) { change(() => { current().blocks.splice(i + 1, 0, copy(current().blocks[i])); selected = i + 1; }); }
function erase(i) { change(() => { current().blocks.splice(i, 1); selected = -1; }); }
// 部品の控え。別のページや別のサイトにも貼り付けられる
let clipboard = null;
function copyBlock(i) { clipboard = copy(current().blocks[i]); say("部品を控えました。Ctrl+V で貼り付けます / Block copied"); drawPanel(); }
function pasteBlock() {
  if (!clipboard) return;
  const blocks = current().blocks, at = selected >= 0 ? selected + 1 : blocks.length;
  change(() => { blocks.splice(at, 0, copy(clipboard)); selected = at; });
}

const PHOTOS = "image/png,image/jpeg,image/gif,image/webp";
async function place(target, b, file) {
  const media = await upload(file);
  if (doc === target) change(() => { b.media = media; });
}
// パソコンの写真をドラッグして置くと、写真の部品を作る
async function addPhotos(files, at) {
  const target = doc, blocks = current().blocks;
  const accepted = [...files].filter((f) => PHOTOS.split(",").includes(f.type)).slice(0, 20);
  if (!accepted.length) throw new Error("置けるのは写真(png・jpeg・gif・webp)です / Drop image files");
  const added = [];
  for (const file of accepted) added.push(Object.assign(newBlock("image"), { media: await upload(file), title: file.name.replace(/\.[^.]*$/, "").slice(0, 80) }));
  if (doc !== target) return;
  change(() => { selected = Math.min(at, blocks.length); blocks.splice(selected, 0, ...added); });
}
function dropTarget(e, at) {
  const files = (event) => event.dataTransfer.types.includes("Files");
  e.ondragover = (event) => { if (dragged === null && !files(event)) return; event.preventDefault(); e.classList.add("over"); };
  e.ondragleave = () => e.classList.remove("over");
  e.ondrop = (event) => {
    event.preventDefault(); e.classList.remove("over");
    if (files(event)) { const list = [...event.dataTransfer.files]; run(() => addPhotos(list, at)); return; }
    const item = dragged; dragged = null;
    if (typeof item === "string") insert(item, at); else if (item !== null) move(item, at);
  };
}
function draggable(e, item) {
  e.draggable = true;
  e.ondragstart = (event) => { dragged = item(); event.dataTransfer.setData("text/plain", "block"); event.dataTransfer.effectAllowed = "copyMove"; };
  e.ondragend = () => { dragged = null; };
}

// ── 描画 ──
function records(app) {
  if (!app) return null;
  if (!tables.has(app)) {
    tables.set(app, [["読み込み中 / Loading"]]);
    loadRows(app).then((rows) => { tables.set(app, rows); drawCanvas(); }, (e) => { tables.set(app, [[e.message]]); drawCanvas(); });
  }
  return tables.get(app);
}
const infos = new Map();
function dbInfo(app) {
  if (!infos.has(app)) {
    infos.set(app, { fields: [], records: [], loading: true });
    loadInfo(app).then((v) => { infos.set(app, v); drawCanvas(); }, (e) => { infos.set(app, { fields: [], records: [] }); say(e.message); });
  }
  const v = infos.get(app);
  return v.loading ? null : v;
}
async function loadInfo(app) {
  const info = await call("Apps/Get", { app }), found = await call("Records/List", { app, limit: 500 });
  return { fields: info.fields, records: found.records };
}
async function loadRows(app) {
  const info = await call("Apps/Get", { app }), found = await call("Records/List", { app, limit: 500 });
  const fields = info.fields.filter((f) => f.type !== "photo" && f.type !== "video");
  if (found.total > 500) say("一覧は先頭の500件だけです / Only the first 500 records are included");
  return [fields.map((f) => f.label), ...found.records.map((r) => fields.map((f) => r.values[f.code] || ""))];
}
const canvasHelpers = {
  doc: document,
  editing: true,
  style: (e, values) => Object.assign(e.style, values),
  media: (e, id) => { mediaUrl(id).then((url) => { e.src = url; }, () => e.setAttribute("alt", "見つかりません / Not found")); },
  href: () => "#",
  records,
  info: dbInfo,
  edit(e, holder, key) {
    if (readonly()) return;
    e.setAttribute("contenteditable", "plaintext-only");
    e.spellcheck = false;
    e.oninput = () => { holder[key] = e.innerText.replace(/\n$/, ""); schedule(); };
    // 設定欄へ移るときは、欄を作り直さない(押した先が消えないように)
    e.onblur = (event) => { commit(); if (!$("panel").contains(event.relatedTarget)) drawPanel(); };
  },
};
function drawCanvas() {
  if (!doc) return;
  style.replaceSync(siteStyle(doc.content.theme, "#canvas"));
  const header = renderHeader(canvasHelpers, doc.name, doc.content, pageAt);
  [...header.querySelectorAll("a")].forEach((a, i) => { a.onclick = (e) => { e.preventDefault(); pageAt = i; selected = -1; draw(); }; });
  const main = document.createElement("main");
  current().blocks.forEach((b, i) => {
    const wrap = document.createElement("div"), handles = document.createElement("div"), grip = document.createElement("span");
    wrap.className = "wrap" + (i === selected ? " selected" : "");
    handles.className = "handles";
    grip.textContent = "⠿ 移動"; draggable(grip, () => i);
    const tool = (text, title, action) => { const t = document.createElement("button"); t.type = "button"; t.textContent = text; t.title = title; t.onclick = (e) => { e.stopPropagation(); action(i); }; return t; };
    handles.append(grip, tool("↑", "上へ / Up", up), tool("↓", "下へ / Down", down), tool("⧉", "複製 / Duplicate", duplicate), tool("✕", "削除 / Delete", erase));
    wrap.append(renderBlock(canvasHelpers, b), handles);
    wrap.onclick = (e) => {
      if (e.target.closest("a")) e.preventDefault();
      if (selected === i) return;
      selected = i;
      for (const other of main.querySelectorAll(".wrap")) other.classList.toggle("selected", other === wrap);
      drawPanel();
    };
    dropTarget(wrap, i);
    main.append(wrap);
  });
  // 写真がまだない場所は、押すとファイルを選べる
  main.querySelectorAll(".b-image .hint, .b-split .hint").forEach((hint) => {
    const i = [...main.children].indexOf(hint.closest(".wrap"));
    hint.style.cursor = "pointer";
    hint.onclick = () => run(async () => { const target = doc, b = current().blocks[i], file = await choose(PHOTOS); if (file) await place(target, b, file); });
  });
  const end = document.createElement("div");
  end.className = "end"; end.textContent = "ここへ部品をドラッグ / Drop blocks here";
  dropTarget(end, current().blocks.length);
  main.append(end);
  const parts = [header, main];
  if (doc.content.footer) { const f = document.createElement("footer"); f.textContent = doc.content.footer; parts.push(f); }
  $("canvas").replaceChildren(...parts);
  if (!readonly()) bindDatabase($("canvas"), call);
}
function draw() {
  $("tools").hidden = $("work").hidden = !doc;
  if (!doc) return;
  drawCanvas();
  drawPanel();
}

// ── 右の設定欄 ──
const node = (tag, text) => { const e = document.createElement(tag); if (text !== undefined) e.textContent = text; return e; };
function button(text, action) { const b = node("button", text); b.type = "button"; b.onclick = () => run(action); return b; }
function field(label, input) { const l = node("label", label); l.append(input); return l; }
// 入力中は画面だけを直し、入力が終わったら手順として記録する
function input(label, holder, key, type = "text") {
  const e = node(type === "area" ? "textarea" : "input");
  if (type !== "area") e.type = type;
  e.value = holder[key] || (type === "color" ? "#ffffff" : "");
  e.oninput = () => { holder[key] = type === "number" || type === "range" ? Number(e.value) : e.value; schedule(); drawCanvas(); };
  e.onchange = commit;
  return field(label, e);
}
function select(label, value, options, choose) {
  const e = node("select");
  e.append(...options.map(([v, t]) => new Option(t, v)));
  e.value = value;
  e.onchange = () => run(() => choose(e.value));
  return field(label, e);
}
function link(label, holder) {
  const wrap = node("div");
  const target = input(label + "(https:// mailto: tel:)", holder, "link");
  wrap.append(target, select("ページへのリンク / Link to a page", (holder.link || "").startsWith("page:") ? holder.link : "", [["", "—"], ...doc.content.pages.map((p) => ["page:" + p.slug, p.title])], (v) => change(() => { holder.link = v; })));
  return wrap;
}
function choose(accept, multiple = false) {
  const e = $("file");
  e.value = ""; e.accept = accept; e.multiple = multiple;
  return new Promise((done) => { e.onchange = () => done(e.files[0]); e.click(); });
}
function photo(holder, accept = PHOTOS, label = "写真 / Photo") {
  const row = node("div"); row.className = "row";
  row.append(node("span", label + (holder.media ? " ✓ " : " ")), button("ファイルを選ぶ / Choose", async () => {
    const target = doc, file = await choose(accept);
    if (!file) return;
    const media = await upload(file);
    if (doc !== target) return;
    change(() => { holder.media = media; if ("video" in holder) holder.video = ""; });
  }));
  if (holder.media) row.append(button("外す / Remove", () => change(() => { holder.media = 0; })));
  return row;
}
function styling(b, parts) {
  parts.push(select("そろえ / Align", b.align, [["", "標準"], ["left", "左 / Left"], ["center", "中央 / Center"], ["right", "右 / Right"]], (v) => change(() => { b.align = v; })));
  for (const [key, label] of [["color", "文字色 / Text color"], ["background", "背景色 / Background"]]) {
    const row = node("div");
    row.append(input(label, b, key, "color"), button("標準に戻す / Reset", () => change(() => { b[key] = ""; })));
    parts.push(row);
  }
}
function faqEditor(b) {
  const parts = b.items.map((item, i) => {
    const box = node("fieldset"), row = node("div"); row.className = "row";
    row.append(button("↑", () => i && change(() => b.items.splice(i - 1, 0, ...b.items.splice(i, 1)))), button("削除 / Delete", () => change(() => b.items.splice(i, 1))));
    box.append(node("legend", "質問 " + (i + 1)), input("質問 / Question", item, "title"), input("答え / Answer", item, "text", "area"), row);
    return box;
  });
  parts.push(button("質問を追加 / Add a question", () => change(() => b.items.push({ title: "新しい質問", text: "答え", media: 0, link: "" }))));
  return parts;
}
function cardEditor(b) {
  const parts = b.items.map((item, i) => {
    const box = node("fieldset"), row = node("div"); row.className = "row";
    row.append(button("↑", () => i && change(() => b.items.splice(i - 1, 0, ...b.items.splice(i, 1)))), button("削除 / Delete", () => change(() => b.items.splice(i, 1))));
    box.append(node("legend", "カード " + (i + 1)), input("見出し / Title", item, "title"), input("説明 / Text", item, "text", "area"), link("リンク / Link", item), photo(item), row);
    return box;
  });
  parts.push(button("カードを追加 / Add a card", () => change(() => b.items.push({ title: "新しいカード", text: "", media: 0, link: "" }))));
  return parts;
}
function galleryEditor(b) {
  const parts = b.items.map((item, i) => {
    const box = node("fieldset"), row = node("div"); row.className = "row";
    row.append(button("↑", () => i && change(() => b.items.splice(i - 1, 0, ...b.items.splice(i, 1)))), button("削除 / Delete", () => change(() => b.items.splice(i, 1))));
    box.append(node("legend", "写真 " + (i + 1)), input("説明 / Caption", item, "title"), photo(item), row);
    return box;
  });
  parts.push(button("写真をまとめて追加 / Add photos", async () => {
    const target = doc, picker = $("file");
    const first = await choose(PHOTOS, true), files = first ? [...picker.files] : [];
    const added = [];
    for (const file of files.slice(0, 30 - b.items.length)) added.push({ title: file.name.replace(/\.[^.]*$/, "").slice(0, 80), text: "", media: await upload(file), link: "" });
    if (doc === target && added.length) change(() => b.items.push(...added));
    if (files.length > added.length) say("1つのギャラリーは30枚までです / At most 30 photos");
  }));
  return parts;
}
function stepsEditor(b) {
  const parts = b.items.map((item, i) => {
    const box = node("fieldset"), row = node("div"); row.className = "row";
    row.append(button("↑", () => i && change(() => b.items.splice(i - 1, 0, ...b.items.splice(i, 1)))), button("削除 / Delete", () => change(() => b.items.splice(i, 1))));
    box.append(node("legend", "手順 " + (i + 1)), input("見出し / Title", item, "title"), input("説明 / Text", item, "text", "area"), link("リンク / Link", item), row);
    return box;
  });
  parts.push(button("手順を追加 / Add a step", () => {
    if (b.items.length >= 30) throw new Error("手順は30件までです / At most 30 steps");
    change(() => b.items.push({ title: "新しい手順", text: "", media: 0, link: "" }));
  }));
  return parts;
}
function newsEditor(b) {
  const parts = [button("お知らせを足す(一番上に)/ Add news", () => {
    if (b.items.length >= 30) throw new Error("お知らせは30件までです。古いものを削除してください / At most 30 items");
    change(() => b.items.unshift({ title: today(), text: "お知らせの内容", media: 0, link: "" }));
  })];
  b.items.forEach((item, i) => {
    const box = node("fieldset");
    box.append(node("legend", "お知らせ " + (i + 1)), input("日付 / Date", item, "title"), input("内容 / Text", item, "text", "area"), link("リンク / Link", item), button("削除 / Delete", () => change(() => b.items.splice(i, 1))));
    parts.push(box);
  });
  return parts;
}
// 部品を別のページの最後へ移す
function sendTo(i, to) {
  const target = doc.content.pages[to];
  if (!target || to === pageAt) return;
  if (target.blocks.length >= 100) throw new Error("移る先のページは部品がいっぱいです / The page is full");
  change(() => { target.blocks.push(...current().blocks.splice(i, 1)); selected = -1; });
  say("「" + target.title + "」へ移しました / Moved");
}
function blockPanel(b) {
  const parts = [node("h2", KINDS[b.kind])], add = (...list) => parts.push(...list);
  const title = (label = "見出し / Title") => input(label, b, "title");
  if (b.kind === "hero") add(title(), input("文章 / Text", b, "text", "area"), input("ボタンの文字 / Button label", b, "label"), link("ボタンのリンク / Button link", b), photo(b));
  if (b.kind === "heading") add(title(), select("大きさ / Level", String(b.size || 2), [["1", "大 / Large"], ["2", "中 / Medium"], ["3", "小 / Small"]], (v) => change(() => { b.size = Number(v); })));
  if (b.kind === "text") add(input("文章 / Text", b, "text", "area"));
  if (b.kind === "image") add(photo(b), title("写真の説明(代替文字)/ Alt text"), input("下の説明文 / Caption", b, "text"), input("幅 % / Width", b, "size", "range"), link("押したときのリンク / Link", b));
  if (b.kind === "button" || b.kind === "contact") {
    if (b.kind === "contact") add(title(), input("文章 / Text", b, "text", "area"));
    add(input("ボタンの文字 / Label", b, "label"), link(b.kind === "contact" ? "連絡先 / Contact link" : "リンク / Link", b));
  }
  if (b.kind === "list") add(input("1行に1項目 / One per line", b, "text", "area"));
  if (b.kind === "table") add(input("1行に1行、列は | で区切る(1行目が見出し)/ Rows; columns split by |", b, "text", "area"));
  if (b.kind === "cards") add(...cardEditor(b));
  if (b.kind === "faq") add(title(), ...faqEditor(b));
  if (b.kind === "gallery") add(title(), ...galleryEditor(b));
  if (b.kind === "news") add(title(), ...newsEditor(b));
  if (b.kind === "steps") add(title(), ...stepsEditor(b));
  if (b.kind === "map") add(title(), input("住所や施設名 / Address or place", b, "text", "area"), input("ボタンの文字 / Button label", b, "label"));
  if (b.kind === "split") add(photo(b), title(), input("文章 / Text", b, "text", "area"), input("ボタンの文字(空ならボタンなし)/ Button label", b, "label"), link("ボタンのリンク / Button link", b));
  if (b.kind === "video") {
    const url = node("input");
    url.placeholder = "YouTube / Vimeo / ニコニコ の URL";
    if (b.video) url.value = { youtube: "https://youtu.be/", vimeo: "https://vimeo.com/", niconico: "https://nico.ms/" }[b.provider] + b.video;
    url.onchange = () => run(() => {
      const found = url.value.trim() ? parseVideoUrl(url.value) : { provider: null, video: "" };
      if (!found) throw new Error("対応していない URL です / Unsupported URL");
      change(() => { Object.assign(b, found); if (found.video) b.media = 0; });
    });
    add(title("動画の説明 / Title"), field("動画の URL / Video URL", url), photo(b, "video/mp4,video/webm", "または動画ファイル / Or a file"));
  }
  if (b.kind === "records") add(title(), select("アプリ / App", String(b.app), [["0", "—"], ...apps.map((a) => [String(a.app), a.name])], (v) => change(() => { b.app = Number(v); })), Object.assign(node("p", "書き出すと、この一覧の内容は公開されます。個人情報に注意してください。 / Exported records become public."), { className: "note" }));
  if (b.kind === "entry" || b.kind === "board") {
    add(title(), select("アプリ / App", String(b.app), [["0", "—"], ...apps.map((a) => [String(a.app), a.name])], (v) => change(() => { b.app = Number(v); infos.delete(b.app); })));
    if (b.kind === "entry") add(input("ボタンの文字 / Button label", b, "label"));
    add(Object.assign(node("p", "この画面では、押すと実際にアプリへ登録・削除されます。公開するサイトでは、登録・削除を受けるサーバーが別に要ります。 / Buttons here really add and delete records. A published site needs a server that accepts them."), { className: "note" }));
  }
  if (b.kind === "spacer") add(input("高さ / Height", b, "size", "range"));
  if (!["divider", "spacer"].includes(b.kind)) styling(b, parts);
  const row = node("div"); row.className = "row";
  row.append(button("↑", () => up(selected)), button("↓", () => down(selected)), button("複製 / Duplicate", () => duplicate(selected)), button("コピー / Copy", () => copyBlock(selected)), button("削除 / Delete", () => erase(selected)), button("ページの設定へ / Page settings", () => { selected = -1; draw(); }));
  add(row);
  if (doc.content.pages.length > 1) add(select("別のページへ移す / Move to page", "", [["", "—"], ...doc.content.pages.map((p, i) => [String(i), p.title]).filter((o) => o[0] !== String(pageAt))], (v) => { if (v) sendTo(selected, Number(v)); }));
  for (const r of parts.flatMap((p) => [...p.querySelectorAll("input[type=range]")])) { const spacer = b.kind === "spacer"; r.min = spacer ? 8 : 10; r.max = spacer ? 400 : 100; r.value = b.size || (spacer ? 40 : 100); }
  return parts;
}
function renamePage(page, slug) {
  slug = slug.trim().toLowerCase();
  const taken = doc.content.pages.some((p) => p !== page && p.slug === slug);
  if (!/^[a-z0-9-]{1,40}$/.test(slug) || taken || (slug === "index" && page !== doc.content.pages[0])) throw new Error("ファイル名は半角の英小文字・数字・- で、重ならないようにします / Use a unique name of a-z, 0-9 and -");
  const from = "page:" + page.slug;
  change(() => {
    for (const b of doc.content.pages.flatMap((p) => p.blocks)) for (const h of [b, ...b.items]) if (h.link === from) h.link = "page:" + slug;
    page.slug = slug;
  });
}
function unusedSlug(base) {
  let n = 1;
  while (doc.content.pages.some((p) => p.slug === base + n)) n++;
  return base + n;
}
function movePage(to) {
  const pages = doc.content.pages;
  if (to < 0 || to >= pages.length) return;
  change(() => {
    pages.splice(to, 0, ...pages.splice(pageAt, 1));
    pageAt = to;
    // index は先頭だけが名乗れる
    pages.forEach((p, i) => {
      if (!i || p.slug !== "index") return;
      const slug = unusedSlug("page");
      for (const b of pages.flatMap((q) => q.blocks)) for (const h of [b, ...b.items]) if (h.link === "page:index") h.link = "page:" + slug;
      p.slug = slug;
    });
  });
}
function iconRow() {
  const row = node("div"), content = doc.content; row.className = "row";
  row.append(node("span", "タブの小さな絵 / Tab icon" + (content.icon ? " ✓ " : " ")), button("ファイルを選ぶ / Choose", async () => {
    const target = doc, file = await choose("image/png");
    if (!file) return;
    const media = await upload(file);
    if (doc === target) change(() => { content.icon = media; });
  }));
  if (content.icon) row.append(button("外す / Remove", () => change(() => { delete content.icon; })));
  return row;
}
function sitePanel() {
  const page = current(), theme = doc.content.theme;
  const name = input("サイトの名前 / Site name", doc, "name");
  const pages = select("ページ / Page", String(pageAt), doc.content.pages.map((p, i) => [String(i), p.title]), (v) => { pageAt = Number(v); selected = -1; draw(); });
  const row = node("div"); row.className = "row";
  row.append(button("ページを追加 / Add", () => change(() => { doc.content.pages.push({ slug: unusedSlug("page"), title: "新しいページ", blocks: [] }); pageAt = doc.content.pages.length - 1; })),
    button("ページを複製 / Duplicate", () => {
      if (doc.content.pages.length >= 30) throw new Error("ページは30までです / At most 30 pages");
      change(() => { doc.content.pages.splice(pageAt + 1, 0, Object.assign(copy(page), { slug: unusedSlug("page"), title: page.title + " の写し" })); pageAt++; });
    }),
    ...(clipboard ? [button("部品を貼り付け / Paste", pasteBlock)] : []),
    button("前へ / Earlier", () => movePage(pageAt - 1)), button("後へ / Later", () => movePage(pageAt + 1)),
    button("このページを削除 / Delete", () => {
      if (doc.content.pages.length === 1) throw new Error("最後のページは削除できません / A site needs a page");
      if (confirm("ページ「" + page.title + "」を削除しますか / Delete this page?")) change(() => { doc.content.pages.splice(pageAt, 1); pageAt = 0; });
    }));
  const slug = node("input");
  slug.value = pageAt ? page.slug : "index"; slug.disabled = !pageAt;
  slug.onchange = () => run(() => renamePage(page, slug.value));
  const palettes = node("div"); palettes.className = "row";
  palettes.append(node("span", "配色 / Colors: "), ...PALETTES.map(([label, accent, background, text]) => {
    const b = button(label, () => change(() => Object.assign(theme, { accent, background, text })));
    b.style.borderLeft = "14px solid " + accent;
    return b;
  }));
  return [node("h2", "ページとデザイン / Pages and design"), name, pages, row, palettes, input("ページの題名 / Page title", page, "title"), input("ページの説明(検索や共有で出る文)/ Description", page, "description", "area"), field("ファイル名(.html)/ File name", slug),
    input("主な色 / Accent color", theme, "accent", "color"), input("背景色 / Background", theme, "background", "color"), input("文字色 / Text color", theme, "text", "color"),
    select("文字の形 / Font", theme.font, [["sans-serif", "ゴシック / Sans"], ["serif", "明朝 / Serif"], ["monospace", "等幅 / Mono"]], (v) => change(() => { theme.font = v; })),
    select("本文の幅 / Content width", String(theme.width), [...new Set([640, 800, 960, 1200, theme.width])].sort((a, b) => a - b).map((w) => [String(w), w + "px"]), (v) => change(() => { theme.width = Number(v); })),
    input("いちばん下の文字 / Footer", doc.content, "footer", "area"),
    iconRow(),
    Object.assign(node("p", "部品を押すと、その部品の設定が出ます。文字は画面の上で直接直せます。 / Click a block to edit it; type directly on the page."), { className: "note" })];
}
function drawPanel() {
  if (!doc) return;
  const b = current().blocks[selected];
  $("panel").replaceChildren(...(b ? blockPanel(b) : sitePanel()));
}

// ── 開く・作る・書き出す ──
async function list(open) {
  const { sites } = await call("Sites/List", {});
  apps = (await call("Apps/List", {})).apps;
  $("sites").replaceChildren(new Option("—", ""), ...sites.map((s) => new Option(s.name, s.site)));
  const id = open || (sites[0] && sites[0].site);
  if (id) await load(id); else { doc = null; draw(); }
}
async function load(id) {
  await flush();
  if (dirty) throw new Error("前のサイトを保存できていません / The previous site is not saved");
  const found = await call("Sites/Get", { site: id });
  doc = { site: found.site, revision: found.revision, name: found.name, content: found.content };
  $("sites").value = id;
  pageAt = 0; selected = -1; undoStack.length = redoStack.length = 0; last = snapshot(); tables.clear();
  status(""); draw();
}
async function exportSite() {
  commit(); await flush();
  const blocks = doc.content.pages.flatMap((p) => p.blocks);
  if (blocks.some((b) => b.kind === "records" && b.app) && !confirm("アプリのレコードを、公開用のファイルに含めます。公開してよい内容ですか。 / Include app records in the public files?")) return;
  const extensions = { "image/png": "png", "image/jpeg": "jpg", "image/gif": "gif", "image/webp": "webp", "video/mp4": "mp4", "video/webm": "webm" };
  const media = async (id) => {
    const parts = [];
    let offset = 0, info;
    do {
      info = await call("Media/Read", { media: id, offset });
      const bytes = Uint8Array.from(atob(info.data), (c) => c.charCodeAt(0));
      if (!bytes.length) throw new Error("写真・動画を読めません / Incomplete file");
      parts.push(bytes); offset += bytes.length;
    } while (offset < info.size);
    return { name: id + "." + extensions[info.type], bytes: new Uint8Array(await new Blob(parts).arrayBuffer()) };
  };
  status("書き出し中 / Exporting");
  const chosen = [...document.querySelectorAll("#stacks input:checked")].map((i) => i.value);
  const files = withStacks(await siteFiles(doc.name, doc.content, media, loadRows, loadInfo), chosen);
  save(doc.name + ".zip", zip(files), "application/zip");
  status("書き出しました。ZIP の中身を、そのまま Web サーバーへ置けます / Exported");
}

// 写真を部品の外へ落としても、ブラウザがそのファイルを開かないようにする
for (const type of ["dragover", "drop"]) window.addEventListener(type, (e) => { if (e.dataTransfer && e.dataTransfer.types.includes("Files")) e.preventDefault(); });
for (const [kind, label] of Object.entries(KINDS)) {
  const b = button("＋ " + label, () => insert(kind, selected < 0 ? current().blocks.length : selected + 1));
  draggable(b, () => kind);
  $("palette").append(b);
}
$("template").append(...Object.entries(SITE_TEMPLATES).map(([id, [label]]) => new Option(label, id)));
$("template").value = "company";
$("create").onclick = () => run(async () => {
  const [label, build] = SITE_TEMPLATES[$("template").value];
  const { site: id } = await call("Sites/Create", { name: label.split(" / ")[0], content: build() });
  await list(id);
});
$("remove").onclick = () => run(async () => {
  if (!doc || !confirm("サイト「" + doc.name + "」を削除します。戻せません。 / Delete this site?")) return;
  await saving; clearTimeout(timer); dirty = false;
  await call("Sites/Delete", { site: doc.site });
  doc = null; await list();
});
$("sites").onchange = () => run(() => { const id = Number($("sites").value); return id ? load(id) : undefined; });
$("undo").onclick = () => run(() => travel(undoStack, redoStack));
$("redo").onclick = () => run(() => travel(redoStack, undoStack));
$("export").onclick = () => run(exportSite);
for (const b of document.querySelectorAll("[data-width]")) b.onclick = () => { $("canvas").style.maxWidth = b.dataset.width ? b.dataset.width + "px" : ""; };
document.addEventListener("keydown", (e) => {
  // 文字の入力中は、入力欄の操作を優先する
  if (!doc || readonly() || e.isComposing || e.target.closest("input, textarea, select, [contenteditable]")) return;
  const key = e.key.toLowerCase(), mod = e.ctrlKey || e.metaKey;
  if (mod && key === "z") travel(undoStack, redoStack);
  else if (mod && key === "y") travel(redoStack, undoStack);
  else if (selected >= 0 && mod && key === "d") duplicate(selected);
  else if (selected >= 0 && mod && key === "c" && !String(getSelection())) copyBlock(selected);
  else if (clipboard && mod && key === "v") pasteBlock();
  else if (selected >= 0 && key === "delete") erase(selected);
  else if (selected >= 0 && e.altKey && key === "arrowup") up(selected);
  else if (selected >= 0 && e.altKey && key === "arrowdown") down(selected);
  else return;
  e.preventDefault();
});
window.addEventListener("beforeunload", (e) => { if (dirty) { flush(); e.preventDefault(); } });
const start = async () => { await permit(); await list(); };
$("check").onclick = () => run(() => {
  if (!doc) return;
  const found = siteProblems(doc.content);
  say(found.length ? "直したほうがよい所 / To fix (" + found.length + "):\n" + found.slice(0, 30).join("\n") : "気になる所はありません / Nothing to fix");
});
$("token").onchange = () => run(start);
run(start);
