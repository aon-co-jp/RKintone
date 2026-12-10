(function () {
  'use strict';
  // 配列の見本 / sample: arrays
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const a = [record.price.value * 1, record.qty.value * 1];
    a.push(a[0] * a[1]);
    const names = ['x', '', ''];
    names[2] = record.name.value.toUpperCase();
    let s = 0;
    for (let i = 0; i <= a.length - 1; i++) {
      s += a[i];
    }
    console.log('n=' + a.length);
    console.log('sum=' + s);
    record.total.value = s;
    record.tax.value = a.length;
    record.label.value = names[0] + names[1] + names[2];
    return event;
  });
})();
