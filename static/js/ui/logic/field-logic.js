/* ===========================================================================
   field-logic.js - aturan field dan validasi tanpa DOM

   Dipindah dari ui/field.js supaya bisa diuji langsung dengan node:test.
   =========================================================================== */

import { t } from '../../i18n/index.js';

const KONTROL_SELEBAR_PENUH = new Set(['duration', 'rate']);

/** Field biasa tetap satu kolom. Kontrol majemuk memakai satu baris penuh. */
export function rapikanLebar(fields) {
  return (fields || []).map((f) => {
    const salinan = { ...f };
    if (KONTROL_SELEBAR_PENUH.has(salinan.type)) salinan.wide = true;
    return salinan;
  });
}

export function idForField(field, index = 0) {
  if (field.id) return field.id;
  const dasar = String(field.name || index).replace(/[^a-zA-Z0-9_-]+/g, '-');
  return 'field-' + (dasar || String(index));
}

export function alamatIpValid(nilai) {
  const s = String(nilai || '').trim();
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(s)) {
    return s.split('.').every((bagian) => Number(bagian) <= 255);
  }
  return /^[0-9a-f:]+$/i.test(s) && s.includes(':');
}

export function macValid(nilai) {
  const s = String(nilai || '').trim().replace(/-/g, ':').toUpperCase();
  return /^(?:[0-9A-F]{2}:){5}[0-9A-F]{2}$/.test(s);
}

const DURASI_FAKTOR = { s: 1, m: 60, h: 3600, d: 86400, w: 604800 };
const DURASI_URUTAN = ['w', 'd', 'h', 'm', 's'];
const LAJU_FAKTOR = { G: 1e9, M: 1e6, K: 1e3, '': 1 };
const LAJU_SATUAN = ['G', 'M', 'K'];

