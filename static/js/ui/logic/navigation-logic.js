/* ===========================================================================
   navigation-logic.js - turunan menu dan rute tanpa DOM

   Satu array rute dipakai untuk sidebar, bottom nav, dan sheet daftar menu.
   =========================================================================== */

export function routeById(routes, id) {
  return (routes || []).find((r) => r.id === id) || null;
}

export function jumlahGrup(routes) {
  const hasil = {};
  for (const r of routes || []) {
    if (r.group) hasil[r.group] = (hasil[r.group] || 0) + 1;
  }
  return hasil;
}

/** Grup satu item jadi item biasa, supaya sidebar tidak punya judul kosong. */
export function butuhJudulGrup(routes, group) {
  return Boolean(group) && (jumlahGrup(routes)[group] || 0) > 1;
}

export function labelPendek(route) {
  return route.short || route.label || route.id;
}

/** Route label from the catalog when available, otherwise the legacy text. */
export function labelOf(route, t) {
  if (route && route.labelKey && typeof t === 'function') return t(route.labelKey);
  return (route && (route.label || route.id)) || '';
}

/** Short label from the catalog, then the legacy short text, then the label. */
export function shortOf(route, t) {
  if (route && route.shortKey && typeof t === 'function') return t(route.shortKey);
  if (route && route.short) return route.short;
  return labelOf(route, t);
}

/** Group title from the catalog, then the internal group id. */
export function groupOf(route, t) {
  if (route && route.groupKey && typeof t === 'function') return t(route.groupKey);
  return (route && route.group) || '';
}

export function routeFromHash(routes, hash) {
  const teks = String(hash || '').replace(/^#\/?/, '').split('?', 1)[0];
  return routeById(routes, teks) ? teks : 'dashboard';
}

export function routeQuery(hash) {
  const teks = String(hash || '');
  const index = teks.indexOf('?');
  return new URLSearchParams(index < 0 ? '' : teks.slice(index + 1));
}
