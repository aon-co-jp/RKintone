// 計算式の試験 / formula tests:  node scripts/test-formula.js
const assert = require("node:assert");
const fs = require("node:fs");
const vm = require("node:vm");

const context = { assert };
vm.createContext(context);
vm.runInContext(fs.readFileSync(__dirname + "/../src/web/formula.js", "utf8") + `
var sheet = { cells: {} };
const get = (a) => sheet.cells[a];
function put(values) { sheet.cells = {}; for (const [a, v] of Object.entries(values)) sheet.cells[a] = { value: v }; }
put({ A1: "10", A2: "20", A3: "りんご", B1: "100", B2: "200", B3: "300", C1: "=C2", C2: "=C1", D1: "'=1+1", E1: "=A1*2" });
const is = (formula, expected) => { sheet.cells.Z9 = { value: "=" + formula }; assert.strictEqual(display("Z9"), expected, formula); };
is("A1+A2*2", "50"); is("(A1+A2)*2", "60"); is("2^3^1", "8"); is("-A1+1", "-9"); is("10/4", "2.5"); is("0.1+0.2", "0.3");
is("1/0", "#DIV/0!"); is("A3+1", "#VALUE!"); is("NOPE(1)", "#NAME?"); is("A201", "#REF!"); is("1+", "#ERROR"); is("C1", "#CIRC!");
is("SUM(A1:A3,5)", "35"); is("AVERAGE(A1:A3)", "15"); is("COUNT(A1:A3)", "2"); is("COUNTA(A1:A3)", "3"); is("MAX(A1:B3)", "300"); is("sum(a1:a2)", "30");
is('IF(A1>5,"大","小")', "大"); is('IF(A1<>10,1,2)', "2"); is('IF(FALSE,1/0,7)', "7"); is('IFERROR(1/0,"x")', "x"); is("AND(A1=10,A2=20)", "TRUE"); is("NOT(OR(FALSE,0))", "TRUE");
is("ROUND(2.345,2)", "2.35"); is("ROUND(-2.5,0)", "-3"); is("ROUNDUP(1.001,2)", "1.01"); is("ROUNDDOWN(1234,-2)", "1200"); is("INT(-1.5)", "-2"); is("MOD(-7,3)", "2"); is("ABS(-3)", "3");
is('SUMIF(A1:A2,">15",B1:B2)', "200"); is('COUNTIF(A1:A3,"りんご")', "1"); is('SUMIF(A1:A3,"<>10",B1:B3)', "500");
is("VLOOKUP(20,A1:B3,2,FALSE)", "200"); is('VLOOKUP("りんご",A1:B3,2,FALSE)', "300"); is("VLOOKUP(15,A1:B2,2)", "100"); is("VLOOKUP(5,A1:B2,2,FALSE)", "#N/A");
is('"a""b"&A1', 'a"b10'); is('LEN("あいう")', "3"); is('LEFT("abc",2)&RIGHT("abc",0)', "ab"); is('MID("abcdef",2,3)', "bcd"); is('UPPER("a")&LOWER("B")', "Ab");
is("$A$1+A$2", "30"); is("E1+1", "21"); is("D1", "=1+1");
put({ A1: "=" + "(".repeat(5000) + "1" + ")".repeat(5000) }); assert.strictEqual(display("A1"), "#ERROR");
assert.strictEqual(shiftReferences('=SUM(A1:A5)+B3&"A3"', 0, 1, 1), '=SUM(A1:A6)+B4&"A3"');
assert.strictEqual(shiftReferences("=SUM(A1:A5)", 0, 0, -1), "=SUM(A1:A4)");
assert.strictEqual(shiftReferences("=SUM(A1:A5)", 0, 4, -1), "=SUM(A1:A4)");
assert.strictEqual(shiftReferences("=SUM(A2:A3)", 0, 1, -2), "=SUM(#REF!)");
assert.strictEqual(shiftReferences("=$B$2+C1", 1, 1, -1), "=#REF!+B1");
assert.strictEqual(shiftReferences("=B2", 1, 0, 1), "=C2");
const down = (r, c, fixedRow) => [fixedRow ? r : r + 2, c];
assert.strictEqual(rewrite("=A1+A$1+$B2", down), "=A3+A$1+$B4");
assert.strictEqual(rewrite("plain A1", down), "plain A1");
for (const [v, k, e] of [["1234.5", "integer", "1235"], ["2", "decimal", "2.00"], ["1234567.5", "comma", "1,234,567.5"], ["-1234.4", "yen", "-¥1,234"], ["-0.2", "yen", "¥0"], ["0.155", "percent", "15.5%"], ["abc", "yen", "abc"], ["", "comma", ""], ["#DIV/0!", "integer", "#DIV/0!"]]) assert.strictEqual(formatValue(v, k), e, v + " " + k);
put({ A1: "品目", B1: "金額", A2: "Apple", B2: "100", A3: "banana", B3: "=B2*3", A4: "apple pie", B4: "50", A6: "外" });
assert.deepStrictEqual([...filteredRows(0, { 0: "apple" })], [2]);
assert.deepStrictEqual([...filteredRows(0, { 1: ">=100" })], [3]);
assert.deepStrictEqual([...filteredRows(0, { 0: "apple", 1: ">60" })], [2, 3]);
assert.deepStrictEqual([...filteredRows(0, { 0: "<>banana" })], [2]);
assert.deepStrictEqual([...filteredRows(0, {})], []);
const rules = [{ range: "B1:B4", when: ">=100" }, { range: "A2:A2", when: "app" }, { range: "A1:B9", when: "<>0" }];
assert.deepStrictEqual(highlights("B3", rules).map((r) => r.when), [">=100", "<>0"]);
assert.deepStrictEqual(highlights("A2", rules).map((r) => r.when), ["app", "<>0"]);
assert.strictEqual(highlights("B4", rules).length, 1);
assert.strictEqual(highlights("A5", rules).length, 0);
put({ A9: "保守", C9: "12", G9: "保守", H9: "10000", I9: "か月", B9: '=IF(A9="","",IFERROR(VLOOKUP(A9,$G$9:$H$28,2,FALSE),""))', D9: '=IF(A9="","",IFERROR(VLOOKUP(A9,$G$9:$I$28,3,FALSE),""))', E9: '=IF(OR(A9="",B9="",C9=""),"",B9*C9)', B10: '=IF(A10="","",1)', E10: '=IF(OR(A10="",B10="",C10=""),"",B10*C10)', B22: "5", E21: "=SUM(E9:E20)", E22: "=INT(E21*B22/100)", E23: "=INT((E21-E22)*10/100)", E24: "=E21-E22+E23" });
for (const [a, e] of [["B9", "10000"], ["D9", "か月"], ["E9", "120000"], ["E10", ""], ["E21", "120000"], ["E22", "6000"], ["E24", "125400"]]) assert.strictEqual(display(a), e, a);
`, context);
const video = {};
vm.createContext(video);
vm.runInContext(fs.readFileSync(__dirname + "/../src/web/video.js", "utf8") + "\nthis.parse = parseVideoUrl;", video);
const found = (url) => { const v = video.parse(url); return v && v.provider + ":" + v.video; };
video.URL = URL;
for (const [url, expected] of [
  ["https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=1", "youtube:dQw4w9WgXcQ"], ["https://youtu.be/dQw4w9WgXcQ", "youtube:dQw4w9WgXcQ"],
  ["https://m.youtube.com/shorts/dQw4w9WgXcQ", "youtube:dQw4w9WgXcQ"], ["https://vimeo.com/76979871", "vimeo:76979871"],
  ["https://www.nicovideo.jp/watch/sm9", "niconico:sm9"], ["https://nico.ms/sm9", "niconico:sm9"],
  ["https://evil.example/watch?v=dQw4w9WgXcQ", null], ["javascript:alert(1)", null], ["https://youtube.com.evil.example/watch?v=dQw4w9WgXcQ", null],
  ["https://www.youtube.com/watch?v=short", null], ["text", null],
]) assert.strictEqual(found(url), expected, url);
console.log("formula tests passed");

const charts = {};
vm.createContext(charts);
vm.runInContext(fs.readFileSync(__dirname + "/../src/web/chart.js", "utf8") + "\nthis.data = chartData;", charts);
const got = JSON.parse(JSON.stringify(charts.data([["月", "売上", "メモ"], ["1月", "¥1,200", "a"], ["2月", "", "b"], ["3月", "-50", ""], ["", "", ""]])));
assert.deepStrictEqual(got, { labels: ["1月", "3月"], series: [{ name: "売上", values: [1200, -50] }] });
assert.strictEqual(charts.data([["a", "b"]]), null);
assert.deepStrictEqual(JSON.parse(JSON.stringify(charts.data([["5"], ["7"]]))), { labels: ["1", "2"], series: [{ name: "系列1", values: [5, 7] }] });
console.log("chart tests passed");
