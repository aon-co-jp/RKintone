// Kintone の JS を node で動かす最小の台(元のコードの結果を得るため)
// Minimal harness to run the original Kintone JS under node.
const fs = require('fs');
const [, , file, recJson] = process.argv;
const input = JSON.parse(recJson);
const handlers = [];
global.kintone = { events: { on: (names, f) => handlers.push(f) } };
global.alert = (m) => console.log(String(m));
const record = {};
for (const [k, v] of Object.entries(input)) record[k] = { value: v };
eval(fs.readFileSync(file, 'utf8'));
handlers[0]({ record });
console.log('--- record');
for (const k of Object.keys(record).sort()) {
  const v = record[k].value;
  console.log(k + '=' + (typeof v === 'number' && Number.isInteger(v) ? String(v) : String(v)));
}
