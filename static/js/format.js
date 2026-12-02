/* ═══════════════════════════════════════════════════════════════════════════
   format.js — format angka, ukuran, dan berkas

   Konvensi kuota: nilai di UI selalu **MB** (1 MB = 1.048.576 byte);
   string kosong berarti "jangan diubah" (null).
   ═══════════════════════════════════════════════════════════════════════════ */

import { getLocale } from './i18n/index.js';

export const MB = 1048576;

export function macNormal(value) {
  const mac = String(value || '').trim().replace(/-/g, ':').toUpperCase();
  return /^(?:[0-9A-F]{2}:){5}[0-9A-F]{2}$/.test(mac) &&
    mac !== '00:00:00:00:00:00' && mac !== 'FF:FF:FF:FF:FF:FF' ? mac : '';
}

/** 12500 -> "Rp 12.500" (id-ID) / "IDR 12,500" (en-US). */
export function rupiah(n, locale) {
  if (n === null || n === undefined || n === '') return 'Rp0';
  return new Intl.NumberFormat(localeTag(locale), {
    style: 'currency', currency: 'IDR', maximumFractionDigits: 0,
  }).format(Number(n));
}

export const rupees = (v) => rupiah(v);

const BULAN_ID = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'];
const BULAN_EN = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const NAMA_BULAN = {
  jan: 0, january: 0, januari: 0,
  feb: 1, february: 1, februari: 1,
  mar: 2, march: 2, maret: 2,
  apr: 3, april: 3,
  mei: 4, may: 4,
  jun: 5, june: 5, juni: 5,
  jul: 6, july: 6, juli: 6,
  agu: 7, aug: 7, august: 7, agustus: 7,
  sep: 8, sept: 8, september: 8,
  okt: 9, oct: 9, october: 9, oktober: 9,
  nov: 10, november: 10,
  des: 11, dec: 11, december: 11, desember: 11,
};
const SATUAN_MEMORI = ['B', 'KiB', 'MiB', 'GiB', 'TiB'];
const UNIT_MEMORI = {
  B: 0, BYTE: 0, BYTES: 0,
  KB: 1, KIB: 1,
  MB: 2, MIB: 2,
  GB: 3, GIB: 3,
  TB: 4, TIB: 4,
};
const dua = (n) => String(n).padStart(2, '0');

/** Petakan kode bahasa pendek ke tag Intl. */
function localeTag(locale) {
  const value = String(locale || getLocale() || 'id').toLowerCase();
  return value.indexOf('en') === 0 ? 'en-US' : 'id-ID';
}

/** Nama bulan sesuai bahasa yang diminta. */
function daftarBulan(locale) {
  return localeTag(locale) === 'en-US' ? BULAN_EN : BULAN_ID;
}

/** Semua tanggal lengkap di UI memakai "DD Mon YYYY HH:MM:SS". */
export function waktuLengkap(tanggal, jam, locale) {
  const namaBulan = daftarBulan(locale);
  let asli = String(tanggal ?? '').trim();
  let waktu = String(jam ?? '').trim();
  if (!waktu && /\s/.test(asli)) {
    const bagian = asli.split(/\s+/);
    asli = bagian.shift();
    waktu = bagian.join(' ');
  }
  if (!asli || asli === '-') return waktu && waktu !== '-' ? waktu : '-';

  let hari = null;
  let bulan = null;
  let tahun = null;
  let m = /^([a-z]{3,9})\/(\d{1,2})\/(\d{4})$/i.exec(asli);
  if (m) {
    const kunci = m[1].toLowerCase();
    if (NAMA_BULAN[kunci] !== undefined) {
      bulan = NAMA_BULAN[kunci];
      hari = Number(m[2]);
      tahun = Number(m[3]);
    }
  }
  if (bulan === null) {
    m = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(asli);
    if (m) {
      tahun = Number(m[1]);
      bulan = Number(m[2]) - 1;
      hari = Number(m[3]);
    }
  }
  if (bulan === null) {
    m = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(asli);
    if (m) {
      bulan = Number(m[1]) - 1;
      hari = Number(m[2]);
      tahun = Number(m[3]);
    }
  }

  const sah = bulan !== null && bulan >= 0 && bulan < 12
    && hari >= 1 && hari <= 31 && tahun >= 1970;
  const tanggalRapi = sah ? dua(hari) + ' ' + namaBulan[bulan] + ' ' + tahun : asli;
  const jamRapi = waktu && waktu !== '-' ? waktu : '';
  return [tanggalRapi, jamRapi].filter(Boolean).join(' ') || '-';
}

/** Byte RouterOS atau teks "256.0MiB" jadi "41 MiB" / "256 MiB". */
export function memoriHuman(nilai) {
  const asli = String(nilai ?? '').trim();
  if (!asli || asli === '-') return asli || '-';
  const m = /^([0-9]+(?:[.,][0-9]+)?)\s*([a-z]*)$/i.exec(asli);
  if (!m) return asli;
  const angka = Number(m[1].replace(',', '.'));
  const kunci = m[2].toUpperCase() || 'B';
  if (!Number.isFinite(angka) || UNIT_MEMORI[kunci] === undefined) return asli;
  let v = angka;
  let i = UNIT_MEMORI[kunci];
  while (v >= 1024 && i < SATUAN_MEMORI.length - 1) { v /= 1024; i++; }
  const angkaRapi = i === 0 || v >= 10 ? Math.round(v) : Number(v.toFixed(1));
  return angkaRapi + ' ' + SATUAN_MEMORI[i];
}

