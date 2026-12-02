import test from 'node:test';
import assert from 'node:assert/strict';

import {
  alamatIpValid,
  durasiDetik,
  durasiTeks,
  idForField,
  macValid,
  rapikanLebar,
  ratePasangan,
  rateTeks,
  validasiField,
  validasiForm,
} from './field-logic.js';

test('rapikanLebar tidak memaksa field ganjil melebar', () => {
  const hasil = rapikanLebar([{ name: 'a' }, { name: 'b' }, { name: 'c' }]);
  assert.deepEqual(hasil.map((f) => Boolean(f.wide)), [false, false, false]);
  assert.equal(hasil[0].name, 'a');
});

test('rapikanLebar menjaga section dan field wide', () => {
  const hasil = rapikanLebar([
    { name: 'a' },
    { section: 'Grup' },
    { name: 'b' },
    { name: 'c', wide: true },
    { name: 'd' },
  ]);
  assert.equal(Boolean(hasil[0].wide), false);
  assert.equal(hasil[1].section, 'Grup');
  assert.equal(hasil[3].wide, true);
  assert.equal(Boolean(hasil[4].wide), false);
});

test('rapikanLebar memberi baris penuh pada kontrol durasi dan laju', () => {
  const hasil = rapikanLebar([
    { name: 'a', type: 'duration' },
    { name: 'b', type: 'rate' },
    { name: 'c' },
  ]);
  assert.deepEqual(hasil.map((f) => Boolean(f.wide)), [true, true, false]);
});

test('id field stabil untuk label dan input', () => {
  assert.equal(idForField({ name: 'limit-uptime' }), 'field-limit-uptime');
  assert.equal(idForField({ id: 'khusus', name: 'x' }), 'khusus');
});

test('validasi wajib isi, rentang, IP, dan MAC', () => {
  assert.match(validasiField({ label: 'Nama', required: true }, ''), /wajib diisi/);
  assert.equal(validasiField({ required: true }, 'isi'), null);
  assert.match(validasiField({ label: 'Jumlah', min: 2 }, '1'), /minimal 2/);
  assert.match(validasiField({ label: 'Jumlah', max: 4 }, '5'), /maksimal 4/);
  assert.match(validasiField({ label: 'Jumlah', min: 1 }, 'x'), /angka/);
  assert.equal(validasiField({ type: 'ip' }, '10.10.10.1'), null);
  assert.match(validasiField({ label: 'IP', type: 'ip' }, '999.1.1.1'), /valid/);
  assert.equal(validasiField({ type: 'mac' }, '6C-2F-80-68-01-14'), null);
  assert.match(validasiField({ label: 'MAC', type: 'mac' }, 'abcd'), /valid/);
});

test('durasi RouterOS dibaca dan ditulis ulang tanpa teks manual', () => {
  assert.equal(durasiDetik('6h'), 21600);
  assert.equal(durasiDetik('2h30m'), 9000);
  assert.equal(durasiDetik('1d02:03:04'), 93784);
  assert.equal(durasiDetik('1w2d3h4m5s'), 788645);
  assert.equal(durasiDetik('1h2d'), null);
  assert.equal(durasiTeks('6h'), '6h');
  assert.equal(durasiTeks('2h30m'), '2h30m');
  assert.equal(durasiTeks('1d02:03:04'), '1d2h3m4s');
});

test('pasangan laju dibaca dan ditulis sebagai upload/download', () => {
  assert.deepEqual(ratePasangan('10M/2M'), {
    up: { amount: 10, unit: 'M' },
    down: { amount: 2, unit: 'M' },
  });
  assert.equal(rateTeks({ amount: 2, unit: 'M' }, { amount: 10, unit: 'M' }), '2M/10M');
  assert.equal(rateTeks({ amount: 10, unit: 'M' }, null), '');
  assert.equal(ratePasangan('10M'), null);
});

test('validasi menerima durasi dan laju dari komponen', () => {
  assert.equal(validasiField({ type: 'duration' }, '6h'), null);
  assert.match(validasiField({ label: 'Durasi', type: 'duration' }, '6x'), /durasi/);
  assert.equal(validasiField({ type: 'rate' }, '2M/10M'), null);
  assert.match(validasiField({ label: 'Laju', type: 'rate' }, '10M'), /laju/);
});

test('pemeriksa alamat menerima IPv6 ringkas', () => {
  assert.equal(alamatIpValid('192.0.2.1'), true);
  assert.equal(alamatIpValid('2001:db8::1'), true);
  assert.equal(alamatIpValid('nama-host'), false);
  assert.equal(macValid('6c:2f:80:68:01:14'), true);
  assert.equal(macValid('00:00:00:00:00:00'), true);
});

test('validasiForm mengumpulkan kesalahan per nama field', () => {
  const fields = [{ name: 'a', required: true }, { name: 'b', min: 3 }, { section: 'Grup' }];
  const hasil = validasiForm(fields, { a: '', b: '1' });
  assert.deepEqual(Object.keys(hasil).sort(), ['a', 'b']);
  assert.equal(hasil.c, undefined);
});
