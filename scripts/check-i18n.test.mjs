import assert from 'node:assert/strict';
import test from 'node:test';

import {
  BATCH_TARGETS,
  compareCatalogs,
  duplicatesInSource,
  longLiteralsIn,
  placeholdersOf,
} from './check-i18n.mjs';

test('placeholder diekstrak dan diurutkan', () => {
  assert.deepEqual(placeholdersOf('Halo {nama}, {jumlah} voucher'), ['jumlah', 'nama']);
  assert.deepEqual(placeholdersOf('tanpa variabel'), []);
});

test('katalog yang sama lolos', () => {
  const id = { 'voucher.create': 'Buat {jumlah} voucher' };
  const en = { 'voucher.create': 'Create {jumlah} vouchers' };
  assert.deepEqual(compareCatalogs(id, en), []);
});

test('key yang hanya ada di satu katalog dilaporkan', () => {
  const id = { 'nav.home': 'Beranda', 'nav.users': 'Pengguna' };
  const en = { 'nav.home': 'Home', 'nav.routers': 'Routers' };
  const problems = compareCatalogs(id, en);
  assert.ok(problems.some((p) => p.includes('nav.users')));
  assert.ok(problems.some((p) => p.includes('nav.routers')));
});

test('placeholder yang berbeda dilaporkan', () => {
  const id = { 'voucher.count': 'Buat {jumlah}' };
  const en = { 'voucher.count': 'Create {count}' };
  const problems = compareCatalogs(id, en);
  assert.equal(problems.length, 1);
  assert.match(problems[0], /placeholder beda/);
});

test('key ganda di sumber terdeteksi sekali per key', () => {
  const sumber = [
    "  'nav.home': 'Beranda',",
    "  'nav.users': 'Pengguna',",
    "  'nav.home': 'Beranda lagi',",
  ].join('\n');
  assert.deepEqual(duplicatesInSource(sumber), ['nav.home']);
  assert.deepEqual(duplicatesInSource('  "a": "satu",\n  "a": "dua",'), ['a']);
});

test('duplikat yang dikecualikan tidak dilaporkan', () => {
  const sumber = "  'a': 'satu',\n  'a': 'dua',\n  'b': 'tiga',";
  assert.deepEqual(duplicatesInSource(sumber, { a: 'alasan teknis' }), []);
  assert.deepEqual(duplicatesInSource(sumber), ['a']);
});

test('sumber tanpa duplikat lolos', () => {
  const sumber = "  'lang.code.id': 'ID',\n  'lang.code.en': 'EN',";
  assert.deepEqual(duplicatesInSource(sumber), []);
});

test('literal UI panjang ditemukan beserta barisnya', () => {
  const sumber = "const a = 1;\nconst b = 'Simpan perubahan';\nconst c = 'Muat ulang';";
  assert.deepEqual(longLiteralsIn(sumber), [
    { value: 'Simpan perubahan', line: 2 },
    { value: 'Muat ulang', line: 3 },
  ]);
});

test('literal teknis dan yang dikecualikan tidak dilaporkan', () => {
  const sumber = [
    "const kelas = 'btn ghost';",
    "const arah = 'M12 3.4v10.8';",
    "const teks = 'Ganti tema';",
  ].join('\n');
  assert.deepEqual(longLiteralsIn(sumber, ['Ganti tema']), []);
  assert.deepEqual(longLiteralsIn(sumber), [{ value: 'Ganti tema', line: 3 }]);
});

test('komentar tidak dihitung sebagai literal UI', () => {
  const sumber = "// 'Teks lama di komentar'\nconst a = 'Coba lagi';";
  assert.deepEqual(longLiteralsIn(sumber), [{ value: 'Coba lagi', line: 2 }]);
});

test('empat batch memiliki target tanpa duplikat lintas batch', () => {
  assert.deepEqual(Object.keys(BATCH_TARGETS).sort(), ['1', '2', '3', '4']);
  const semua = Object.values(BATCH_TARGETS).flat();
  assert.equal(new Set(semua).size, semua.length);
  assert.ok(BATCH_TARGETS[1].includes('static/index.html'));
  assert.ok(BATCH_TARGETS[4].includes('static/js/ui/zhaamon-setup.js'));
});
