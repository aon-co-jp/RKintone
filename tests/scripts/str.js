(function () {
  'use strict';
  // 文字列関数と switch の見本 / sample: string methods and switch
  kintone.events.on('app.record.create.submit', function (event) {
    const record = event.record;
    const s = record.name.value + '-' + '日本語abc';
    console.log(s.slice(0, 3));
    console.log(s.slice(-3));
    console.log(s.substring(7, 9));
    console.log(s.slice(9));
    const p = s.indexOf('本') + 1;
    console.log('p=' + p);
    let q = 0;
    if (s.includes('x')) {
      q = 1;
    }
    console.log('q=' + q);
    console.log(s.replaceAll('-', '_'));
    console.log(s.substring(0, 100));
    switch (s.charAt(0)) {
      case 'w':
        console.log('starts with w');
        break;
      default:
        console.log('other');
    }
    record.label.value = s.slice(0, 6).toUpperCase().replace('G', 'g');
    record.total.value = s.indexOf('abc') + 1;
    record.tax.value = s.slice(7).length;
    return event;
  });
})();
