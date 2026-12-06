"use strict";
// 表の選んだ範囲からグラフ(棒・折れ線・円)を描く。左の列が項目名、右の列が数。1行目が文字だけなら系列名。
const CHART_COLORS = ["#2e6fba", "#e08a1e", "#3a9a52", "#a8262f", "#6a3d9a", "#1f9aa0", "#8a6d1f", "#d0549a"];

// rows は表示中の文字の表。戻り値 { labels, series: [{ name, values }] }。数が無ければ null
function chartData(rows) {
  const number = (t) => { const s = String(t).replace(/[,¥%\s]/g, ""); return s !== "" && Number.isFinite(Number(s)) ? Number(s) : null; };
  if (!rows.length || !rows[0].length) return null;
  const columns = rows[0].length, first = columns > 1 ? 1 : 0;
  const heading = rows.length > 1 && rows[0].slice(first).every((t) => number(t) === null);
  const body = (heading ? rows.slice(1) : rows).filter((r) => r.slice(first).some((t) => number(t) !== null));
  if (!body.length) return null;
  const series = [];
  for (let c = first; c < columns && series.length < CHART_COLORS.length; c++) {
    if (!body.some((r) => number(r[c]) !== null)) continue;
    series.push({ name: heading && rows[0][c] ? rows[0][c] : "系列" + (series.length + 1), values: body.map((r) => number(r[c])) });
  }
  return { labels: body.map((r, i) => (first ? r[0] : String(i + 1))), series };
}

function drawChartSvg(data, type) {
  const svg = (tag, attributes, text) => {
    const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, v);
    if (text !== undefined) e.textContent = text;
    return e;
  };
  const width = 640, height = 360, left = 60, bottom = 40, top = 30;
  const root = svg("svg", { viewBox: "0 0 " + width + " " + height, width, height, role: "img", "aria-label": "グラフ / Chart", "font-family": "sans-serif", "font-size": 12 });
  const short = (t) => (t.length > 10 ? t.slice(0, 9) + "…" : t);
  const show = (v) => v.toLocaleString("ja-JP", { maximumFractionDigits: 2 });
  const legend = (names) => names.forEach((n, i) => {
    const x = type === "pie" ? 400 : left + i * 110, y = type === "pie" ? 40 + i * 20 : 10;
    root.append(svg("rect", { x, y, width: 12, height: 12, fill: CHART_COLORS[i % CHART_COLORS.length] }), svg("text", { x: x + 16, y: y + 11 }, short(n)));
  });
  if (type === "pie") {
    // 円は最初の系列の、正の値だけ
    const parts = data.labels.map((label, i) => [label, data.series[0].values[i]]).filter((p) => p[1] > 0).slice(0, 16);
    const total = parts.reduce((s, p) => s + p[1], 0);
    let angle = -Math.PI / 2;
    const at = (a) => (200 + 150 * Math.cos(a)) + " " + (185 + 150 * Math.sin(a));
    parts.forEach(([, value], i) => {
      const next = angle + (value / total) * Math.PI * 2, fill = CHART_COLORS[i % CHART_COLORS.length];
      root.append(parts.length === 1 ? svg("circle", { cx: 200, cy: 185, r: 150, fill }) : svg("path", { d: "M200 185L" + at(angle) + "A150 150 0 " + (next - angle > Math.PI ? 1 : 0) + " 1 " + at(next) + "Z", fill, stroke: "#fff" }));
      angle = next;
    });
    legend(parts.map(([label, value]) => label + " " + Math.round((value / total) * 100) + "%"));
    return root;
  }
  const all = data.series.flatMap((s) => s.values).filter((v) => v !== null);
  const low = Math.min(0, ...all), high = Math.max(0, ...all);
  const y = (v) => height - bottom - ((v - low) / (high - low || 1)) * (height - bottom - top - 10);
  const slot = (width - left - 10) / data.labels.length;
  for (let i = 0; i <= 4; i++) {
    const v = low + ((high - low) * i) / 4;
    root.append(svg("line", { x1: left, x2: width - 10, y1: y(v), y2: y(v), stroke: "#ddd" }), svg("text", { x: left - 6, y: y(v) + 4, "text-anchor": "end" }, show(v)));
  }
  data.series.forEach((series, s) => {
    const fill = CHART_COLORS[s], bar = (slot * 0.8) / data.series.length;
    let path = "", pen = "M";
    series.values.forEach((v, i) => {
      if (v === null) { pen = "M"; return; }
      const x = left + slot * i;
      if (type === "line") {
        path += pen + (x + slot / 2) + " " + y(v); pen = "L";
        const dot = svg("circle", { cx: x + slot / 2, cy: y(v), r: 3, fill });
        dot.append(svg("title", {}, data.labels[i] + ": " + show(v)));
        root.append(dot);
      } else {
        const rect = svg("rect", { x: x + slot * 0.1 + bar * s, y: Math.min(y(v), y(0)), width: Math.max(1, bar - 1), height: Math.abs(y(v) - y(0)), fill });
        rect.append(svg("title", {}, data.labels[i] + ": " + show(v)));
        root.append(rect);
      }
    });
    if (path) root.append(svg("path", { d: path, fill: "none", stroke: fill, "stroke-width": 2 }));
  });
  // 項目が多いときは間引いて書く
  const every = Math.ceil(data.labels.length / 10);
  data.labels.forEach((label, i) => { if (i % every === 0) root.append(svg("text", { x: left + slot * (i + 0.5), y: height - bottom + 18, "text-anchor": "middle" }, short(label))); });
  root.append(svg("line", { x1: left, x2: width - 10, y1: y(0), y2: y(0), stroke: "#555" }));
  legend(data.series.map((s) => s.name));
  return root;
}

