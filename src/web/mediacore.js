"use strict";
// 写真と動画のアップロード、表紙、再生(表とアプリの画面で共通)。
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
// 表紙のボタン。押すと開く
function thumbnail(control, label) {
  const b = document.createElement("button");
  b.type = "button"; b.className = "thumb"; b.setAttribute("aria-label", label + " " + mediaLabel(control));
  const poster = control.type === "photo" ? control.media : control.poster;
  if (poster) b.append(picture(poster, mediaLabel(control)));
  else if (control.type === "link" && control.provider === "youtube") {
    const img = document.createElement("img");
    img.src = "https://i.ytimg.com/vi/" + control.video + "/hqdefault.jpg"; img.alt = "YouTube"; img.referrerPolicy = "no-referrer";
    b.append(img);
  } else b.append(mediaLabel(control));
  if (control.type !== "photo") { const play = document.createElement("span"); play.className = "play"; play.textContent = "▶"; b.append(play); }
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
// 再生の窓があるページだけ。閉じたら再生を止める
if (document.getElementById("player")) {
  $("player").onclose = () => $("playerbody").replaceChildren();
  $("closeplayer").onclick = () => $("player").close();
}
