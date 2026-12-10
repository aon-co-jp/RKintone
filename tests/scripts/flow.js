(function () {
  'use strict';
  // try/catch の見本 / sample: try/catch
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const n = record.qty.value * 1;
    let grade = '?';
    if (n >= 1 && n <= 3) {
      grade = 'S';
    } else if (n === 4 || n === 5) {
      grade = 'M';
    } else if (n >= 9) {
      grade = 'L';
    }
    console.log('grade=' + grade);
    let msg = '';
    if (record.name.value === 'gadget') {
      msg = 'g';
    } else if (record.name.value === 'widget') {
      msg = 'w';
    }
    try {
      if (n > 5) {
        throw new Error('big');
      }
      console.log('not big');
    } catch (e) {
      console.log('after raise');
      console.log('caught ' + e.message);
    }
    const a = [0, 0];
    let code = 0;
    try {
      throw new Error('Subscript out of range');
    } catch (err) {
      code = 9;
    }
    console.log('err=' + code);
    a[1] = 2;
    console.log('err=0 a1=' + a[1]);
    record.label.value = grade + msg;
    record.tax.value = a[1];
    record.total.value = n;
    return event;
  });
})();
