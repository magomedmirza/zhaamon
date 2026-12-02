import test from 'node:test';
import assert from 'node:assert/strict';

import {
  clampPage,
  filterRows,
  nextSort,
  pageLabel,
  pagePosition,
  paginate,
  sortRows,
  viewRows,
} from './collection-logic.js';

const data = [
  { id: 1, name: 'Batu', count: 10 },
  { id: 2, name: 'Andi', count: 2 },
  { id: 3, name: 'Citra', count: 31 },
];

test('filter memakai huruf kecil dan menangani nilai kosong', () => {
  assert.equal(filterRows(data, '  ANDI ', ['name']).length, 1);
  assert.equal(filterRows(data, 'z', ['name']).length, 0);
  assert.equal(filterRows(data, '1', ['missing']).length, 0);
  assert.equal(filterRows(data, '', ['name']).length, 3);
});

test('sort naik dan turun bekerja untuk teks dan angka', () => {
  assert.deepEqual(sortRows(data, [], 'name', 'asc').map((r) => r.name), ['Andi', 'Batu', 'Citra']);
  assert.deepEqual(sortRows(data, [], 'name', 'desc').map((r) => r.name), ['Citra', 'Batu', 'Andi']);
  const cols = [{ key: 'count', num: true }];
  assert.deepEqual(sortRows(data, cols, 'count', 'asc').map((r) => r.count), [2, 10, 31]);
  assert.deepEqual(sortRows(data, cols, 'count', 'desc').map((r) => r.count), [31, 10, 2]);
});

test('sortValue dipakai bila kolom menyediakannya', () => {
  const cols = [{ key: 'name', sortValue: (r) => r.name.toLowerCase() }];
  assert.deepEqual(sortRows(data, cols, 'name', 'asc').map((r) => r.id), [2, 1, 3]);
});

test('perPage = 0 menampilkan semua baris', () => {
  const view = paginate(data, 0, 0);
  assert.equal(view.total, 3);
  assert.equal(view.pages, 1);
  assert.equal(view.rows.length, 3);
  assert.equal(pageLabel(view), '3 data');
  assert.equal(pagePosition(view), '1 / 1');
});

test('halaman terakhir menyusut bila data berkurang', () => {
  const sebelum = paginate(data, 1, 2);
  assert.equal(sebelum.page, 1);
  assert.equal(sebelum.rows.length, 1);
  const sesudah = paginate(data.slice(0, 2), 1, 2);
  assert.equal(sesudah.page, 0);
  assert.equal(sesudah.rows.length, 2);
  const dikunci = clampPage(9, sesudah.pages);
  assert.equal(dikunci, 0);
});

test('viewRows menggabungkan filter, sort, dan halaman', () => {
  const view = viewRows({
    rows: data,
    query: '',
    keys: ['name'],
    columns: [],
    sortKey: 'name',
    sortDir: 'desc',
    page: 0,
    perPage: 2,
  });
  assert.deepEqual(view.rows.map((r) => r.name), ['Citra', 'Batu']);
  assert.equal(view.filtered.length, 3);
  assert.equal(view.pages, 2);
  assert.equal(pageLabel(view), '1-2 dari 3 data');
});

test('nextSort membalik arah hanya pada kolom yang sama', () => {
  assert.deepEqual(nextSort('name', 'asc', 'name'), { key: 'name', dir: 'desc' });
  assert.deepEqual(nextSort('name', 'desc', 'count'), { key: 'count', dir: 'asc' });
});

test('data kosong tidak menghasilkan halaman negatif', () => {
  const view = paginate([], 4, 25);
  assert.equal(view.page, 0);
  assert.equal(view.total, 0);
  assert.equal(pageLabel(view), '0 data');
});
