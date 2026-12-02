/* ═══════════════════════════════════════════════════════════════════════════
   theme.js — mode gelap/terang

   Tema disetel ulang sebelum halaman digambar oleh skrip kecil di
   index.html; modul ini hanya menyinkronkan ikon, localStorage, dan
   <meta name="theme-color">.
   ═══════════════════════════════════════════════════════════════════════════ */

import { $ } from './dom.js';
import { ZM } from './native.js';

const SIMPANAN = 'zhaamon-theme';

export function currentTheme() {
  return document.documentElement.getAttribute('data-theme') === 'light' ? 'light' : 'dark';
}

export function applyTheme(tema) {
  document.documentElement.setAttribute('data-theme', tema);
  try { localStorage.setItem(SIMPANAN, tema); } catch (e) { /* abaikan */ }
  const use = $('theme-toggle').querySelector('use');
  if (use) use.setAttribute('href', tema === 'dark' ? '#i-sun' : '#i-moon');
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) meta.content = getComputedStyle(document.documentElement).getPropertyValue('--background').trim();
  // Di APK: samakan warna bilah status/navigasi Android dengan tema web.
  ZM().setTheme(tema === 'light');
}
