(function () {
  'use strict';
  // 日付を変える関数の見本 / sample: Date setters
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const d = new Date(2026, 0, 31);
    d.setDate(d.getDate() + 1);
    console.log((d.getMonth() + 1) + '/' + d.getDate());
    d.setMonth(13);
    console.log(d.getFullYear() + '/' + (d.getMonth() + 1) + '/' + d.getDate());
    const e = new Date(2024, 1, 29);
    e.setFullYear(2025);
    console.log((e.getMonth() + 1) + '/' + e.getDate());
    const t = new Date('2026-12-11T09:05:30');
    console.log(t.getHours() + ':' + t.getMinutes() + ':' + t.getSeconds());
    record.total.value = d.getDate() + e.getDate();
    record.tax.value = 0;
    return event;
  });
})();
