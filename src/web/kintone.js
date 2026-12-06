"use strict";
// kintone との相互変換の画面。
const opened = () => { if (!current) throw new Error("先にアプリを開いてください / Open an app first"); return current; };
const utf8 = async (file) => {
  try { return new TextDecoder("utf-8", { fatal: true }).decode(await file.arrayBuffer()); }
  catch { throw new Error(file.name + ": UTF-8 で保存してください / Save as UTF-8"); }
};
function warn(list) { $("kwarnings").textContent = list.length ? "注意 / Notes: " + list.join(" ・ ") : ""; }
async function imported(result) {
  await listApps();
  await open(result.app);
  warn(result.warnings);
  say(result.records + " 件を取り込みました / records imported");
}
$("kpull").onclick = () => run(async () => {
  warn([]);
  say("kintone から読み込み中 / Loading from kintone");
  await imported(await call("Kintone/Pull", { url: $("kurl").value, token: $("ktoken").value, name: $("kname").value || null }));
});
$("kpush").onclick = () => run(async () => {
  const app = opened();
  if (!confirm("「" + app.name + "」のレコードを kintone のアプリへ追加します。何度も送ると重複します。 / Add records to the kintone app? Sending again duplicates them.")) return;
  warn([]);
  say("送信中 / Sending");
  const result = await call("Kintone/Push", { app: app.app, url: $("kurl").value, token: $("ktoken").value });
  warn(result.warnings);
  say(result.sent + " 件を kintone へ追加しました / records sent");
});
$("kimport").onclick = () => run(async () => {
  const fields = $("kfields").files[0], records = $("krecords").files[0];
  if (!fields) throw new Error("フィールド定義の JSON を選んでください / Choose the field definition");
  const body = { name: $("kname").value || fields.name.replace(/\.json$/i, ""), definition: JSON.parse(await utf8(fields)) };
  if (records) {
    const text = await utf8(records);
    if (/\.csv$/i.test(records.name)) body.csv = text; else body.records = JSON.parse(text);
  }
  const status = $("kstatus").files[0];
  if (status) body.status = JSON.parse(await utf8(status));
  const views = $("kviews").files[0];
  if (views) body.views = JSON.parse(await utf8(views));
  warn([]);
  await imported(await call("Kintone/Import", body));
});
$("kexport").onclick = () => run(async () => {
  const app = opened(), result = await call("Kintone/Export", { app: app.app });
  const readme = "kintone へ移す手順 / Moving to kintone\n\n1. kintone-fields.json の項目を kintone のアプリに作る(フォーム設定の API: POST /k/v1/preview/app/form/fields.json)。\n2. records.csv を kintone の「ファイルから読み込む」で取り込むか、records.json を API で追加する。\n計算項目はレコードに含みません。写真・動画の中身は含みません。\n";
  save("kintone-app" + app.app + ".zip", zip([
    ["kintone-fields.json", JSON.stringify(result.definition, null, 2)],
    ["records.json", JSON.stringify({ records: result.records }, null, 2)],
    ["records.csv", "﻿" + result.csv],
    ["README.txt", readme + (result.process ? "- process.json はプロセス管理の設定です(API: PUT /k/v1/preview/app/status.json)。\n" : "") + (result.views ? "- views.json は一覧の設定です(API: PUT /k/v1/preview/app/views.json)。\n" : "")],
    ...(result.views ? [["views.json", JSON.stringify(result.views, null, 2)]] : []),
    ...(result.process ? [["process.json", JSON.stringify(result.process, null, 2)]] : []),
  ]), "application/zip");
  warn(result.warnings);
});
