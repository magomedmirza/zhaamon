/* format.test.js - tanggal lengkap UI, termasuk waktu log hotspot. */

import test from 'node:test';
import assert from 'node:assert/strict';
import { setLocale } from './i18n/index.js';
import { waktuLengkap, rateHuman, limitPasangan } from './format.js';

test('waktuLengkap memakai format Dashboard untuk waktu log', () => {
  setLocale('id');
  assert.equal(waktuLengkap('nov/30/2026', '04:11:26'), '30 Nov 2026 04:11:26');
  setLocale('en');
  assert.equal(waktuLengkap('nov/30/2026', '04:11:26'), '30 Nov 2026 04:11:26');
  setLocale('id');
});

test('waktu tanpa tanggal tetap tampil apa adanya', () => {
  setLocale('id');
  assert.equal(waktuLengkap('', '10:42:18'), '10:42:18');
  assert.equal(waktuLengkap('-', '-'), '-');
});

test('rateHuman memakai satuan laju, bukan satuan memori', () => {
  assert.equal(rateHuman('3M'), '3 Mbps');
  assert.equal(rateHuman('512k'), '512 Kbps');
  assert.equal(rateHuman('1G'), '1 Gbps');
  assert.equal(rateHuman('5000000'), '5 Mbps');
  assert.equal(rateHuman('5Mb'), '5 Mbps');
  assert.equal(rateHuman('1.5M'), '1.5 Mbps');
  assert.equal(rateHuman(''), '');
  assert.equal(rateHuman('abc'), '');
});

test('limitPasangan mengikuti urutan upload/download RouterOS', () => {
  assert.deepEqual(limitPasangan('2M/10M'), { up: '2 Mbps', down: '10 Mbps' });
  assert.deepEqual(limitPasangan('512k/1G'), { up: '512 Kbps', down: '1 Gbps' });
  assert.equal(limitPasangan('3M'), null);
  assert.equal(limitPasangan('x/y'), null);
});
