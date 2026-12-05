"use strict";
// 動画サイトの URL から、サイトと動画の番号だけを取り出す。知らない URL は null。
function parseVideoUrl(text) {
  let url;
  try { url = new URL(String(text).trim()); } catch { return null; }
  if (url.protocol !== "https:" && url.protocol !== "http:") return null;
  const host = url.hostname.replace(/^(www|m)\./, ""), parts = url.pathname.split("/").filter(Boolean);
  const take = (provider, video, pattern) => (video && pattern.test(video) ? { provider, video } : null);
  const youtube = /^[A-Za-z0-9_-]{11}$/, nico = /^(sm|so|nm)\d{1,12}$/, digits = /^\d{1,12}$/;
  if (host === "youtu.be") return take("youtube", parts[0], youtube);
  if (host === "youtube.com" || host === "youtube-nocookie.com") {
    return take("youtube", ["shorts", "embed", "live"].includes(parts[0]) ? parts[1] : url.searchParams.get("v"), youtube);
  }
  if (host === "vimeo.com") return take("vimeo", parts[0], digits);
  if (host === "player.vimeo.com") return take("vimeo", parts[1], digits);
  if (host === "nicovideo.jp" && parts[0] === "watch") return take("niconico", parts[1], nico);
  if (host === "nico.ms") return take("niconico", parts[0], nico);
  return null;
}
