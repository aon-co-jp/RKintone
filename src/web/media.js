"use strict";
// 写真と動画のアップロード、表の中の表紙、押したときの再生。
const isMedia = (c) => c.type === "photo" || c.type === "video" || c.type === "link";
const SITES = { youtube: "YouTube", vimeo: "Vimeo", niconico: "ニコニコ" };
const mediaLabel = (c) => "[" + (c.type === "photo" ? "写真 / photo" : c.type === "video" ? "動画 / video" : SITES[c.provider]) + "]";
const blobs = new Map(); // 番号 → 読み込み中または読み込んだ URL

function toBase64(bytes) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode.apply(null, bytes.subarray(i, i + 32768));
  return btoa(text);
}
async function upload(file) {
  const { media, chunk } = await call("Media/Create", { name: file.name.slice(0, 80) || "file", type: file.type, size: file.size });
  try {
    for (let offset = 0; offset < file.size; offset += chunk) {
      say("送信中 / Uploading " + Math.floor((offset / file.size) * 100) + "%");
      await call("Media/Append", { media, offset, data: toBase64(new Uint8Array(await file.slice(offset, offset + chunk).arrayBuffer())) });
    }
  } catch (e) {
    await call("Media/Delete", { media }).catch(() => {});
    throw e;
  }
  say("");
  return media;
}
function mediaUrl(id) {
  if (!blobs.has(id)) {
    const load = (async () => {
      const parts = [];
      let offset = 0, info;
      do {
        info = await call("Media/Read", { media: id, offset });
        const bytes = Uint8Array.from(atob(info.data), (c) => c.charCodeAt(0));
        if (!bytes.length) throw new Error("読み込みが途中で止まりました / Incomplete file");
        parts.push(bytes); offset += bytes.length;
      } while (offset < info.size);
      return URL.createObjectURL(new Blob(parts, { type: info.type }));
    })();
    blobs.set(id, load);
    load.catch(() => blobs.delete(id));
  }
  return blobs.get(id);
}
function picture(id, alt) {
  const img = document.createElement("img");
  img.alt = alt;
  mediaUrl(id).then((url) => { img.src = url; }, () => { img.alt = "見つかりません / Not found"; });
  return img;
}
// 表のマスに出す表紙。押すと開く
function mediaThumb(a, control) {
  const b = document.createElement("button");
  b.type = "button"; b.className = "thumb"; b.setAttribute("aria-label", a + " " + mediaLabel(control));
  const poster = control.type === "photo" ? control.media : control.poster;
  if (poster) b.append(picture(poster, mediaLabel(control)));
  else if (control.type === "link" && control.provider === "youtube") {
    const img = document.createElement("img");
    img.src = "https://i.ytimg.com/vi/" + control.video + "/hqdefault.jpg"; img.alt = "YouTube"; img.referrerPolicy = "no-referrer";
    b.append(img);
  } else b.append(mediaLabel(control));
  if (control.type !== "photo") { const play = document.createElement("span"); play.className = "play"; play.textContent = "▶"; b.append(play); }
  b.onmousedown = (e) => { if (e.shiftKey) e.preventDefault(); const [r, c] = position(a); select(r, c, e.shiftKey); };
  b.onclick = (e) => { if (!e.shiftKey) run(() => play(control)); };
  return b;
}
async function play(control) {
  const body = $("playerbody");
  if (control.type === "photo") body.replaceChildren(picture(control.media, "写真 / photo"));
  else if (control.type === "video") {
    say("読み込み中 / Loading");
    const video = document.createElement("video");
    video.controls = true; video.autoplay = true; video.src = await mediaUrl(control.media);
    body.replaceChildren(video);
    say("");
  } else {
    const frame = document.createElement("iframe");
    frame.title = SITES[control.provider];
    frame.allow = "autoplay; fullscreen; encrypted-media; picture-in-picture";
    frame.referrerPolicy = "strict-origin-when-cross-origin";
    frame.src = {
      youtube: "https://www.youtube-nocookie.com/embed/" + control.video + "?autoplay=1",
      vimeo: "https://player.vimeo.com/video/" + control.video + "?autoplay=1&dnt=1",
      niconico: "https://embed.nicovideo.jp/watch/" + control.video,
    }[control.provider];
    body.replaceChildren(frame);
  }
  $("player").showModal();
}
$("player").onclose = () => $("playerbody").replaceChildren(); // 閉じたら再生を止める
$("closeplayer").onclick = () => $("player").close();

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
