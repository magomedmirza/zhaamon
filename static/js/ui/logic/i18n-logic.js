/* ===========================================================================
   i18n-logic.js - aturan bahasa, interpolasi, dan plural tanpa DOM

   Modul ini tidak menyimpan locale aktif. Pemanggil yang menyimpan state.
   =========================================================================== */

export function normalizeLocale(value) {
  const teks = value === null || value === undefined ? '' : String(value).toLowerCase();
  if (teks.startsWith('id')) return 'id';
  if (teks.startsWith('en')) return 'en';
  return null;
}

export function localeFromNavigator(lang) {
  return normalizeLocale(lang) || 'en';
}

export function resolveLocale(saved, lang) {
  return normalizeLocale(saved) || localeFromNavigator(lang);
}

export function interpolate(text, params = {}) {
  const teks = text === null || text === undefined ? '' : String(text);
  return teks.replace(/\{(\w+)\}/g, (match, name) => {
    if (params && Object.hasOwn(params, name)) return String(params[name]);
    return match;
  });
}

export function pluralKey(key, n) {
  return n === 1 ? `${key}.one` : `${key}.other`;
}

export function lookup(catalogs, locale, key, params = {}) {
  const aktif = catalogs ? catalogs[locale] : null;
  const cadangan = catalogs ? catalogs.id : null;
  let teks = key;
  if (aktif && Object.hasOwn(aktif, key)) teks = aktif[key];
  else if (cadangan && Object.hasOwn(cadangan, key)) teks = cadangan[key];
  return interpolate(teks, params);
}
