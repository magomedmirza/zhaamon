import test from 'node:test';
import assert from 'node:assert/strict';

import {
  interpolate,
  localeFromNavigator,
  lookup,
  normalizeLocale,
  pluralKey,
  resolveLocale,
} from './i18n-logic.js';

test('normalizeLocale membaca awalan id dan en', () => {
  assert.equal(normalizeLocale('id'), 'id');
  assert.equal(normalizeLocale('id-ID'), 'id');
  assert.equal(normalizeLocale('en-US'), 'en');
  assert.equal(normalizeLocale('EN'), 'en');
  assert.equal(normalizeLocale('fr-FR'), null);
  assert.equal(normalizeLocale(''), null);
  assert.equal(normalizeLocale(null), null);
});

test('localeFromNavigator jatuh ke en', () => {
  assert.equal(localeFromNavigator('id-ID'), 'id');
  assert.equal(localeFromNavigator('en-GB'), 'en');
  assert.equal(localeFromNavigator('fr-FR'), 'en');
  assert.equal(localeFromNavigator(undefined), 'en');
});

test('resolveLocale mengutamakan nilai tersimpan', () => {
  assert.equal(resolveLocale('id-ID', 'en-US'), 'id');
  assert.equal(resolveLocale('fr-FR', 'id-ID'), 'id');
  assert.equal(resolveLocale(null, 'en-US'), 'en');
  assert.equal(resolveLocale(undefined, 'fr-FR'), 'en');
});

test('interpolate mengganti placeholder yang tersedia saja', () => {
  assert.equal(
    interpolate('Halo {nama}, {jumlah}', { nama: 'Dewi', jumlah: 2 }),
    'Halo Dewi, 2',
  );
  assert.equal(interpolate('Halo {nama}, {jumlah}', { nama: 'Dewi' }), 'Halo Dewi, {jumlah}');
  assert.equal(interpolate('Halo {nama}', {}), 'Halo {nama}');
  assert.equal(interpolate('Tanpa variabel'), 'Tanpa variabel');
  assert.equal(interpolate('Nilai {n}', { n: 0 }), 'Nilai 0');
});

test('pluralKey memilih one hanya untuk satu', () => {
  assert.equal(pluralKey('voucher.count', 1), 'voucher.count.one');
  assert.equal(pluralKey('voucher.count', 0), 'voucher.count.other');
  assert.equal(pluralKey('voucher.count', 2), 'voucher.count.other');
  assert.equal(pluralKey('voucher.count', '1'), 'voucher.count.other');
});

test('lookup memakai locale aktif, lalu id, lalu key', () => {
  const katalog = {
    id: { 'ada.di.id': 'Nilai ID' },
    en: { 'dua.bahasa': 'Both languages' },
  };
  assert.equal(lookup(katalog, 'en', 'dua.bahasa'), 'Both languages');
  assert.equal(lookup(katalog, 'en', 'ada.di.id'), 'Nilai ID');
  assert.equal(lookup(katalog, 'en', 'tidak.ada'), 'tidak.ada');
  assert.equal(lookup(katalog, 'en', 'sapa', { nama: 'Ari' }), 'sapa');
  assert.equal(lookup(katalog, 'id', 'ada.di.id'), 'Nilai ID');
});
