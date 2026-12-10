(function () {
  'use strict';
  // 受注の合計を計算する見本 / sample: compute an order total
  function tax(amount) {
    return Math.floor(amount * 0.1);
  }
  kintone.events.on(['app.record.create.submit', 'app.record.edit.submit'], function (event) {
    const record = event.record;
    let subtotal = record.price.value * record.qty.value;
    if (subtotal >= 10000) {
      subtotal = subtotal - 500;
      console.log('discount applied');
    } else if (subtotal === 0) {
      alert('empty order');
    } else {
      console.log('no discount');
    }
    record.tax.value = tax(subtotal);
    record['total'].value = subtotal + tax(subtotal);
    let label = '';
    for (let i = 1; i <= 3; i++) {
      label += i + ';';
    }
    record.label.value = record.name.value.toUpperCase() + '-' + label;
    console.log('total=' + record.total.value);
    return event;
  });
})();
