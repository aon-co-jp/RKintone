(function () {
  'use strict';
  // Math.max・min・pow・ceil の見本 / sample
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const price = Number(record.price.value);
    console.log(Math.max(3, 9, -1) + ' ' + Math.min(3, 9, -1) + ' ' + Math.max(2));
    console.log(Math.max() + ' ' + Math.min() + ' ' + Math.max(1, parseInt('x')));
    console.log(Math.pow(2, 10) + ' ' + Math.pow(2, -1) + ' ' + Math.pow(-8, 1 / 3));
    console.log(Math.ceil(1.2) + ' ' + Math.ceil(-1.2) + ' ' + Math.ceil(5));
    record.total.value = Math.ceil(price * 1.08);
    record.tax.value = Math.max(0, Math.min(price, 1000));
    return event;
  });
})();
