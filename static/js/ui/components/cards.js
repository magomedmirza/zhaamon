/* components/cards.js - daftar kartu dari satu koleksi.

   Pencarian, urutan, dan halaman dipegang oleh collection.js. Komponen ini
   hanya menggambar toolbar, grid kartu, dan pager dari view yang sama. */

import { h, icon, withIcon } from '../../dom.js';
import { errHint, errText } from '../../api.js';
import { t } from '../../i18n/index.js';
import { state } from '../../state.js';
import { HALAMAN_OPSI } from '../logic/collection-logic.js';
import { card, emptyState, spacer, toolbar } from '../bits.js';
import { createPager, createSearch, makeCollection } from './collection.js';

export function makeCards({ render, load, searchKeys, sortKey, empty, info, pageSize } = {}) {
  const perPage = typeof pageSize === 'number' && pageSize > 0 ? pageSize : 0;
  const collection = makeCollection({ sortKey, keys: searchKeys, perPage });
  const sizes = perPage > 0 && !HALAMAN_OPSI.includes(perPage)
    ? [perPage, ...HALAMAN_OPSI.filter((n) => n !== perPage)]
    : HALAMAN_OPSI;

  const cari = searchKeys ? createSearch(collection) : null;
  const jumlah = h('span', { class: 'toolbar-count', text: '' });
  const infoEl = info ? h('div', { class: 'toolbar-info' }, info) : null;
  const reloadBtn = h('button', {
    class: 'btn ghost sm', type: 'button', onclick: () => reload(),
  }, withIcon('refresh', t('common.reload')));
  const bar = toolbar(cari, infoEl, jumlah, spacer(), reloadBtn);

  const grid = h('div', { class: 'data-grid', role: 'list' });
  const pager = createPager(collection, { sizes });
  const el = h('div', { class: 'card-list' }, card(null, null, bar), grid, pager.el);

  function scrollToGrid() {
    const prefersReduced = typeof window !== 'undefined' && window.matchMedia
      && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    try {
      grid.scrollIntoView({ block: 'start', behavior: prefersReduced ? 'auto' : 'smooth' });
    } catch (e) {
      // Diabaikan bila elemen belum terpasang atau browser tidak mendukung.
    }
  }

  function renderGrid() {
    const current = collection.getState();
    const view = collection.view();
    grid.replaceChildren();

    if (current.status === 'error') {
      grid.append(h('div', { class: 'state error' }, icon('alert'),
        h('strong', { text: current.error.msg }),
        current.error.hint ? h('span', { text: current.error.hint }) : null));
      pager.el.hidden = true;
      return;
    }

    if (!view.rows.length) {
      const hint = typeof empty === 'function' ? empty() : (empty || '');
      grid.append(emptyState('list', t('common.no_data'), hint));
      pager.el.hidden = true;
      return;
    }

    for (const row of view.rows) {
      const kartu = render(row);
      if (kartu) {
        kartu.setAttribute('role', 'listitem');
        grid.append(kartu);
      }
    }
    pager.sync();
    pager.el.hidden = perPage === 0 || view.total === 0 || view.pages <= 1;
  }

  let lastPage = collection.getState().page;
  let lastPerPage = collection.getState().perPage;
  collection.subscribe((snapshot) => {
    const berubah = snapshot.page !== lastPage || snapshot.perPage !== lastPerPage;
    lastPage = snapshot.page;
    lastPerPage = snapshot.perPage;
    renderGrid();
    if (berubah) scrollToGrid();
  });

  let busy = false;

  async function reload() {
    if (busy || !state.selected) return;
    busy = true;
    reloadBtn.disabled = true;
    try {
      const data = (await load(state.selected)) || [];
      jumlah.textContent = t('ui.data_count', { n: data.length });
      collection.setRows(data);
    } catch (e) {
      jumlah.textContent = '';
      collection.setError(errText(e), errHint(e));
    } finally {
      busy = false;
      reloadBtn.disabled = false;
    }
  }

  function items() {
    return collection.view().filtered;
  }

  renderGrid();

  return { el, reload, toolbar: bar, items };
}
