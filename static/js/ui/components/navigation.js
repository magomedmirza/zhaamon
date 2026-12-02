/* ===========================================================================
   navigation.js - konstruksi DOM navigasi: sidebar, bottom bar, sheet mobile

   Semua tampilan memakai array rute yang sama. Turunan menu yang murni ada di
   ui/logic/navigation-logic.js, modul ini hanya membangun elemen.
   =========================================================================== */

import { $, h, icon } from '../../dom.js';
import { state } from '../../state.js';
import { t } from '../../i18n/index.js';
import { modalCard, showModal } from '../dialog.js';
import { butuhJudulGrup, groupOf, labelOf, shortOf } from '../logic/navigation-logic.js';

export function buildSidebar(routes, { go }) {
  const nav = $('sidebar-nav');
  nav.replaceChildren();
  // Grup satu item tampil sebagai item biasa, tanpa judul lipat.
  let grup = null;
  let induk = nav;
  for (const route of routes || []) {
    if (route.group && route.group !== grup) {
      grup = route.group;
      if (butuhJudulGrup(routes, grup)) {
        const id = 'grp-' + grup.toLowerCase().replace(/[^a-z0-9]+/g, '-');
        const isi = h('div', { class: 'nav-sub', id });
        const tombol = h('button', {
          class: 'nav-group', type: 'button', 'aria-expanded': 'true', 'aria-controls': id,
          onclick: () => {
            const buka = tombol.getAttribute('aria-expanded') === 'true';
            tombol.setAttribute('aria-expanded', buka ? 'false' : 'true');
            isi.hidden = buka;
          },
        }, h('span', { text: groupOf(route, t) }), icon('chevron-down'));
        nav.append(tombol, isi);
        induk = isi;
      } else {
        induk = nav;
      }
    } else if (!route.group) {
      grup = null;
      induk = nav;
    }
    induk.append(h('button', {
      class: 'nav-item', type: 'button', 'data-route': route.id,
      onclick: () => go(route.id),
    }, icon(route.icon), h('span', { text: labelOf(route, t) })));
  }
  return nav;
}

export function buildBottom(routes, { go, openSheet }) {
  const nav = $('bottomnav');
  nav.replaceChildren(...(routes || []).filter((r) => r.mobile).map((r) =>
    h('button', {
      class: 'bn-item', type: 'button', 'data-route': r.id, onclick: () => go(r.id),
    }, icon(r.icon), h('span', { text: shortOf(r, t) }))));
  nav.append(h('button', { class: 'bn-item', type: 'button', onclick: () => openSheet() },
    icon('more'), h('span', { text: t('shell.more') })));
  return nav;
}

/** Lembar daftar menu untuk HP. */
export function openMenuSheet(routes, { go, renderRoute }) {
  return showModal((close) => {
    const grid = h('div', { class: 'sheet-grid' });
    // Pengaturan (router aktif + tema) dipindahkan dari topbar di mobile.
    const setelan = h('div', { class: 'sheet-settings' });
    const routers = state.routers || [];
    const selRouter = h('select', { 'aria-label': t('routers.active') });
    if (!routers.length) {
      const opt = h('option', { value: '', text: t('routers.none') });
      selRouter.append(opt);
      selRouter.disabled = true;
    } else {
      for (const r of routers) {
        const opt = h('option', { value: r.id, text: r.name || r.host || r.id });
        if (state.selected && r.id === state.selected.id) opt.selected = true;
        selRouter.append(opt);
      }
      selRouter.addEventListener('change', (e) => {
        const r = routers.find((x) => x.id === e.target.value);
        if (!r) return;
        state.selected = r;
        try { localStorage.setItem('zhaamon-router', r.id); } catch (err) { /* abaikan */ }
        close(null);
        if (!location.hash) history.replaceState(null, '', '#/dashboard');
        renderRoute();
      });
    }
    setelan.append(h('label', { class: 'hint', text: t('routers.active') }), selRouter);
    if (!routers.length) {
      setelan.append(h('button', { class: 'btn', type: 'button',
        onclick: () => { close(null); location.hash = '#/routers'; renderRoute(); } },
        h('span', { text: t('routers.add_first') })));
    }
    const btnTema = h('button', { class: 'btn ghost', type: 'button',
      onclick: () => { $('theme-toggle').click(); } }, icon('sun'), h('span', { text: t('shell.toggle_theme') }));
    setelan.append(btnTema);

    const localeAktif = document.documentElement && document.documentElement.dataset.locale
      ? document.documentElement.dataset.locale : 'id';
    grid.append(h('div', { class: 'card-title sheet-group', text: t('lang.pick.title') }));
    for (const locale of ['id', 'en']) {
      grid.append(h('button', {
        class: 'nav-item', type: 'button', 'data-locale': locale,
        'aria-pressed': localeAktif === locale ? 'true' : 'false',
        onclick: () => {
          close(null);
          window.dispatchEvent(new CustomEvent('zhaamon:locale-change', { detail: locale }));
        },
      }, icon('globe'), h('span', { text: t('lang.pick.' + locale) })));
    }

    // Fitur yang sering dipakai diletakkan di atas, tanpa mengulangnya di grup.
    const cepat = ['print', 'hosts', 'binding'];
    grid.append(h('div', { class: 'card-title sheet-group', text: t('shell.quick_nav') }));
    for (const id of cepat) {
      const r = (routes || []).find((x) => x.id === id);
      if (!r) continue;
      grid.append(h('button', {
        class: 'nav-item', type: 'button', 'data-route': id,
        onclick: () => { close(null); go(id); },
      }, icon(r.icon), h('span', { text: labelOf(r, t) })));
    }

    let grup = null;
    for (const r of routes || []) {
      if (cepat.includes(r.id)) continue;
      if (r.group && r.group !== grup) {
        grup = r.group;
        grid.append(h('div', { class: 'card-title sheet-group', text: groupOf(r, t) }));
      } else if (!r.group) {
        grup = null;
      }
      grid.append(h('button', {
        class: 'nav-item', type: 'button', 'data-route': r.id,
        onclick: () => { close(null); go(r.id); },
      }, icon(r.icon), h('span', { text: labelOf(r, t) })));
    }
    return modalCard(t('shell.all_menus'), [setelan, grid], null, () => close(null));
  }, { closeOnBackdrop: false });
}
