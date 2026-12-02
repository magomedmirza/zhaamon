/* ═══════════════════════════════════════════════════════════════════════════
   app.js — titik masuk (dimuat sebagai <script type="module">)

   Susunan modul:
     dom.js      pembantu DOM ($, h, icon, salinTeks)
     api.js      GET/POST/DEL + errText/errHint
     format.js   rupiah, MB, csvText, tanggal
     state.js    keadaan bersama
     native.js   jembatan Android (window.ZhaaMon)
     theme.js    mode gelap/terang
     locale.js   locale UI (toggle and menu event)
     nav.js      rute hash, sidebar, bottom bar
     routes.js   daftar menu (satu-satunya tempat menu didaftarkan)
     routers.js  daftar & pemilihan router aktif
     ui/         toast, dialog, field, tabel, potongan tampilan, kartu-daftar
     pages/      satu modul per menu

   Tanpa bundler dan tanpa dependensi: browser memuat modul ES apa adanya.
   ═══════════════════════════════════════════════════════════════════════════ */

import { $ } from './dom.js';
import { GET } from './api.js';
import { state } from './state.js';
import { ZM } from './native.js';
import { applyTheme, currentTheme } from './theme.js';
import { applyLocale, initLocale, toggleLocale } from './locale.js';
import { buildBottomNav, buildNav, closeNav, registerRoute, renderRoute } from './nav.js';
import { initRouterPicker, reloadRouters, syncPicker } from './routers.js';
import { initMobileSelects } from './ui/components/mobile-select.js';
import { ROUTES } from './routes.js'; // daftar rute tunggal, didaftarkan ke nav.js saat boot

async function boot() {
  ROUTES.forEach(registerRoute);
  applyTheme(currentTheme());
  initLocale();
  buildNav();
  buildBottomNav();

  window.addEventListener('hashchange', renderRoute);
  initRouterPicker();
  initMobileSelects();
  $('theme-toggle').addEventListener('click', () => applyTheme(currentTheme() === 'dark' ? 'light' : 'dark'));
  $('locale-toggle').addEventListener('click', () => { toggleLocale(); syncPicker(); });
  window.addEventListener('zhaamon:locale-change', (e) => { applyLocale(e.detail); syncPicker(); });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeNav(); });
  $('router-picker').addEventListener('change', (e) => {
    const r = state.routers.find((x) => x.id === e.target.value);
    if (!r) return;
    state.selected = r;
    try { localStorage.setItem('zhaamon-router', r.id); } catch (err) { /* abaikan */ }
    renderRoute();
  });

  try {
    state.info = await GET('/api/info');
    const v = ZM().version() || state.info.version;
    $('app-version').textContent = v ? 'v' + v : '';
  } catch (e) {
    $('app-version').textContent = '';
  }

  await reloadRouters();
  if (!location.hash) history.replaceState(null, '', '#/dashboard');
  renderRoute();
}

boot();
