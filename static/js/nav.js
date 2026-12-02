/* ═══════════════════════════════════════════════════════════════════════════
   nav.js - navigasi: sidebar, bottom bar, rute berbasis hash

   Daftar rute tinggal di routes.js. Modul ini memakai array yang sama untuk
   semua tampilan navigasi, dan menyediakan pembantu rute untuk halaman.
   ═══════════════════════════════════════════════════════════════════════════ */

import { $ } from './dom.js';
import { state } from './state.js';
import { t } from './i18n/index.js';
import { ROUTES } from './routes.js';
import { buildSidebar, buildBottom, openMenuSheet as buildOpenMenuSheet } from './ui/components/navigation.js';
import {
  labelOf,
  routeById as routeByIdLogic,
  routeFromHash as routeFromHashLogic,
  routeQuery as routeQueryLogic,
} from './ui/logic/navigation-logic.js';

export { ROUTES };

/** Kompatibilitas: daftar sudah lengkap di routes.js, jadi abaikan duplikat. */
export function registerRoute(route) {
  if (ROUTES.some((r) => r.id === route.id)) return;
  ROUTES.push(route);
}

export const routeById = (id) => routeByIdLogic(ROUTES, id);

export const routeFromHash = () => routeFromHashLogic(ROUTES, location.hash);

export const routeQuery = () => routeQueryLogic(location.hash);

export function buildNav() {
  return buildSidebar(ROUTES, { go });
}

export function buildBottomNav() {
  return buildBottom(ROUTES, { go, openSheet: openMenuSheet });
}

/** Lembar daftar menu untuk HP. */
export function openMenuSheet() {
  closeNav();
  return buildOpenMenuSheet(ROUTES, { go, renderRoute });
}

function markNav(id) {
  document.querySelectorAll('[data-route]').forEach((b) => {
    if (b.dataset.route === id) b.setAttribute('aria-current', 'page');
    else b.removeAttribute('aria-current');
  });
  const aktif = document.querySelector('#sidebar-nav [data-route="' + id + '"]');
  if (aktif) {
    const sub = aktif.closest('.nav-sub');
    if (sub && sub.hidden) {
      sub.hidden = false;
      const tombol = document.querySelector('.nav-group[aria-controls="' + sub.id + '"]');
      if (tombol) tombol.setAttribute('aria-expanded', 'true');
    }
  }
}

export function go(id) {
  const target = '#/' + id;
  if (location.hash === target) { renderRoute(); return; }
  location.hash = target;
}

/** Gambar ulang halaman sesuai hash. Hanya satu halaman ada di DOM. */
export function renderRoute() {
  const id = routeFromHash();
  const route = routeById(id);
  state.route = id;
  const main = $('main');
  const sebelum = main.firstElementChild;
  if (sebelum && typeof sebelum._cleanup === 'function') {
    try { sebelum._cleanup(); } catch (e) { /* abaikan */ }
  }
  main.replaceChildren(route.render());
  const label = labelOf(route, t);
  $('page-title').textContent = label;
  document.title = 'ZhaaMon - ' + label;
  markNav(id);
  closeNav();
  window.scrollTo(0, 0);
}

export function openNav() {}

export function closeNav() {
  document.body.classList.remove('nav-open');
}
