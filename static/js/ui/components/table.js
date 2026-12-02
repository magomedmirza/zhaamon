/* components/table.js - tabel dan daftar dari satu koleksi.

   makeTable: tabel tanpa load, pencarian disertakan bila ada searchKeys.
   makeList: tabel dengan toolbar, jumlah data, dan tombol muat ulang
   seperti ui/list.js lama. */

import { h, appendKids, icon, withIcon } from '../../dom.js';
import { errHint, errText } from '../../api.js';
import { t } from '../../i18n/index.js';
import { state } from '../../state.js';
import { card, emptyState, spacer, toolbar } from '../bits.js';
import { createPager, createSearch, makeCollection } from './collection.js';

function buatTabel({ columns, empty, sortKey, sortDir, searchKeys, withSearch = true } = {}) {
  const cols = Array.isArray(columns) ? columns : [];
  const collection = makeCollection({ columns: cols, keys: searchKeys, sortKey, sortDir });
  const cari = withSearch && Array.isArray(searchKeys) && searchKeys.length
    ? createSearch(collection)
    : null;
  const pager = createPager(collection);

  const wrap = h('div', { class: 'table-wrap' });
  const thead = h('thead');
  const tbody = h('tbody');
  wrap.append(h('table', { class: 'tbl' }, thead, tbody));
  const searchBar = cari ? h('div', { class: 'toolbar no-print' }, cari) : null;
  const el = h('div', {}, searchBar, wrap, pager.el);

  function renderHead() {
    const tr = h('tr');
    const { sortKey: key, sortDir: dir } = collection.getState();
    for (const col of cols) {
      const cls = [col.num ? 'num' : '', col.wrap ? 'wrap' : '', col.sortable ? 'sortable' : '']
        .filter(Boolean).join(' ');
      const th = h('th', { class: cls });
      if (col.sortable) {
        th.setAttribute('aria-sort', key === col.key
          ? (dir === 'asc' ? 'ascending' : 'descending') : 'none');
        th.setAttribute('tabindex', '0');
        th.setAttribute('role', 'button');
        th.append(h('span', { text: col.label }), icon('sort'));
        const pilih = () => collection.toggleSort(col.key);
        th.addEventListener('click', pilih);
        th.addEventListener('keydown', (e) => {
          if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); pilih(); }
        });
      } else {
        th.textContent = col.label;
      }
      tr.append(th);
    }
    thead.replaceChildren(tr);
  }

  function renderBody() {
    const current = collection.getState();
    const view = collection.view();
    tbody.replaceChildren();

    if (current.status === 'error') {
      tbody.append(h('tr', {}, h('td', { colspan: String(cols.length) },
        h('div', { class: 'state error' }, icon('alert'),
          h('strong', { text: current.error.msg }),
          current.error.hint ? h('span', { text: current.error.hint }) : null))));
      pager.el.hidden = true;
      return;
    }

    if (!view.total) {
      tbody.append(h('tr', {}, h('td', { colspan: String(cols.length) },
        typeof empty === 'function'
          ? empty()
          : emptyState('list', t('common.no_data'), empty || ''))));
      pager.el.hidden = true;
      return;
    }

    for (let i = 0; i < view.rows.length; i++) {
      const row = view.rows[i];
      const tr = h('tr');
      for (const col of cols) {
        const cls = [col.num ? 'num' : '', col.wrap ? 'wrap' : '', col.mono ? 'mono' : '']
          .filter(Boolean).join(' ');
        const td = h('td', { class: cls });
        const isi = col.render ? col.render(row, view.start + i) : row[col.key];
        if (isi === null || isi === undefined) td.textContent = '';
        else if (typeof isi === 'string' || typeof isi === 'number') td.textContent = String(isi);
        else appendKids(td, [isi]);
        tr.append(td);
      }
      tbody.append(tr);
    }

    pager.sync();
    pager.el.hidden = !(view.pages > 1 || view.perPage !== 50);
  }

  function setRows(list) {
    collection.setRows(list);
  }

  function setError(msg, hint) {
    collection.setError(msg, hint);
  }

  renderHead();
  renderBody();
  collection.subscribe(() => { renderHead(); renderBody(); });

  return { el, collection, setRows, setError };
}

export function makeTable(opts = {}) {
  const tabel = buatTabel(opts);
  return { el: tabel.el, setRows: tabel.setRows, setError: tabel.setError };
}

export function makeList({ columns, load, searchKeys, empty, sortKey, sortDir, info } = {}) {
  const tabel = buatTabel({
    columns, empty, sortKey, sortDir, searchKeys, withSearch: false,
  });
  // Satu search untuk toolbar ini. Tabel tidak membuat search kedua.
  const cari = searchKeys ? createSearch(tabel.collection) : null;
  const jumlah = h('span', { class: 'toolbar-count', text: '' });
  const infoEl = info ? h('div', { class: 'toolbar-info' }, info) : null;
  const reloadBtn = h('button', {
    class: 'btn ghost sm', type: 'button', onclick: () => reload(),
  }, withIcon('refresh', t('common.reload')));
  const bar = toolbar(cari, infoEl, jumlah, spacer(), reloadBtn);
  const el = card(null, null, bar, tabel.el);

  let busy = false;

  async function reload() {
    if (busy || !state.selected) return;
    busy = true;
    reloadBtn.disabled = true;
    try {
      const data = (await load(state.selected)) || [];
      jumlah.textContent = t('ui.data_count', { n: data.length });
      tabel.setRows(data);
    } catch (e) {
      jumlah.textContent = '';
      tabel.setError(errText(e), errHint(e));
    } finally {
      busy = false;
      reloadBtn.disabled = false;
    }
  }

  return { el, reload, toolbar: bar };
}
