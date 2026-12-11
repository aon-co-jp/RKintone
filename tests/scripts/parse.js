(function () {
  'use strict';
  // Math.round・parseInt・parseFloat の見本 / sample
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    console.log(Math.round(2.5) + ' ' + Math.round(-2.5) + ' ' + Math.round(2.4));
    console.log(parseInt('12px') + ' ' + parseInt('  -7.9') + ' ' + parseInt('abc') + ' ' + parseInt('08', 10));
    console.log(parseFloat('3.14abc') + ' ' + parseFloat('.5e1x') + ' ' + parseFloat('-Infinity'));
    console.log(-7 % 3);
    record.total.value = parseInt(record.price.value + '円') + 1;
    record.tax.value = 0;
    return event;
  });
})();
