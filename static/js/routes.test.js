import test from 'node:test';
import assert from 'node:assert/strict';

import { ROUTES } from './routes.js';
import { butuhJudulGrup, jumlahGrup, routeFromHash } from './ui/logic/navigation-logic.js';

test('routes.js memuat satu daftar rute yang unik', () => {
  assert.equal(ROUTES.length, 17);
  assert.equal(new Set(ROUTES.map((r) => r.id)).size, ROUTES.length);
  for (const r of ROUTES) {
    assert.equal(typeof r.render, 'function', r.id + ' harus punya render');
    assert.equal(typeof r.labelKey, 'string', r.id + ' harus punya labelKey');
  }
});

test('empat rute tampil di bottom nav', () => {
  assert.equal(ROUTES.filter((r) => r.mobile).length, 4);
});

test('bottom nav memakai fitur yang sering dipakai', () => {
  assert.deepEqual(ROUTES.filter((r) => r.mobile).map((r) => r.id),
    ['dashboard', 'vouchers-single', 'active', 'users']);
});

test('grup dengan satu item tidak membutuhkan judul lipat', () => {
  const grup = jumlahGrup(ROUTES);
  assert.equal(grup.Hotspot, 7);
  assert.equal(butuhJudulGrup(ROUTES, 'Info'), false);
  assert.equal(butuhJudulGrup(ROUTES, 'Hotspot'), true);
});

test('hash yang tidak dikenal jatuh ke dashboard', () => {
  assert.equal(routeFromHash(ROUTES, '#/binding?mac=AA'), 'binding');
  assert.equal(routeFromHash(ROUTES, '#/tidak-ada'), 'dashboard');
});

test('setiap rute punya labelKey unik dan groupKey hadir', () => {
  const keys = ROUTES.map((r) => r.labelKey);
  assert.equal(new Set(keys).size, ROUTES.length);
  const groupKeys = new Set();
  for (const r of ROUTES) {
    assert.equal(r.labelKey, 'nav.' + r.id, r.id + ' harus punya labelKey');
    if (r.group) {
      assert.equal(typeof r.groupKey, 'string', r.id + ' harus punya groupKey');
      assert.ok(r.groupKey.startsWith('group.'), r.id + ' groupKey memakai namespace group');
      groupKeys.add(r.groupKey);
    }
  }
  assert.equal(groupKeys.size, 6);
});