// 表の今の値から、範囲の文字の表を作る
function chartRows({ r1, r2, c1, c2 }) {
  const rows = [];
  for (let r = r1; r <= r2; r++) if (!hidden.has(r)) rows.push(Array.from({ length: c2 - c1 + 1 }, (_, i) => display(name(r, c1 + i))));
  return rows;
}
// 表の下に置いたグラフを描き直す
function drawKept() {
  const box = document.getElementById("charts"), charts = (sheet && sheet.layout && sheet.layout.charts) || [];
  box.replaceChildren(...charts.map((chart, i) => {
    const [from, to] = chart.range.split(":").map(position), data = chartData(chartRows({ r1: from[0], r2: to[0], c1: from[1], c2: to[1] }));
    const figure = document.createElement("figure"), caption = document.createElement("figcaption"), remove = document.createElement("button");
    caption.textContent = chart.range + " ";
    remove.type = "button"; remove.textContent = "外す / Remove"; remove.className = "writer";
    remove.onclick = () => { const layout = newLayout(); layout.charts = layout.charts.filter((_, n) => n !== i); change({}, layout); };
    caption.append(remove);
    figure.append(caption, data ? drawChartSvg(data, chart.kind) : "数がありません / No numbers");
    return figure;
  }));
}

function openChart() {
  if (!needSheet()) return;
  const area = bounds(), { r1, r2, c1, c2 } = area;
  const data = chartData(chartRows(area));
  if (!data) return say("数を含む範囲を選んでください(左の列が項目名)/ Select labels and numbers");
  const dialog = $("chartdialog"), body = $("chartbody");
  const draw = () => body.replaceChildren(drawChartSvg(data, $("charttype").value));
  $("charttype").onchange = draw;
  $("chartsave").onclick = () => save("chart.svg", [new XMLSerializer().serializeToString(body.firstChild)], "image/svg+xml");
  $("chartkeep").onclick = () => {
    const layout = newLayout();
    if (layout.charts.length >= 12) return say("グラフは12個までです / At most 12 charts");
    layout.charts = [...layout.charts, { range: name(r1, c1) + ":" + name(r2, c2), kind: $("charttype").value }];
    dialog.close();
    change({}, layout);
  };
  $("chartclose").onclick = () => dialog.close();
  draw();
  dialog.showModal();
}
if (typeof document !== "undefined") document.getElementById("chart").onclick = openChart;
