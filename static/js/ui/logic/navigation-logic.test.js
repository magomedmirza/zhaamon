import test from 'node:test';
import assert from 'node:assert/strict';

import {
  butuhJudulGrup,
  jumlahGrup,
  labelPendek,
  routeById,
  routeFromHash,
  routeQuery,
} from './navigation-logic.js';

const rute = [
  { id: 'dashboard', label: 'Dashboard', short: 'Beranda' },
  { id: 'users', label: 'Pengguna', group: 'Hotspot', mobile: true },
  { id: 'binding', label: 'IP Binding', group: 'Hotspot' },
  { id: 'about', label: 'Tentang', group: 'Info' },
];

test('routeById dan routeFromHash memakai satu daftar rute', () => {
  assert.equal(routeById(rute, 'users').label, 'Pengguna');
  assert.equal(routeById(rute, 'tidak-ada'), null);
  assert.equal(routeFromHash(rute, '#/binding?mac=AA'), 'binding');
  assert.equal(routeFromHash(rute, '#/tidak-ada'), 'dashboard');
  assert.equal(routeFromHash(rute, ''), 'dashboard');
});

test('query hash dibaca tanpa bantuan DOM', () => {
  assert.equal(routeQuery('#/binding?mac=AA%3ABB').get('mac'), 'AA:BB');
  assert.equal(routeQuery('#/binding').get('mac'), null);
});

test('grup satu item tampil sebagai item biasa', () => {
  assert.deepEqual(jumlahGrup(rute), { Hotspot: 2, Info: 1 });
  assert.equal(butuhJudulGrup(rute, 'Hotspot'), true);
  assert.equal(butuhJudulGrup(rute, 'Info'), false);
  assert.equal(butuhJudulGrup(rute, null), false);
});

test('label pendek memakai short bila ada', () => {
  assert.equal(labelPendek(rute[0]), 'Beranda');
  assert.equal(labelPendek(rute[1]), 'Pengguna');
});