/** Parser durasi RouterOS: 6h, 2h30m, 1d02:03:04, 1w2d3h4m5s, atau detik. */
export function durasiDetik(nilai) {
  const teks = String(nilai ?? '').trim().toLowerCase();
  if (!teks) return null;

  const berurutan = /^(?:(\d+)w)?(?:(\d+)d)?(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?$/.exec(teks);
  if (berurutan && berurutan.slice(1).some(Boolean)) {
    return berurutan.slice(1).reduce((total, bagian, i) =>
      total + Number(bagian || 0) * DURASI_FAKTOR[DURASI_URUTAN[i]], 0);
  }

  const titikDua = /^(?:(\d+)d)?(?:(\d{1,2}):)?(\d{1,2}):(\d{2})$/.exec(teks);
  if (titikDua) {
    const [, hari, jam, menit, detik] = titikDua;
    return Number(hari || 0) * DURASI_FAKTOR.d + Number(jam || 0) * DURASI_FAKTOR.h +
      Number(menit) * DURASI_FAKTOR.m + Number(detik);
  }

  if (/^\d+$/.test(teks)) return Number(teks);
  return null;
}

export function durasiFaktor(unit) {
  return DURASI_FAKTOR[String(unit || '').toLowerCase()] || 0;
}

/** Durasi dalam satuan terbesar yang bisa dipakai lagi sebagai string RouterOS. */
export function durasiBagian(detik) {
  let sisa = Number.isFinite(Number(detik)) ? Math.max(0, Math.floor(Number(detik))) : 0;
  const bagian = [];
  for (const unit of DURASI_URUTAN) {
    const jumlah = Math.floor(sisa / DURASI_FAKTOR[unit]);
    if (!jumlah) continue;
    bagian.push({ amount: jumlah, unit });
    sisa -= jumlah * DURASI_FAKTOR[unit];
  }
  if (!bagian.length && sisa) bagian.push({ amount: sisa, unit: 's' });
  return bagian;
}

/** Satu pasangan angka + satuan untuk UI durasi sederhana. */
export function durasiSatuBagian(detik, defaultUnit = 'h') {
  const sisa = Number.isFinite(Number(detik)) ? Math.max(0, Math.floor(Number(detik))) : 0;
  if (!sisa) return { amount: '', unit: defaultUnit };
  for (const unit of DURASI_URUTAN) {
    const faktor = DURASI_FAKTOR[unit];
    if (sisa >= faktor && sisa % faktor === 0) return { amount: sisa / faktor, unit };
  }
  return { amount: sisa, unit: 's' };
}

export function durasiTeks(nilai) {
  const detik = typeof nilai === 'number' ? nilai : durasiDetik(nilai);
  if (detik === null || !Number.isFinite(detik) || detik < 0) return '';
  return durasiBagian(detik).map((b) => `${b.amount}${b.unit}`).join('') || '0s';
}

function lajuBagian(nilai) {
  const s = String(nilai ?? '').trim().toUpperCase().replace(/BPS$/, '').replace(/B$/, '');
  const m = /^(\d+(?:[.,]\d+)?)([GMK]?)$/.exec(s);
  if (!m) return null;
  const angka = Number(m[1].replace(',', '.'));
  if (!Number.isFinite(angka) || angka <= 0) return null;
  const bps = angka * LAJU_FAKTOR[m[2]];
  for (const unit of LAJU_SATUAN) {
    if (bps >= LAJU_FAKTOR[unit] && Math.abs(bps % LAJU_FAKTOR[unit]) < 1e-9) {
      return { amount: bps / LAJU_FAKTOR[unit], unit };
    }
  }
  return { amount: bps, unit: '' };
}

/** Pasangan laju RouterOS ditulis `upload/download`. */
export function ratePasangan(nilai) {
  const bagian = String(nilai ?? '').trim().split('/');
  if (bagian.length !== 2) return null;
  const up = lajuBagian(bagian[0]);
  const down = lajuBagian(bagian[1]);
  return up && down ? { up, down } : null;
}

function lajuTeksBagian(bagian) {
  if (!bagian) return '';
  const n = Number(bagian.amount);
  if (!Number.isFinite(n) || n <= 0) return '';
  const angka = Math.abs(n - Math.round(n)) < 1e-9
    ? String(Math.round(n)) : String(Number(n.toFixed(3)));
  return angka + (bagian.unit || '');
}

/** Susun pasangan laju dari dua kontrol: `upload/download`. */
export function rateTeks(up, down) {
  const a = lajuTeksBagian(up);
  const b = lajuTeksBagian(down);
  return a && b ? `${a}/${b}` : '';
}

/** Balas pesan kesalahan atau null bila field valid. */
export function validasiField(field, nilai) {
  const teks = nilai === null || nilai === undefined ? '' : String(nilai).trim();
  const label = field.label || field.name || t('field.label_fallback');
  if (field.required && !teks) return t('field.required', { field: label });
  if (!teks) return null;

  if (field.type === 'duration' && durasiDetik(teks) === null) {
    return t('field.duration', { field: label });
  }
  if (field.type === 'rate' && !ratePasangan(teks)) {
    return t('field.rate', { field: label });
  }

  if (field.min !== undefined || field.max !== undefined) {
    const angka = Number(teks);
    if (!Number.isFinite(angka)) return t('field.number', { field: label });
    if (field.min !== undefined && angka < Number(field.min)) {
      return t('field.min', { field: label, min: field.min });
    }
    if (field.max !== undefined && angka > Number(field.max)) {
      return t('field.max', { field: label, max: field.max });
    }
  }

  if (field.type === 'ip' && !alamatIpValid(teks)) {
    return t('field.ip', { field: label });
  }
  if (field.type === 'mac' && !macValid(teks)) {
    return t('field.mac', { field: label });
  }
  if (field.pattern && !new RegExp(field.pattern).test(teks)) {
    return t('field.pattern', { field: label });
  }
  return null;
}

export function validasiForm(fields, values) {
  const hasil = {};
  fields.forEach((field, index) => {
    if (!field || field.section) return;
    const pesan = validasiField(field, values ? values[field.name] : undefined);
    if (pesan) hasil[field.name || index] = pesan;
  });
  return hasil;
}
