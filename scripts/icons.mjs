/* ═══════════════════════════════════════════════════════════════════════════
   scripts/icons.mjs

   Hasilkan dan periksa sprite ikon Lucide di static/index.html.
   Nama sprite tidak diubah supaya pemanggil lama tetap bekerja.
   Sumber: paket npm lucide-static (ISC). Tanpa CDN atau permintaan jaringan
   saat aplikasi dipakai, termasuk di WebView Android.
   ═══════════════════════════════════════════════════════════════════════════ */

import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const akar = join(dirname(fileURLToPath(import.meta.url)), '..');
const berkasHtml = join(akar, 'static/index.html');
const mulai = '<!-- icons:start -->';
const selesai = '<!-- icons:end -->';
const atribut =
  'viewBox="0 0 24 24" fill="none" stroke="currentColor" ' +
  'stroke-width="2" stroke-linecap="round" stroke-linejoin="round"';

/** Nama sprite -> nama ikon Lucide. Hanya ikon yang dipakai antarmuka. */
const IKON = Object.freeze({
  activity: 'activity',
  alert: 'triangle-alert',
  check: 'check',
  'chevron-down': 'chevron-down',
  'chevron-left': 'chevron-left',
  'chevron-right': 'chevron-right',
  clock: 'clock',
  code: 'code',
  cookie: 'cookie',
  copy: 'copy',
  dashboard: 'layout-dashboard',
  database: 'database',
  device: 'smartphone',
  download: 'download',
  globe: 'globe',
  info: 'info',
  link: 'link',
  list: 'list',
  log: 'file-text',
  moon: 'moon',
  more: 'ellipsis',
  network: 'network',
  pencil: 'pencil',
  phone: 'phone',
  play: 'play',
  plug: 'plug',
  plus: 'plus',
  printer: 'printer',
  refresh: 'refresh-cw',
  server: 'server',
  share: 'share-2',
  sliders: 'sliders-horizontal',
  sort: 'arrow-up-down',
  stop: 'square',
  sun: 'sun',
  ticket: 'ticket',
  trash: 'trash-2',
  users: 'users',
  wifi: 'wifi',
  x: 'x'
});

function daftarBerkas(dir) {
  const hasil = [];
  for (const entri of readdirSync(dir, { withFileTypes: true })) {
    const jalur = join(dir, entri.name);
    if (entri.isDirectory()) hasil.push(...daftarBerkas(jalur));
    else if (/\.(js|html)$/.test(entri.name)) hasil.push(jalur);
  }
  return hasil;
}

/** Ambil bentuk anak SVG Lucide. Anak tidak boleh mengubah fill atau stroke. */
function bentukLucide(namaLucide) {
  const jalur = join(akar, 'node_modules/lucide-static/icons', namaLucide + '.svg');
  let teks;
  try {
    teks = readFileSync(jalur, 'utf8');
  } catch (e) {
    throw new Error('Ikon Lucide tidak ditemukan: ' + namaLucide + '. Jalankan npm install.');
  }
  const isi = teks.match(/<svg\b[^>]*>([\s\S]*?)<\/svg>/);
  if (!isi) throw new Error('SVG Lucide tidak valid: ' + namaLucide);
  const garis = isi[1].split('\n').map((s) => s.trim()).filter(Boolean);
  if (!garis.length) throw new Error('SVG Lucide kosong: ' + namaLucide);
  for (const g of garis) {
    if (!/^<(path|circle|rect|line|ellipse|polyline|polygon)\b/.test(g)) {
      throw new Error('Bentuk SVG tidak dikenal pada ' + namaLucide + ': ' + g);
    }
    if (/\s(?:fill|stroke)=/.test(g)) {
      throw new Error('Anak SVG tidak boleh menimpa fill/stroke: ' + namaLucide);
    }
  }
  return garis;
}

function spriteDariLucide() {
  const baris = [];
  for (const [nama, lucide] of Object.entries(IKON)) {
    baris.push('    <symbol id="i-' + nama + '" ' + atribut + '>');
    for (const g of bentukLucide(lucide)) baris.push('      ' + g);
    baris.push('    </symbol>');
  }
  return baris.join('\n');
}

