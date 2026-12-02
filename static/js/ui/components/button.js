/* Tombol bersama untuk seluruh halaman. */

import { h, icon, withIcon } from '../../dom.js';

export function button(label, onclick, { cls = 'btn', iconName = null, type = 'button', ariaLabel = null } = {}) {
  return h('button', {
    class: cls, type, 'aria-label': ariaLabel, onclick,
  }, iconName ? withIcon(iconName, label) : label);
}

export function iconButton(name, label, onclick, cls = '') {
  return h('button', {
    class: 'btn sm icon-only' + (cls ? ' ' + cls : ''), type: 'button',
    title: label, 'aria-label': label, onclick,
  }, icon(name));
}

export function linkButton(label, onclick, opts = {}) {
  const { cls = 'btn ghost', ...rest } = opts;
  return button(label, onclick, { ...rest, cls });
}
