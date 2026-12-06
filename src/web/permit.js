"use strict";
// 表とホームページの画面を、利用者の権限に合わせる(実際の拒否はサーバーが行う)
async function permit() {
  let me = null;
  try { me = await call("Session/Me", {}); } catch { /* トークンが未入力なら、後の呼び出しが理由を表示する */ }
  const limited = Boolean(me && me.limited), only = Boolean(me && !me.write);
  document.body.classList.toggle("nopage", limited);
  document.body.classList.toggle("readonly", only);
  const formula = document.getElementById("formula");
  if (formula) formula.readOnly = only;
  const note = document.getElementById("permit");
  note.textContent = limited ? "この利用者は、割り当てられたアプリのレコードだけを使えます。左上の「アプリ / Apps」から開いてください。 / This user can only use the records of their apps."
    : only ? "閲覧のみの利用者です。変更はできません。 / Read only: changes are not possible." : "";
}
const readonly = () => document.body.classList.contains("readonly");
