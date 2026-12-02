/* components/collection.js - pemilik state search, sort, dan halaman.

   Satu koleksi dipakai bersama tabel dan kartu. Semua data tampil diambil
   lewat view(), yang memanggil collection-logic.js, supaya aturan filter,
   urutan, dan pagination tidak ditulis dua kali. */

import { h, icon } from '../../dom.js';
import { t } from '../../i18n/index.js';
import {
  HALAMAN_OPSI,
  nextSort,
  pageLabel,
  pagePosition,
  teksAman,
  viewRows,
} from '../logic/collection-logic.js';

const STATUS = ['idle', 'loading', 'error', 'empty', 'ready'];

export function makeCollection({
  rows = [],
  query = '',
  keys = [],
  columns = [],
  sortKey = null,
  sortDir = 'asc',
  page = 0,
  perPage = 50,
} = {}) {
  const state = {
    rows: Array.isArray(rows) ? rows.slice() : [],
    query: teksAman(query),
    keys: Array.isArray(keys) ? keys.slice() : [],
    columns: Array.isArray(columns) ? columns.slice() : [],
    sortKey: sortKey || null,
    sortDir: sortDir === 'desc' ? 'desc' : 'asc',
    page: Math.max(0, Number(page) || 0),
    perPage: Math.max(0, Number(perPage) || 0),
    status: (Array.isArray(rows) && rows.length) ? 'ready' : 'idle',
    error: { msg: '', hint: '' },
  };
  const subscribers = new Set();

  /** Salinan state. Pemanggil tidak bisa mengubah state lewat salinan ini. */
  function getState() {
    return {
      rows: state.rows.slice(),
      query: state.query,
      keys: state.keys.slice(),
      columns: state.columns.slice(),
      sortKey: state.sortKey,
      sortDir: state.sortDir,
      page: state.page,
      perPage: state.perPage,
      status: state.status,
      error: { msg: state.error.msg, hint: state.error.hint },
    };
  }

  function view() {
    return viewRows({
      rows: state.rows,
      query: state.query,
      keys: state.keys,
      columns: state.columns,
      sortKey: state.sortKey,
      sortDir: state.sortDir,
      page: state.page,
      perPage: state.perPage,
    });
  }

  function notify() {
    const snapshot = getState();
    const current = view();
    for (const fn of Array.from(subscribers)) fn(snapshot, current);
  }

  function setRows(list) {
    state.rows = Array.isArray(list) ? list.slice() : [];
    state.page = 0;
    state.status = state.rows.length ? 'ready' : 'empty';
    state.error = { msg: '', hint: '' };
    notify();
  }

  function setQuery(q) {
    state.query = teksAman(q);
    state.page = 0;
    notify();
  }

  function setSort(key, dir) {
    state.sortKey = key || null;
    state.sortDir = dir === 'desc' ? 'desc' : 'asc';
    notify();
  }

  function toggleSort(key) {
    const next = nextSort(state.sortKey, state.sortDir, key);
    setSort(next.key, next.dir);
  }

  function setPerPage(n) {
    state.perPage = Math.max(0, Number(n) || 0);
    state.page = 0;
    notify();
  }

  /** Halaman 0-based. Kunci dibatasi oleh jumlah halaman dari view(). */
  function setPage(n) {
    state.page = Math.max(0, Number(n) || 0);
    state.page = view().page;
    notify();
  }

  function prev() {
    setPage(state.page - 1);
  }

  function next() {
    setPage(state.page + 1);
  }

  function setStatus(status) {
    state.status = STATUS.includes(status) ? status : 'idle';
    notify();
  }

  function setError(msg, hint) {
    state.status = 'error';
    state.error = { msg: teksAman(msg), hint: teksAman(hint) };
    notify();
  }

  function subscribe(fn) {
    if (typeof fn !== 'function') return () => {};
    subscribers.add(fn);
    return () => { subscribers.delete(fn); };
  }

  return {
    getState, view, setRows, setQuery, setSort, toggleSort, setPerPage,
    setPage, prev, next, setStatus, setError, subscribe, notify,
  };
}

export function createSearch(collection, { placeholder = t('common.search'), label = t('common.search') } = {}) {
  const input = h('input', {
    type: 'search',
    class: 'grow',
    placeholder,
    'aria-label': label,
    oninput: (e) => collection.setQuery(e.target.value),
  });
  input.value = collection.getState().query;
  return input;
}

export function createPager(collection, {
  sizes = HALAMAN_OPSI,
  labelPer = t('ui.rows_per_page'),
  labelPrev = t('ui.prev_page'),
  labelNext = t('ui.next_page'),
  previousText = t('common.prev'),
  nextText = t('common.next'),
} = {}) {
  const daftarUkuran = Array.isArray(sizes) ? sizes : HALAMAN_OPSI;
  const info = h('span', { class: 'pager-info' });
  const grow = h('span', { class: 'grow' });
  const perSelect = h('select', {
    class: 'pager-per',
    'aria-label': labelPer,
    onchange: (e) => collection.setPerPage(Number(e.target.value) || 0),
  }, daftarUkuran.map((n) =>
    h('option', {
      value: String(n),
      text: n ? t('common.per_page', { n }) : t('common.all'),
    })));
  const prev = h('button', {
    class: 'btn ghost sm', type: 'button', 'aria-label': labelPrev,
    onclick: () => collection.prev(),
  }, icon('chevron-left'), h('span', { text: previousText }));
  const hal = h('span', { class: 'pager-hal' });
  const next = h('button', {
    class: 'btn ghost sm', type: 'button', 'aria-label': labelNext,
    onclick: () => collection.next(),
  }, icon('chevron-right'), h('span', { text: nextText }));
  const el = h('div', { class: 'pager no-print', hidden: true },
    info, grow, perSelect, prev, hal, next);

  function sync() {
    const current = collection.view();
    info.textContent = pageLabel(current);
    hal.textContent = pagePosition(current);
    prev.disabled = current.page <= 0;
    next.disabled = current.page >= current.pages - 1;
    perSelect.value = String(current.perPage);
  }

  sync();
  return { el, sync, info, prev, next, perSelect };
}
