"use strict";
// 表のマスに写真と動画を置く。
function mediaThumb(a, control) {
  const b = thumbnail(control, a);
  b.onmousedown = (e) => { if (e.shiftKey) e.preventDefault(); const [r, c] = position(a); select(r, c, e.shiftKey); };
  return b;
}

// 選んだマスに部品を置き、表紙が見える大きさに広げる
function place(a, control) {
  const [r, c] = position(a), next = draft(a), layout = newLayout(), column = String.fromCharCode(65 + c);
  next.control = control; next.value = "";
  if (!(layout.widths[column] >= 160)) layout.widths[column] = 160;
  if (!(layout.heights[r + 1] >= 96)) layout.heights[r + 1] = 96;
  change({ [a]: next }, layout);
}
function pick(accept) {
  const input = $("mediafile");
  input.value = ""; input.accept = accept;
  return new Promise((done) => { input.onchange = () => done(input.files[0]); input.click(); });
}
const PHOTOS = "image/png,image/jpeg,image/gif,image/webp", VIDEOS = "video/mp4,video/webm";
async function addFile(type) {
  if (!needSheet()) return;
  const a = name(...cursor), target = sheet;
  const file = await pick(type === "video" ? VIDEOS : PHOTOS);
  if (!file) return;
  const media = await upload(file);
  if (sheet !== target) return say("表を切り替えたので置きませんでした / Sheet changed; not placed");
  if (type !== "poster") return place(a, { type, media });
  const old = get(a) && get(a).control;
  if (!old || (old.type !== "video" && old.type !== "link")) return say("動画のマスを選んでください / Select a video cell");
  place(a, { ...old, poster: media });
}
async function addLink() {
  if (!needSheet()) return;
  const a = name(...cursor);
  const answer = await ask("動画の URL(YouTube・Vimeo・ニコニコ)/ Video URL", [["URL", ""]]);
  if (!answer) return;
  const found = parseVideoUrl(answer[0]);
  if (!found) return say("対応していない URL です / Unsupported URL");
  place(a, { type: "link", ...found });
}
async function prune() {
  const a = await ask("どの表・テンプレートからも使われていない写真・動画を削除します。戻せません。delete と入れてください / Remove unused files; type delete", [["確認 / Confirm", ""]]);
  if (!a || a[0] !== "delete") return;
  await saving;
  const { removed } = await call("Media/Prune", {});
  blobs.clear();
  say(removed + " 件を削除しました / removed");
}
$("addphoto").onclick = () => run(() => addFile("photo"));
$("addvideo").onclick = () => run(() => addFile("video"));
$("addposter").onclick = () => run(() => { const c = sheet && get(name(...cursor)); if (!c || !c.control || (c.control.type !== "video" && c.control.type !== "link")) return say("動画のマスを選んでください / Select a video cell"); return addFile("poster"); });
$("addlink").onclick = () => run(addLink);
$("prunemedia").onclick = () => run(prune);
