/* ===========================================================================
   collection-logic.js - filter, sort, dan halaman tanpa DOM

   Dipakai bersama oleh tabel dan kartu supaya perilaku pencarian, urutan,
   dan pagination tidak ditulis dua kali. Semua fungsi di sini murni.
   =========================================================================== */

export const HALAMAN_OPSI = [25, 50, 100, 0];

export function teksAman(nilai) {
  return nilai === null || nilai === undefined ? '' : String(nilai);
}

/** Pencarian memakai aturan yang sama di tabel dan kartu. */
export function filterRows(rows, query, keys) {
  const daftar = Array.isArray(rows) ? rows : [];
  const q = teksAman(query).trim().toLowerCase();
  if (!q || !Array.isArray(keys) || !keys.length) return daftar.slice();
  return daftar.filter((row) => keys.some((key) =>
    teksAman(row && row[key]).toLowerCase().includes(q)));
}

export function resolveColumn(columns, key) {
  return (Array.isArray(columns) ? columns : []).find((c) => c.key === key) || { key };
}

export function sortValue(row, column) {
  if (column && typeof column.sortValue === 'function') return column.sortValue(row);
  if (column) return row ? row[column.key] : undefined;
  return row;
}

export function compareRows(a, b, column, dir) {
  if (!column) return 0;
  let x = sortValue(a, column);
  let y = sortValue(b, column);
  if (column.num) {
    x = Number(x) || 0;
    y = Number(y) || 0;
    return dir === 'desc' ? y - x : x - y;
  }
  x = teksAman(x).toLowerCase();
  y = teksAman(y).toLowerCase();
  const hasil = x.localeCompare(y, 'id');
  return dir === 'desc' ? -hasil : hasil;
}

export function sortRows(rows, columns, key, dir) {
  if (!key) return (Array.isArray(rows) ? rows : []).slice();
  const column = resolveColumn(columns, key);
  return (Array.isArray(rows) ? rows : []).slice()
    .sort((a, b) => compareRows(a, b, column, dir));
}

export function clampPage(page, pages) {
  const p = Math.max(0, Number(page) || 0);
  const n = Math.max(1, Number(pages) || 1);
  return Math.min(p, n - 1);
}

/** perPage = 0 berarti semua baris. Halaman selalu 0-based di state. */
export function paginate(rows, page, perPage) {
  const daftar = Array.isArray(rows) ? rows : [];
  const total = daftar.length;
  const per = Number(perPage) || 0;
  const pages = per > 0 ? Math.max(1, Math.ceil(total / per)) : 1;
  const hal = clampPage(page, pages);
  const start = per > 0 ? hal * per : 0;
  const visible = per > 0 ? daftar.slice(start, start + per) : daftar.slice();
  return {
    rows: visible,
    visible,
    filtered: daftar,
    total,
    pages,
    page: hal,
    perPage: per,
    start,
    from: start + 1,
    to: start + visible.length,
  };
}

export function viewRows({ rows, query, keys, columns, sortKey, sortDir, page, perPage }) {
  const tersaring = filterRows(rows, query, keys);
  const terurut = sortRows(tersaring, columns, sortKey, sortDir);
  return paginate(terurut, page, perPage);
}

export function pageLabel(view) {
  if (!view || !view.total) return '0 data';
  if (!view.perPage || view.pages === 1) return view.total + ' data';
  return `${view.from}-${view.to} dari ${view.total} data`;
}

export function pagePosition(view) {
  if (!view) return '1 / 1';
  return `${view.page + 1} / ${view.pages}`;
}

export function nextSort(currentKey, currentDir, chosenKey) {
  if (currentKey === chosenKey) {
    return { key: chosenKey, dir: currentDir === 'asc' ? 'desc' : 'asc' };
  }
  return { key: chosenKey, dir: 'asc' };
}
