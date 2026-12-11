(function () {
  'use strict';
  // toFixed と toLocaleString の見本 / sample: toFixed and toLocaleString
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const price = Number(record.price.value);
    const qty = Number(record.qty.value);
    console.log((price / 7).toFixed(2));
    console.log((2.5).toFixed(0));
    console.log((-1.5).toFixed(0));
    console.log((1.005).toFixed(2));
    console.log((1234567.891).toLocaleString());
    console.log((1000).toLocaleString());
    console.log((0.12345).toLocaleString());
    console.log((-9876.5).toLocaleString());
    record.label.value = (price * qty).toLocaleString() + '円';
    record.total.value = (price * 1.1).toFixed(0);
    record.tax.value = 0;
    return event;
  });
})();
