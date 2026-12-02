/* ===========================================================================
   locale.js - keadaan bahasa UI dan penyegaran navigasi

   Katalog ada di i18n/index.js. Modul ini menyamakan pilihan bahasa dengan
   dokumen, penyimpanan, dan kontrol navigasi. DOM dan storage hanya disentuh
   di dalam fungsi supaya berkas ini tetap bisa diimpor di Node.
   =========================================================================== */

import { t, setLocale, getLocale } from './i18n/index.js';
import { normalizeLocale, resolveLocale, localeFromNavigator } from './ui/logic/i18n-logic.js';
import { buildNav, buildBottomNav, renderRoute } from './nav.js';

const STORAGE_KEY = 'zhaamon-locale';

const SHELL_ATTRS = [
  { selector: '#brand', attrs: { 'aria-label': 'shell.brand_home' } },
  { selector: '.router-pick', attrs: { title: 'shell.pick_router' } },
  { selector: '#router-picker', attrs: { 'aria-label': 'routers.active' } },
  { selector: '#theme-toggle', attrs: { 'aria-label': 'shell.toggle_theme', title: 'shell.toggle_theme' } },
  { selector: '#sidebar', attrs: { 'aria-label': 'shell.main_menu' } },
  { selector: '#bottomnav', attrs: { 'aria-label': 'shell.quick_nav' } },
];

const SHELL_TEXT = [
  { selector: 'meta[name="description"]', attr: 'content', key: 'shell.meta_description' },
  { selector: '.skip-link', key: 'shell.skip_content' },
  { selector: '.router-pick .sr-only', key: 'routers.active' },
  { selector: '.foot-note', key: 'shell.lite_version' },
];

function docRoot() {
  return typeof document === 'undefined' ? null : document.documentElement;
}

function readStored() {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage.getItem(STORAGE_KEY);
  } catch (e) {
    return null;
  }
}

function writeStored(value) {
  try {
    if (typeof localStorage !== 'undefined') localStorage.setItem(STORAGE_KEY, value);
  } catch (e) {
    /* abaikan */
  }
}

function shellNode(selector) {
  if (typeof document === 'undefined' || typeof document.querySelector !== 'function') return null;
  return document.querySelector(selector);
}

function setShellAttr(node, attr, key) {
  if (!node || typeof node.setAttribute !== 'function') return;
  if (node.getAttribute && node.getAttribute(attr) === null) return;
  node.setAttribute(attr, t(key));
}

function setShellText(node, key) {
  if (!node || !('textContent' in node)) return;
  node.textContent = t(key);
}

/** Tutup dialog terbuka supaya teks lama tidak tertinggal saat locale berganti. */
function closeOpenDialogs() {
  if (typeof document === 'undefined' || typeof document.querySelectorAll !== 'function') return;
  for (const dlg of document.querySelectorAll('dialog[open]')) {
    try { dlg.close(); } catch (e) { /* abaikan */ }
  }
}

/** Samakan atribut dan teks shell yang tidak bisa memanggil t() langsung. */
function syncShell() {
  for (const item of SHELL_ATTRS) {
    const node = shellNode(item.selector);
    for (const [attr, key] of Object.entries(item.attrs)) setShellAttr(node, attr, key);
  }
  for (const item of SHELL_TEXT) {
    const node = shellNode(item.selector);
    if (item.attr) setShellAttr(node, item.attr, item.key);
    else setShellText(node, item.key);
  }
}

/** Locale yang dipakai UI saat ini. */
export function currentLocale() {
  const root = docRoot();
  const fromDoc = root && root.dataset ? root.dataset.locale : '';
  return fromDoc || getLocale() || 'id';
}

/** Terapkan locale ke katalog, dokumen, storage, dan kontrol. */
export function applyLocale(locale, { skipRender = false } = {}) {
  const next = normalizeLocale(locale) || 'id';
  setLocale(next);
  writeStored(next);
  closeOpenDialogs();

  const root = docRoot();
  if (root) {
    root.lang = next;
    if (root.dataset) root.dataset.locale = next;
  }
  syncLocaleControl();
  try {
    const zm = typeof window === 'undefined' ? null : window.ZhaaMon;
    if (zm && typeof zm.setLocale === 'function') zm.setLocale(next);
  } catch (err) {
    /* Jembatan native yang tidak tersedia tidak boleh menggagalkan locale. */
  }

  if (!skipRender) {
    buildNav();
    buildBottomNav();
    renderRoute();
  }
  return next;
}

/** Pulihkan pilihan tersimpan, atau tebak dari bahasa browser. */
export function initLocale() {
  const saved = readStored();
  const navLang = typeof navigator === 'undefined' ? '' : navigator.language;
  const locale = resolveLocale(saved, navLang || localeFromNavigator(navLang));
  return applyLocale(locale, { skipRender: true });
}

/** Balik antara Indonesia dan Inggris. */
export function toggleLocale() {
  return applyLocale(currentLocale() === 'en' ? 'id' : 'en');
}

/** Samakan teks tombol locale tanpa mengubah ikon di dalamnya. */
export function syncLocaleControl() {
  if (typeof document === 'undefined') return;
  const locale = currentLocale();
  const code = document.getElementById('locale-code');
  if (code) code.textContent = t('lang.code.' + locale);

  const toggle = document.getElementById('locale-toggle');
  if (toggle) {
    const label = t('lang.switch_current', { nama: t('lang.name.' + locale) });
    toggle.setAttribute('aria-label', label);
    toggle.setAttribute('title', label);
  }

  syncShell();
}
