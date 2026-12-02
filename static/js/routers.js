/* ═══════════════════════════════════════════════════════════════════════════
   routers.js — daftar & pemilihan router aktif

   Menjaga state.routers/state.selected, select di bilah atas, dan pilihan
   terakhir di localStorage. Halaman pengelolaan router ada di pages/routers.js.
   ═══════════════════════════════════════════════════════════════════════════ */

import { $, h } from './dom.js';
import { GET } from './api.js';
import { state } from './state.js';
import { t } from './i18n/index.js';
import { toast } from './ui/toast.js';
import { renderRoute } from './nav.js';

const KUNCI = 'zhaamon-router';
let pickerSiap = false;

/** Samakan label dan daftar kustom dengan nilai <select> yang tersembunyi. */
function syncTampilanPicker() {
  const label = $('router-label');
  const menu = $('router-menu');
  const trigger = $('router-trigger');
  const sel = $('router-picker');
  if (!label || !menu || !trigger || !sel) return;

  const aktif = state.routers.find((r) => r.id === sel.value);
  label.textContent = aktif ? aktif.name : t('routers.none');
  trigger.disabled = sel.disabled;
  menu.replaceChildren();

  if (sel.disabled) {
    menu.append(h('div', {
      class: 'router-option', 'aria-disabled': 'true', text: t('routers.none'),
    }));
    return;
  }
  for (const r of state.routers) {
    menu.append(h('button', {
      class: 'router-option', type: 'button', role: 'option',
      'aria-selected': r.id === sel.value ? 'true' : 'false',
      dataset: { id: r.id },
      onclick: () => {
        sel.value = r.id;
        sel.dispatchEvent(new Event('change', { bubbles: true }));
        tutupMenuRouter();
        trigger.focus();
      },
    }, h('span', { text: r.name })));
  }
}

/** Pasang perilaku panel pilihan router. Aman dipanggil berulang saat boot. */
export function initRouterPicker() {
  if (pickerSiap) return;
  const akar = $('router-pick');
  const trigger = $('router-trigger');
  const menu = $('router-menu');
  const sel = $('router-picker');
  if (!akar || !trigger || !menu || !sel) return;
  pickerSiap = true;

  sel.addEventListener('change', syncTampilanPicker);

  trigger.addEventListener('click', () => {
    if (menu.hidden) bukaMenuRouter(); else tutupMenuRouter();
  });
  trigger.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' || e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      bukaMenuRouter();
    }
  });
  menu.addEventListener('keydown', (e) => {
    const opsi = [...menu.querySelectorAll('.router-option:not([aria-disabled="true"])')];
    if (!opsi.length) return;
    const posisi = opsi.indexOf(document.activeElement);
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const langkah = e.key === 'ArrowDown' ? 1 : -1;
      opsi[(posisi + langkah + opsi.length) % opsi.length].focus();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      tutupMenuRouter();
      trigger.focus();
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      if (document.activeElement && document.activeElement.click) document.activeElement.click();
    }
  });
  document.addEventListener('click', (e) => {
    if (!akar.contains(e.target)) tutupMenuRouter();
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') tutupMenuRouter();
  });
  syncTampilanPicker();
}

function bukaMenuRouter() {
  const trigger = $('router-trigger');
  const menu = $('router-menu');
  if (!trigger || !menu || trigger.disabled) return;
  menu.hidden = false;
  trigger.setAttribute('aria-expanded', 'true');
  const opsi = menu.querySelector('[aria-selected="true"]')
    || menu.querySelector('.router-option:not([aria-disabled="true"])');
  if (opsi) opsi.focus();
}

function tutupMenuRouter() {
  const trigger = $('router-trigger');
  const menu = $('router-menu');
  if (!trigger || !menu) return;
  menu.hidden = true;
  trigger.setAttribute('aria-expanded', 'false');
}

/** Isi ulang <select id="router-picker"> dan panel kustomnya. */
export function syncPicker() {
  const sel = $('router-picker');
  sel.replaceChildren();
  if (!state.routers.length) {
    sel.append(h('option', { value: '', text: t('routers.none') }));
    sel.disabled = true;
    syncTampilanPicker();
    return;
  }
  sel.disabled = false;
  for (const r of state.routers) {
    const opt = h('option', { value: r.id, text: r.name });
    if (state.selected && state.selected.id === r.id) opt.selected = true;
    sel.append(opt);
  }
  syncTampilanPicker();
}

export function setRouters(list) {
  state.routers = list || [];
  if (!state.routers.length) { state.selected = null; syncPicker(); return; }
  let tersimpan = null;
  try { tersimpan = localStorage.getItem(KUNCI); } catch (e) { /* abaikan */ }
  state.selected =
    (state.selected && state.routers.find((r) => r.id === state.selected.id)) ||
    (tersimpan && state.routers.find((r) => r.id === tersimpan)) ||
    state.routers[0];
  try { localStorage.setItem(KUNCI, state.selected.id); } catch (e) { /* abaikan */ }
  syncPicker();
}

export async function reloadRouters() {
  try { setRouters(await GET('/api/routers')); } catch (e) { /* biarkan tampilan apa adanya */ }
}

/** Jadikan router ini yang aktif lalu gambar ulang halaman. */
export function pilihRouter(rt) {
  state.selected = rt;
  try { localStorage.setItem(KUNCI, rt.id); } catch (e) { /* abaikan */ }
  syncPicker();
  const catatan = (rt.id === 'demo-ros7' || rt.id === 'demo-ros6') ? t('routers.demo_hint') : '';
  toast('ok', t('routers.active_toast', { nama: rt.name, catatan }));
  renderRoute();
}