function gantiSprite(teks, isi) {
  const a = teks.indexOf(mulai);
  const b = teks.indexOf(selesai);
  if (a < 0 || b < 0 || b < a) {
    throw new Error('Penanda sprite tidak ditemukan di static/index.html');
  }
  const awal = teks.slice(0, a);
  const akhir = teks.slice(b + selesai.length);
  return awal + mulai + '\n' + isi + '\n  ' + selesai + akhir;
}

function periksaSprite(teks) {
  const symbol = [...teks.matchAll(/<symbol id="i-([a-z0-9-]+)"([^>]*)>/g)];
  const id = symbol.map((m) => m[1]);
  if (new Set(id).size !== id.length) throw new Error('ID sprite ikon ganda');
  for (const m of symbol) {
    if (!m[2].includes('viewBox="0 0 24 24"') ||
        !m[2].includes('fill="none"') ||
        !m[2].includes('stroke="currentColor"') ||
        !m[2].includes('stroke-width="2"')) {
      throw new Error('Atribut ikon tidak sesuai untuk #i-' + m[1]);
    }
  }
  if (id.length !== Object.keys(IKON).length) {
    throw new Error('Jumlah symbol tidak sama dengan daftar ikon: ' + id.length);
  }
}

function periksaPemakaian() {
  const referensi = new Set();
  const literal = new Set();
  for (const jalur of daftarBerkas(join(akar, 'static'))) {
    const teks = readFileSync(jalur, 'utf8');
    for (const m of teks.matchAll(/#i-([a-z][a-z0-9-]*)/g)) referensi.add(m[1]);
    for (const m of teks.matchAll(/\b(?:icon|withIcon|iconBtn)\(\s*['"]([a-z][a-z0-9-]*)['"]/g)) {
      referensi.add(m[1]);
    }
    for (const m of teks.matchAll(/\biconName:\s*['"]([a-z][a-z0-9-]*)['"]/g)) {
      referensi.add(m[1]);
    }
    for (const m of teks.matchAll(/['"]([a-z][a-z0-9-]*)['"]/g)) literal.add(m[1]);
    if (/[\u{1F000}-\u{1FAFF}\u{2600}-\u{27BF}]/u.test(teks)) {
      throw new Error('Emoji ditemukan di antarmuka: ' + jalur);
    }
  }
  for (const nama of referensi) {
    if (!Object.hasOwn(IKON, nama)) throw new Error('Ikon tidak terdaftar: ' + nama);
  }
  for (const nama of Object.keys(IKON)) {
    if (!referensi.has(nama) && !literal.has(nama)) {
      throw new Error('Ikon tidak dipakai: ' + nama);
    }
  }
}

/** Ukuran ikon memakai token. Ikon keadaan kosong boleh lebih besar. */
function periksaUkuran() {
  const css = readFileSync(join(akar, 'static/app.css'), 'utf8');
  for (const [nama, nilai] of [
    ['--icon', '1rem'],
    ['--icon-lg', '1.125rem'],
    ['--icon-nav', '1.25rem']
  ]) {
    if (!css.includes(nama + ': ' + nilai + ';')) {
      throw new Error('Token ukuran ikon tidak sesuai: ' + nama);
    }
  }
  for (const baris of css.split('\n')) {
    if (!/(^|[\s,{])\.icon(?=[\s,{:])/.test(baris) || baris.includes('.state .icon')) continue;
    if (/(?:width|height):\s*[0-9.]+(?:rem|em|px)/.test(baris)) {
      throw new Error('Ukuran ikon tidak memakai token: ' + baris.trim());
    }
  }
}

const lama = readFileSync(berkasHtml, 'utf8');
const isi = spriteDariLucide();
const baru = gantiSprite(lama, isi);
periksaSprite(baru);
periksaPemakaian();
periksaUkuran();

if (process.argv.includes('--check')) {
  if (baru !== lama) {
    throw new Error('Sprite berbeda dari hasil Lucide. Jalankan npm run icons:build.');
  }
  console.log('PASS sprite cocok dengan Lucide, ' + Object.keys(IKON).length + ' ikon, tanpa emoji.');
} else {
  writeFileSync(berkasHtml, baru);
  console.log('PASS sprite Lucide ditulis ke static/index.html (' + Object.keys(IKON).length + ' ikon).');
}
