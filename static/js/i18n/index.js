/* ===========================================================================
   index.js - satu pintu terjemahan untuk frontend

   Urutan fallback: locale aktif, Indonesia, lalu key itu sendiri.
   =========================================================================== */

import { id } from './id.js';
import { en } from './en.js';
import { lookup, normalizeLocale, pluralKey } from '../ui/logic/i18n-logic.js';

export const CATALOGS = { id, en };

let active = 'id';

export function setLocale(value) {
  active = normalizeLocale(value) || 'id';
  return active;
}

export function getLocale() {
  return active;
}

export function hasKey(key) {
  return Object.hasOwn(CATALOGS[active] || {}, key);
}

export function t(key, params = {}) {
  return lookup(CATALOGS, active, key, params);
}

export function tCount(key, n, params = {}) {
  return t(pluralKey(key, n), { ...params, n });
}
