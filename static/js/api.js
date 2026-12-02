/* ═══════════════════════════════════════════════════════════════════════════
   api.js — panggilan HTTP ke server lokal

   Badan galat dari server berbentuk `{ error, code, hint?, i18n? }`; semuanya
   dipindahkan ke properti Error supaya bisa ditampilkan lewat errText/errHint.
   ═══════════════════════════════════════════════════════════════════════════ */

import { t } from './i18n/index.js';

/** Panggilan API JSON. Body objek otomatis disandikan. */
export async function api(url, opts) {
  const o = Object.assign({}, opts);
  if (o.body && typeof o.body !== 'string') o.body = JSON.stringify(o.body);
  if (typeof o.body === 'string' && !o.headers) {
    o.headers = { 'Content-Type': 'application/json' };
  }
  const res = await fetch(url, o);
  const teks = await res.text();
  let data = null;
  if (teks) { try { data = JSON.parse(teks); } catch (e) { data = null; } }
  if (!res.ok) {
    const err = new Error((data && data.error) || teks || ('HTTP ' + res.status));
    err.status = res.status;
    if (data && data.code) err.code = data.code;
    if (data && data.hint) err.hint = data.hint;
    try {
      const meta = data && data.i18n;
      if (meta && typeof meta === 'object' && typeof meta.key === 'string') {
        const raw = meta.params;
        const params = (raw && typeof raw === 'object' && !Array.isArray(raw)) ? raw : {};
        err.i18n = { key: meta.key, params };
      }
    } catch (e) {
      /* Metadata i18n yang rusak tidak boleh menimpa galat lama. */
    }
    throw err;
  }
  return data;
}

export const GET = (url) => api(url);
export const POST = (url, body) => api(url, { method: 'POST', body: body === undefined ? '{}' : body });
export const DEL = (url) => api(url, { method: 'DELETE' });

/** Teks payload sukses: pakai kode bila dikenal, else pakai teks lama. */
export function localizedText(meta, fallback) {
  try {
    if (meta && typeof meta === 'object' && typeof meta.key === 'string') {
      const raw = meta.params;
      const params = (raw && typeof raw === 'object' && !Array.isArray(raw)) ? raw : {};
      const value = t(meta.key, params);
      if (typeof value === 'string' && value && value !== meta.key) return value;
    }
  } catch (err) {
    /* Metadata yang rusak jatuh ke teks lama. */
  }
  return typeof fallback === 'string' ? fallback : '';
}

export function errText(e) {
  let message = '';
  try { message = (e && e.message) || ''; } catch (err) { message = ''; }
  try {
    const meta = e && e.i18n;
    if (meta && typeof meta === 'object' && typeof meta.key === 'string') {
      const raw = meta.params;
      const params = (raw && typeof raw === 'object' && !Array.isArray(raw)) ? raw : {};
      const value = t(meta.key, params);
      if (typeof value === 'string' && value && value !== meta.key) {
        // Kunci galat default punya params kosong; pesan asli sering lebih spesifik.
        const generic = /^error\.(validation|not_found|conflict|router_unavailable|router_timeout|internal)$/.test(meta.key);
        if (generic && Object.keys(params).length === 0 && message && message !== value) {
          return message;
        }
        return value;
      }
    }
  } catch (err) {
    /* Metadata i18n yang rusak tidak boleh mengganggu tampilan galat. */
  }
  if (message) return message;
  try { return t('error.unknown'); } catch (err) { return 'Unknown error'; }
}
export function errHint(e) { return (e && e.hint) ? e.hint : ''; }
