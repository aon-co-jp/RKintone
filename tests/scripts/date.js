(function () {
  'use strict';
  // 日付の見本 / sample: Date
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const d = new Date(2026, 0, 31);
    console.log(d.getFullYear() + '/' + (d.getMonth() + 1) + '/' + d.getDate());
    const e = new Date(2026, 1, 31);
    console.log((e.getMonth() + 1) + '-' + e.getDate());
    const f = new Date(2026, 0, 31 + 30);
    console.log('f=' + (f.getMonth() + 1) + '/' + f.getDate());
    const g = new Date('2026-12-11');
    console.log('day=' + g.getDay());
    console.log('leap=' + new Date(2024, 1, 29).getDate());
    record.label.value = '' + g.getFullYear() + (g.getMonth() + 1);
    record.total.value = new Date(2026, 11, 0).getDate();
    record.tax.value = 0;
    return event;
  });
})();