export function mbOf(bytes) {
  return bytes === null || bytes === undefined ? '' : Math.round(bytes / MB);
}

/** "12" → 12 MB dalam byte; kosong → null (jangan diubah). */
export function toBytes(mb) {
  if (mb === '' || mb === null || mb === undefined) return null;
  const n = Number(mb);
  return Number.isFinite(n) ? Math.round(n * MB) : null;
}

export function bytesHuman(n) {
  if (n === null || n === undefined) return '';
  const unit = ['B', 'KB', 'MB', 'GB', 'TB'];
  let v = Number(n), i = 0;
  while (v >= 1024 && i < unit.length - 1) { v /= 1024; i++; }
  return (i === 0 || v >= 10 ? Math.round(v) : v.toFixed(1)) + ' ' + unit[i];
}

const FAKTOR_LAJU = { G: 1e9, M: 1e6, K: 1e3, '': 1 };

function angkaLaju(n) {
  if (Math.abs(n - Math.round(n)) < 1e-9) return String(Math.round(n));
  return String(Number(n.toFixed(3)));
}

/**
 * Rate RouterOS ("3M", "512k", "5000000", "1Gb") jadi satuan laju yang jelas.
 * Beda dengan memori: k/M/G di sini memakai 1000, bukan 1024, dan hasilnya
 * memakai Kbps/Mbps/Gbps supaya tidak lagi tampak seperti KB/MB/GB.
 */
export function rateHuman(nilai) {
  let s = String(nilai ?? '').trim().toUpperCase();
  if (!s) return '';
  if (s.endsWith('B')) s = s.slice(0, -1);
  const m = /^([0-9]+(?:[.,][0-9]+)?)([GMK]?)$/.exec(s);
  if (!m) return '';
  const angka = Number(m[1].replace(',', '.'));
  if (!Number.isFinite(angka) || angka <= 0) return '';
  const bps = angka * FAKTOR_LAJU[m[2]];
  if (bps >= 1e9) return angkaLaju(bps / 1e9) + ' Gbps';
  if (bps >= 1e6) return angkaLaju(bps / 1e6) + ' Mbps';
  if (bps >= 1e3) return angkaLaju(bps / 1e3) + ' Kbps';
  return angkaLaju(bps) + ' bps';
}

/** `max-limit` RouterOS adalah `upload/download` dari sisi target. */
export function limitPasangan(nilai) {
  const bagian = String(nilai ?? '').split('/');
  if (bagian.length !== 2) return null;
  const up = rateHuman(bagian[0]);
  const down = rateHuman(bagian[1]);
  return up && down ? { up, down } : null;
}

/** RouterOS memakai "yes"/"no". */
export const isOff = (v) => v === 'yes';

/** Untuk field yang bisa berupa boolean JSON atau "yes"/"true" RouterOS. */
export const truthy = (v) => v === true || v === 'yes' || v === 'true';

/** CSV siap buka di Excel: BOM + akhir baris CRLF. */
export function csvText(header, rows) {
  const esc = (v) => '"' + String(v === null || v === undefined ? '' : v).replace(/"/g, '""') + '"';
  const lines = [header.map(esc).join(',')];
  for (const r of rows) lines.push(r.map(esc).join(','));
  return '\ufeff' + lines.join('\r\n');
}

/** Nama berkas: 2026-10-20 */
export function tanggalHari() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, '0');
  return d.getFullYear() + '-' + p(d.getMonth() + 1) + '-' + p(d.getDate());
}

/**
 * Akhir masa aktif voucher ZhaaMon → detik epoch, atau null.
 *
 * Skema di router: `on-login` profil menulis komentar
 * `ZHAAEXP=<w>wd<d><HH>:<MM>:<SS>` (format `:tostr` timestamp RouterOS =
 * minggu + hari sejak 1970, lalu jam). Scheduler `ZhaaMon-Voucher-Expiry`
 * membaca kembali nilai ini dan menonaktifkan user yang sudah lewat.
 */
export function zhaaexpEpoch(comment) {
  const m = /^ZHAAEXP=(\d+)w(?:(\d+)d)?(\d+):(\d+):(\d+)/.exec(comment || '');
  if (!m) return null;
  const weeks = +m[1];
  const days = m[2] ? +m[2] : 0;
  return ((weeks * 7 + days) * 86400) + (+m[3] * 3600) + (+m[4] * 60) + (+m[5]);
}

/** Komentar mengandung penanda ZHAAEXP dari skrip on-login hotspot (voucher sudah pernah dipakai login). */
export function hasZhaaExp(comment) {
  return /ZHAAEXP=/i.test(comment || '');
}

/** Epoch -> "21 Okt 2026 14:47:09" (jam lokal perangkat). */
export function jamTanggal(epoch, locale) {
  if (epoch === null || epoch === undefined || epoch === '') return '-';
  const d = new Date(epoch * 1000);
  if (!Number.isFinite(d.getTime())) return '-';
  const namaBulan = daftarBulan(locale);
  return dua(d.getDate()) + ' ' + namaBulan[d.getMonth()] + ' ' + d.getFullYear()
    + ' ' + dua(d.getHours()) + ':' + dua(d.getMinutes()) + ':' + dua(d.getSeconds());
}
