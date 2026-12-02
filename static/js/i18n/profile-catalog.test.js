import test from 'node:test';
import assert from 'node:assert/strict';

import { en } from './en.js';
import { id } from './id.js';

const kunciModalProfil = [
  'profiles.action.fill_from_validity',
  'profiles.field.address_pool',
  'profiles.field.idle_timeout',
  'profiles.field.limit_uptime',
  'profiles.field.parent_queue',
  'profiles.field.quota',
  'profiles.field.quota_down',
  'profiles.field.quota_up',
  'profiles.field.rate_limit',
  'profiles.field.shared_users',
  'profiles.field.validity',
  'profiles.form.template_note',
  'profiles.hint.address_pool',
  'profiles.hint.expiry',
  'profiles.hint.validity',
  'profiles.no_rate_limit',
  'profiles.note.comment',
  'profiles.pool.empty',
  'profiles.pool.none',
  'profiles.section.account_limit',
  'profiles.toast.fill_validity_first',
];

test('katalog ID modal profil tidak menyimpan istilah Inggris', () => {
  const sisaInggris = /rate limit|shared users|address pool|idle timeout|parent queue|limit bytes|limit uptime|wall-clock|digenerate|template/i;
  for (const kunci of kunciModalProfil) {
    assert.doesNotMatch(id[kunci], sisaInggris, kunci);
  }
});

test('aksi dan toast profil memakai placeholder field yang sejajar', () => {
  assert.equal(id['profiles.action.fill_from_validity'], 'isi dari {field}');
  assert.equal(en['profiles.action.fill_from_validity'], 'fill from {field}');
  assert.equal(id['profiles.toast.fill_validity_first'], 'Isi kolom "{field}" dulu.');
  assert.equal(en['profiles.toast.fill_validity_first'], 'Fill the "{field}" field first.');
});
