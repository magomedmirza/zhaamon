/* ═══════════════════════════════════════════════════════════════════════════
   pages/common.js — potongan yang dipakai lintas halaman

   needRouter / withRouter (halaman yang butuh router aktif), tombol tambah &
   cetak, serta potongan kecil untuk dashboard/log.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, withIcon } from '../dom.js';
import { waktuLengkap } from '../format.js';
import { t } from '../i18n/index.js';
import { go } from '../nav.js';
import { state } from '../state.js';
import { card, emptyState, pageHead } from '../ui/bits.js';
import { button } from '../ui/components/button.js';
import { wrapPageCards } from '../ui/components/page.js';

/** Kartu ajakan ketika belum ada router dipilih. */
export const needRouter = () => card(null, null,
  emptyState('server', t('routers.no_selected'), t('routers.no_selected_hint'),
    h('button', { class: 'btn', type: 'button', onclick: () => go('routers') }, withIcon('plus', t('nav.routers')))));

/** Halaman yang butuh router aktif. build(el) mengisi isi halaman. */
export function withRouter(title, subtitle, actions, build) {
  const el = h('section', { class: 'page' });
  if (!state.selected) {
    el.append(pageHead(title, subtitle), needRouter());
    return el;
  }
  el.append(pageHead(title, subtitle, actions));
  build(el);
  return wrapPageCards(el);
}

export const btnTambah = (fn, text = t('common.add')) => button(text, fn, { iconName: 'plus' });

export const btnCetak = (fn, text = t('ui.print')) => button(text, fn, { iconName: 'printer', cls: 'btn ghost' });

/** Warna kartu statistik menurut beban CPU. */
export function cpuAccent(v) {
  const n = parseInt(String(v), 10);
  if (!Number.isFinite(n)) return null;
  return n >= 85 ? 'danger' : (n >= 60 ? 'warn' : null);
}

/** Satu baris log hotspot. */
export function logLine(l) {
  return h('div', { class: 'log-row' },
    h('span', { class: 'log-time', text: waktuLengkap(l.date, l.time) + ' ' }),
    h('span', { class: 'log-topic', text: (l.topic || l.topics || '') + ' ' }),
    h('span', { class: 'log-msg', text: l.message || '' }));
}
