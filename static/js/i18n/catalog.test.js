import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { id } from './id.js';
import { en } from './en.js';
import {
  compareCatalogs,
  duplicatesInSource,
  placeholdersOf,
} from '../../../scripts/check-i18n.mjs';

const sumberId = readFileSync(new URL('./id.js', import.meta.url), 'utf8');
const sumberEn = readFileSync(new URL('./en.js', import.meta.url), 'utf8');

test('key id dan en sama', () => {
  assert.deepEqual(Object.keys(id).sort(), Object.keys(en).sort());
  assert.deepEqual(compareCatalogs(id, en), []);
});

test('placeholder tiap key sama di kedua katalog', () => {
  for (const key of Object.keys(id)) {
    assert.deepEqual(placeholdersOf(id[key]), placeholdersOf(en[key]), key);
  }
});

test('tidak ada key ganda di sumber id.js dan en.js', () => {
  assert.deepEqual(duplicatesInSource(sumberId), []);
  assert.deepEqual(duplicatesInSource(sumberEn), []);
});
