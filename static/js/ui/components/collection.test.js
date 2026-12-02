import test from 'node:test';
import assert from 'node:assert/strict';

import { makeCollection } from './collection.js';

const data = [
  { id: 1, name: 'Batu' },
  { id: 2, name: 'Andi' },
  { id: 3, name: 'Citra' },
];

test('status koleksi mengikuti muat data dan galat', () => {
  const k = makeCollection();
  assert.equal(k.getState().status, 'idle');
  k.setStatus('loading');
  assert.equal(k.getState().status, 'loading');
  k.setRows(data);
  assert.equal(k.getState().status, 'ready');
  k.setRows([]);
  assert.equal(k.getState().status, 'empty');
  k.setError('Gagal memuat', 'Coba lagi');
  assert.equal(k.getState().status, 'error');
  assert.deepEqual(k.getState().error, { msg: 'Gagal memuat', hint: 'Coba lagi' });
});

test('setQuery dan setPerPage kembali ke halaman pertama', () => {
  const k = makeCollection({ rows: data, keys: ['name'], perPage: 2 });
  k.setPage(1);
  assert.equal(k.getState().page, 1);
  k.setQuery('batu');
  assert.equal(k.getState().page, 0);
  assert.equal(k.view().rows.length, 1);
  k.setPage(2);
  assert.equal(k.getState().page, 0);
  k.setQuery('');
  k.setPerPage(0);
  assert.equal(k.view().rows.length, 3);
});

test('toggleSort membalik arah dan subscriber menerima salinan state', () => {
  const k = makeCollection({ rows: data });
  let terakhir = null;
  const lepas = k.subscribe((snapshot, view) => { terakhir = { snapshot, view }; });
  k.toggleSort('name');
  assert.equal(k.getState().sortKey, 'name');
  assert.equal(k.getState().sortDir, 'asc');
  k.toggleSort('name');
  assert.equal(k.getState().sortDir, 'desc');
  assert.equal(terakhir.view.rows[0].name, 'Citra');
  terakhir.snapshot.rows.push({ id: 9, name: 'Dewi' });
  assert.equal(k.getState().rows.length, 3);
  lepas();
  const sebelum = k.getState();
  k.setQuery('batu');
  assert.equal(terakhir.snapshot.query, sebelum.query);
});

test('kunci halaman dibatasi oleh jumlah halaman', () => {
  const k = makeCollection({ rows: data, perPage: 2 });
  k.setPage(99);
  assert.equal(k.getState().page, 1);
  k.next();
  assert.equal(k.getState().page, 1);
  k.prev();
  assert.equal(k.getState().page, 0);
});
