import test from 'node:test';
import assert from 'node:assert/strict';

import { CATALOGS, getLocale, hasKey, setLocale, t, tCount } from './index.js';

test('locale awal id dan setLocale memakai awalan', () => {
  assert.equal(getLocale(), 'id');
  assert.equal(setLocale('en-US'), 'en');
  assert.equal(getLocale(), 'en');
  assert.equal(setLocale('fr-FR'), 'id');
  assert.equal(getLocale(), 'id');
});

test('t memakai katalog locale aktif', () => {
  setLocale('id');
  assert.equal(t('common.reload'), 'Muat ulang');
  setLocale('en');
  assert.equal(t('common.reload'), 'Reload');
  setLocale('id');
});

test('key yang hilang jatuh ke Indonesia lalu ke key', () => {
  setLocale('en');
  const kunci = 'uji.fallback';
  CATALOGS.id[kunci] = 'Fallback Indonesia';
  try {
    assert.equal(t(kunci), 'Fallback Indonesia');
  } finally {
    delete CATALOGS.id[kunci];
  }
  assert.equal(t('kunci.tidak.ada'), 'kunci.tidak.ada');
  setLocale('id');
});

test('t menginterpolasi {nama} dan membiarkan placeholder kosong', () => {
  setLocale('en');
  assert.equal(t('lang.switch_current', { nama: 'English' }), 'Change language, currently English');
  assert.equal(t('lang.switch_current'), 'Change language, currently {nama}');
  setLocale('id');
  assert.equal(t('lang.switch_current', { nama: 'Inggris' }), 'Ganti bahasa, saat ini Inggris');
});

test('tCount memakai bentuk jamak id dan en', () => {
  setLocale('id');
  assert.equal(tCount('voucher.count', 1), 'Buat 1 voucher');
  assert.equal(tCount('voucher.count', 3), 'Buat 3 voucher');
  setLocale('en');
  assert.equal(tCount('voucher.count', 1), 'Create 1 voucher');
  assert.equal(tCount('voucher.count', 3), 'Create 3 vouchers');
  assert.equal(t('voucher.partial', { ok: 1, fail: 1 }), '1 vouchers were created, 1 failed.');
  setLocale('id');
});

test('hasKey membaca katalog aktif', () => {
  setLocale('en');
  assert.equal(hasKey('common.reload'), true);
  assert.equal(hasKey('kunci.tidak.ada'), false);
  setLocale('id');
});
