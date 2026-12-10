(function () {
  'use strict';
  // break の見本 / sample: leaving loops
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    let s = '';
    let i = 0;
    for (i = 1; i <= 10; i++) {
      if (i > 3) {
        break;
      }
      s = s + i;
    }
    console.log('for=' + s + ' i=' + i);
    let n = 0;
    while (true) {
      n = n + 1;
      if (n >= 5) {
        break;
      }
    }
    console.log('do=' + n);
    record.label.value = s;
    record.total.value = n;
    record.tax.value = i;
    return event;
  });
})();
