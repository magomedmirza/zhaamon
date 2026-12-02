/* ═══════════════════════════════════════════════════════════════════════════
   ui/bits.js — potongan tampilan yang dipakai banyak halaman

   pageHead, statCard, kvItem, pill/statusPill, emptyState/loadingState,
   iconBtn, rowActions, card, toolbar, spacer, errorCard.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon } from '../dom.js';
import { isOff } from '../format.js';
import { t } from '../i18n/index.js';

const emptyMark = () => t('common.not_available');

export function pageHead(title, subtitle, actions) {
  return h('div', { class: 'page-head' },
    h('div', { class: 'page-head-text' }, h('h2', { text: title }),
      subtitle ? h('p', { text: subtitle }) : null),
    actions && actions.length ? h('div', { class: 'actions' }, actions) : null);
}

export function statCard(iconName, label, value, accent) {
  return h('div', { class: 'stat-card' + (accent ? ' accent-' + accent : '') },
    h('span', { class: 'stat-ico' }, icon(iconName)),
    h('span', { class: 'stat-val', text: value === null || value === undefined || value === '' ? emptyMark() : String(value) }),
    h('span', { class: 'stat-lbl', text: label }));
}

export function kvItem(label, value) {
  const val = h('div', { class: 'kv-value' });
  if (value && value.nodeType) val.append(value);
  else val.textContent = value === null || value === undefined || value === '' ? emptyMark() : String(value);
  return h('div', { class: 'kv-item' }, h('div', { class: 'kv-label', text: label }), val);
}

export function pill(text, kind) {
  return h('span', { class: 'pill' + (kind ? ' ' + kind : ''), text });
}

export const statusPill = (disabled) => isOff(disabled) ? pill(t('common.inactive'), 'off') : pill(t('common.active'), 'on');

export function emptyState(iconName, title, hint, action) {
  return h('div', { class: 'state' },
    iconName ? icon(iconName) : null,
    h('strong', { text: title }),
    hint ? h('span', { text: hint }) : null,
    action || null);
}

export function loadingState() {
  return h('div', { class: 'skeleton-list' },
    h('div', { class: 'skeleton-item' }, h('i', { class: 'skeleton-bar sm' }), h('i', { class: 'skeleton-bar' })),
    h('div', { class: 'skeleton-item' }, h('i', { class: 'skeleton-bar sm' }), h('i', { class: 'skeleton-bar' })),
    h('div', { class: 'skeleton-item' }, h('i', { class: 'skeleton-bar sm' }), h('i', { class: 'skeleton-bar' })),
    h('div', { class: 'skeleton-item' }, h('i', { class: 'skeleton-bar sm' }), h('i', { class: 'skeleton-bar' })),
    h('div', { class: 'skeleton-item' }, h('i', { class: 'skeleton-bar sm' }), h('i', { class: 'skeleton-bar' })));
}

export { iconButton as iconBtn } from './components/button.js';

export const rowActions = (...btns) => h('div', { class: 'row-actions' }, btns);

export function card(title, iconName, ...isi) {
  return h('div', { class: 'card' },
    title ? h('div', { class: 'card-title' }, iconName ? icon(iconName) : null, title) : null,
    ...isi);
}

export const toolbar = (...isi) => h('div', { class: 'toolbar no-print' }, ...isi);

export const spacer = () => h('span', { class: 'grow' });

/** Kartu galat yang bisa dicoba lagi. */
export function errorCard(msg, hint, retry) {
  return h('div', { class: 'card' },
    emptyState('alert', msg, hint,
      retry ? h('button', { class: 'btn ghost', type: 'button', onclick: retry }, icon('refresh'), t('common.retry')) : null));
}
