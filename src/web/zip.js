"use strict";
// ファイルの保存と、ZIP(無圧縮)の作成。
function save(fileName, parts, type) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob(parts, { type }));
  link.download = fileName.replace(/[\\/:*?"<>|]/g, "_");
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

const CRC = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
function crc32(bytes) { let c = 0xffffffff; for (const b of bytes) c = CRC[(c ^ b) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function zip(entries) {
  const parts = [], central = [];
  let offset = 0;
  const record = (size, fields) => { const v = new DataView(new ArrayBuffer(size)); for (const [at, value, width] of fields) width === 2 ? v.setUint16(at, value, true) : v.setUint32(at, value, true); return new Uint8Array(v.buffer); };
  for (const [name, text] of entries) {
    const n = new TextEncoder().encode(name), d = text instanceof Uint8Array ? text : new TextEncoder().encode(text), crc = crc32(d);
    const head = record(30, [[0, 0x04034b50], [4, 20, 2], [6, 0x800, 2], [14, crc], [18, d.length], [22, d.length], [26, n.length, 2]]);
    central.push(record(46, [[0, 0x02014b50], [4, 20, 2], [6, 20, 2], [8, 0x800, 2], [16, crc], [20, d.length], [24, d.length], [28, n.length, 2], [42, offset]]), n);
    parts.push(head, n, d);
    offset += head.length + n.length + d.length;
  }
  const size = central.reduce((s, p) => s + p.length, 0);
  return [...parts, ...central, record(22, [[0, 0x06054b50], [8, entries.length, 2], [10, entries.length, 2], [12, size], [16, offset]])];
}

