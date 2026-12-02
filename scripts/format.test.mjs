import test from 'node:test';
import assert from 'node:assert/strict';

import {
  jamTanggal,
  memoriHuman,
  rupiah,
  tanggalHari,
  waktuLengkap,
} from '../static/js/format.js';

test('waktu RouterOS dan ISO jadi satu format tanggal lengkap', () => {
  assert.equal(waktuLengkap('nov/30/2026', '02:14:17'), '30 Nov 2026 02:14:17');
  assert.equal(waktuLengkap('oct/27/2026', '10:42:18'), '27 Okt 2026 10:42:18');
  assert.equal(waktuLengkap('2026-11-30', '02:14:17'), '30 Nov 2026 02:14:17');
  assert.equal(waktuLengkap('2026-11-30 02:14:17'), '30 Nov 2026 02:14:17');
  assert.equal(waktuLengkap('11/30/2026', '02:14:17'), '30 Nov 2026 02:14:17');
});

test('waktu tanpa tanggal tetap memakai format jam yang sama', () => {
  assert.equal(waktuLengkap('', '10:42:18'), '10:42:18');
  assert.equal(waktuLengkap('-', '-'), '-');
  assert.equal(waktuLengkap('nov/30/2026', ''), '30 Nov 2026');
});

test('masa berlaku voucher memakai detik seperti tanggal lengkap lain', () => {
  const epoch = Math.floor(new Date(2026, 10, 21, 14, 47, 9).getTime() / 1000);
  assert.equal(jamTanggal(epoch), '21 Nov 2026 14:47:09');
  assert.equal(jamTanggal(null), '-');
});

test('memori RouterOS diubah ke satuan biner yang jelas', () => {
  assert.equal(memoriHuman('42713088'), '41 MiB');
  assert.equal(memoriHuman('256.0MiB'), '256 MiB');
  assert.equal(memoriHuman('512.0MiB'), '512 MiB');
  assert.equal(memoriHuman('1073741824'), '1 GiB');
  assert.equal(memoriHuman('4 GB'), '4 GiB');
  assert.equal(memoriHuman('-'), '-');
});

test('nama berkas tetap memakai tanggal ISO', () => {
  assert.match(tanggalHari(), /^\d{4}-\d{2}-\d{2}$/);
});

test('rupiah memakai locale yang diminta tanpa desimal', () => {
  const format = (tag) => new Intl.NumberFormat(tag, {
    style: 'currency', currency: 'IDR', maximumFractionDigits: 0,
  }).format(12500);
  const id = format('id-ID');
  const en = format('en-US');
  assert.equal(rupiah(12500, 'id'), id);
  assert.equal(rupiah(12500, 'en'), en);
  assert.notEqual(id, en);
  assert.equal(rupiah(12500), id);
  assert.equal(rupiah('', 'en'), 'Rp0');
});

test('waktuLengkap memakai nama bulan sesuai locale', () => {
  assert.equal(waktuLengkap('nov/30/2026', '02:14:17', 'id'), '30 Nov 2026 02:14:17');
  assert.equal(waktuLengkap('nov/30/2026', '02:14:17', 'en'), '30 Nov 2026 02:14:17');
  assert.equal(waktuLengkap('oct/27/2026', '10:42:18', 'id'), '27 Okt 2026 10:42:18');
  assert.equal(waktuLengkap('oct/27/2026', '10:42:18', 'en'), '27 Oct 2026 10:42:18');
  assert.equal(waktuLengkap('may/04/2026', '10:42:18', 'id'), '04 Mei 2026 10:42:18');
  assert.equal(waktuLengkap('may/04/2026', '10:42:18', 'en'), '04 May 2026 10:42:18');
  assert.equal(waktuLengkap('aug/04/2026', '10:42:18', 'id'), '04 Agu 2026 10:42:18');
  assert.equal(waktuLengkap('aug/04/2026', '10:42:18', 'en'), '04 Aug 2026 10:42:18');
});

test('jamTanggal memakai nama bulan sesuai locale', () => {
  const okt = Math.floor(new Date(2026, 9, 27, 10, 42, 18).getTime() / 1000);
  assert.equal(jamTanggal(okt, 'id'), '27 Okt 2026 10:42:18');
  assert.equal(jamTanggal(okt, 'en'), '27 Oct 2026 10:42:18');
  const mei = Math.floor(new Date(2026, 4, 4, 1, 2, 3).getTime() / 1000);
  assert.equal(jamTanggal(mei, 'id'), '04 Mei 2026 01:02:03');
  assert.equal(jamTanggal(mei, 'en'), '04 May 2026 01:02:03');
});
