"use strict";
// 「コードを出力」の画面。アプリの画面と表の画面で同じものを使う。
(() => {
  const box = document.getElementById("generate");
  const choose = (title, type, field, items) => {
    const set = document.createElement("fieldset"), legend = document.createElement("legend");
    legend.textContent = title; set.append(legend);
    for (const [value, label, checked] of items) {
      const l = document.createElement("label"), input = document.createElement("input");
      input.type = type; input.name = "gen-" + field; input.value = value; input.checked = checked;
      l.append(input, " " + label + " "); set.append(l);
    }
    return set;
  };
  const go = document.createElement("button");
  go.type = "button"; go.textContent = "コードを出力(ZIP)/ Generate code";
  const note = document.createElement("p");
  note.setAttribute("role", "status");
  box.append(
    choose("出力する言語(複数可)/ Output languages", "checkbox", "target", [["html", "HTML5・CSS3・Bootstrap", true], ["typescript", "TypeScript", false], ["python", "Python・FastAPI・aruaru-db", false], ["rust", "Rust・axum", false], ["go", "Go", false]]),
    choose("画面のファイル / Screen files", "radio", "layout", [["split", "分割する / Split", true], ["single", "index.html 1つにまとめる / Single index.html", false]]),
    choose("画面の表示言語(複数可)/ UI languages", "checkbox", "language", [["ja", "日本語", true], ["en", "English", false], ["zh", "中文", false], ["ko", "한국어", false]]),
    go, note,
  );
  const values = (field) => [...box.querySelectorAll('input[name="gen-' + field + '"]:checked')].map((i) => i.value);
  go.onclick = async () => {
    note.textContent = "";
    try {
      const onSheet = box.dataset.kind === "sheet";
      const chosen = onSheet ? sheet : current;
      if (!chosen) throw new Error("先に開いてください / Open one first");
      if (onSheet) await saving;
      const { files } = await call("Code/Generate", { [onSheet ? "sheet" : "app"]: onSheet ? chosen.sheet : chosen.app, targets: values("target"), layout: values("layout")[0], languages: values("language") });
      save("rkintone-code.zip", zip(Object.entries(files)), "application/zip");
      note.textContent = "出力しました / Generated: " + Object.keys(files).join(", ");
    } catch (e) {
      note.textContent = e.message;
    }
  };
})();
