// Periksa kesamaan katalog dan sisa literal UI di luar katalog.
// Batched dipakai Fase 5 supaya tiap layar bisa diverifikasi sendiri.
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';

export function placeholdersOf(text) {
  return [...String(text).matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();
}

export function compareCatalogs(indonesian, english) {
  const problems = [];
  const kiri = Object.keys(indonesian).sort();
  const kanan = Object.keys(english).sort();

  for (const key of kiri) {
    if (!Object.hasOwn(english, key)) problems.push(`key tidak ada di en: ${key}`);
  }
  for (const key of kanan) {
    if (!Object.hasOwn(indonesian, key)) problems.push(`key tidak ada di id: ${key}`);
  }
  for (const key of kiri.filter((k) => Object.hasOwn(english, k))) {
    const a = placeholdersOf(indonesian[key]).join(',');
    const b = placeholdersOf(english[key]).join(',');
    if (a !== b) problems.push(`placeholder beda: ${key} (id: ${a || 'kosong'}, en: ${b || 'kosong'})`);
  }
  return problems;
}

/** Key yang ditulis lebih dari sekali di sumber katalog. */
export function duplicatesInSource(source, allowed = {}) {
  const keys = [...String(source).matchAll(/^\s*(['"])(.+?)\1\s*:/gm)].map((m) => m[2]);
  const seen = new Set();
  const found = [];
  for (const key of keys) {
    if (seen.has(key)) {
      if (!found.includes(key) && !Object.hasOwn(allowed, key)) found.push(key);
    } else {
      seen.add(key);
    }
  }
  return found;
}

const POLA_TEKNIS = [
  /^btn(\s|$)/,
  /^state(\s|$)/,
  /^(no-print|toolbar|card-title|setup-tools|form-grid|skeleton-bar|warn-box|kv-|data-note|check print|icon-btn)/,
  /^(opacity|width=|height=|href=|text=|class=|style=|type=|title=|placeholder=|value=)/,
  /^[mM][0-9]/,
  /^HTTP\s/,
  /^ZhaaMon\s*-\s*$/,
  /^[A-Za-z]+\s+[A-Za-z]+\s*:\s*$/,
];

const TEKNIS_TEPAT = new Set([
  'noopener noreferrer',
  'LIMIT SYNC',
  'DD Mon YYYY HH:MM:SS',
  'IDR 12,500',
  'Rp 12.500',
  'jangan diubah',
]);

/** Teks yang masih memakai huruf dan spasi serta tidak tampak seperti kode. */
function tampakSepertiUi(value) {
  const teks = value.trim();
  if (teks.split(/\s+/).length < 2) return false;
  if (/[{}()=<>|\\`]/.test(teks)) return false;
  if (/^\d/.test(teks)) return false;
  if (TEKNIS_TEPAT.has(teks)) return false;
  return !POLA_TEKNIS.some((pola) => pola.test(teks));
}

/** Komentar tidak memuat teks UI yang dirender, jadi dikosongkan sebelum scan. */
function tanpaKomentar(source) {
  return String(source)
    .replace(/\/\*[\s\S]*?\*\//g, (bagian) => bagian.replace(/[^\n]/g, ' '))
    .replace(/\/\/[^\n]*/g, '');
}

/** Literal UI panjang yang belum masuk katalog dan tidak dikecualikan. */
export function longLiteralsIn(source, allowed = []) {
  const daftar = Array.isArray(allowed) ? allowed : [];
  const dikecualikan = new Set(daftar.map((item) => (typeof item === 'string' ? item : item.value)));
  const teks = tanpaKomentar(source);
  const hasil = [];
  let baris = 1;
  let indeks = 0;
  const re = /(['"])([A-Za-z][^'"\n]{4,})\1/g;
  for (const cocok of teks.matchAll(re)) {
    baris += teks.slice(indeks, cocok.index).split('\n').length - 1;
    indeks = cocok.index;
    const nilai = cocok[2];
    if (dikecualikan.has(nilai) || !tampakSepertiUi(nilai)) continue;
    if (!hasil.some((item) => item.value === nilai)) hasil.push({ value: nilai, line: baris });
  }
  return hasil;
}

export const BATCH_TARGETS = {
  1: [
    'static/index.html',
    'static/js/app.js',
    'static/js/nav.js',
    'static/js/routes.js',
    'static/js/routers.js',
    'static/js/locale.js',
    'static/js/ui/bits.js',
    'static/js/ui/dialog.js',
    'static/js/ui/field.js',
    'static/js/ui/list.js',
    'static/js/ui/toast.js',
    'static/js/ui/cards.js',
    'static/js/ui/table.js',
    'static/js/ui/components/button.js',
    'static/js/ui/components/cards.js',
    'static/js/ui/components/collection.js',
    'static/js/ui/components/navigation.js',
    'static/js/ui/components/page.js',
    'static/js/ui/components/table.js',
    'static/js/ui/logic/field-logic.js',
    'static/js/ui/logic/navigation-logic.js',
    'static/js/pages/common.js',
    'static/js/pages/about.js',
    'static/js/pages/routers.js',
  ],
  2: [
    'static/js/pages/profiles.js',
    'static/js/pages/vouchers.js',
    'static/js/pages/print.js',
  ],
  3: [
    'static/js/pages/users.js',
    'static/js/pages/active.js',
    'static/js/pages/binding.js',
    'static/js/pages/queues.js',
    'static/js/pages/log.js',
  ],
  4: [
    'static/js/pages/ntp-client.js',
    'static/js/pages/scheduler.js',
    'static/js/pages/scripts.js',
    'static/js/pages/dashboard.js',
    'static/js/ui/zhaamon-setup.js',
  ],
};

/** Semua berkas produksi yang memang boleh memuat teks UI. */
export const ALL_TARGETS = [
  ...new Set(Object.values(BATCH_TARGETS).flat()),
  'static/js/api.js',
  'static/js/format.js',
  'static/js/state.js',
  'static/js/native.js',
  'static/js/theme.js',
  'static/js/dom.js',
];

async function allowRules() {
  try {
    const teks = await readFile(new URL('./allow-duplicates.json', import.meta.url), 'utf8');
    const isi = JSON.parse(teks);
    if (!isi || typeof isi !== 'object' || Array.isArray(isi)) return { duplicates: {}, literals: [] };
    const duplikat = isi.duplicateKeys && typeof isi.duplicateKeys === 'object'
      ? isi.duplicateKeys : isi;
    return {
      duplicates: duplikat,
      literals: Array.isArray(isi.literals) ? isi.literals : [],
    };
  } catch {
    return { duplicates: {}, literals: [] };
  }
}

async function sourceOf(locale) {
  return readFile(new URL(`../static/js/i18n/${locale}.js`, import.meta.url), 'utf8');
}

async function main() {
  const argumen = process.argv.slice(2).find((a) => a.startsWith('--batch='));
  const batch = argumen ? Number(argumen.split('=')[1]) : null;
  const targets = batch === null
    ? ALL_TARGETS
    : BATCH_TARGETS[batch];
  if (!targets) {
    console.error(`FAIL batch tidak dikenal: ${argumen}`);
    process.exitCode = 1;
    return;
  }

  let id;
  let en;
  try {
    id = await import('../static/js/i18n/id.js');
    en = await import('../static/js/i18n/en.js');
  } catch {
    console.log('SKIP katalog i18n belum ada, pemeriksaan key dimulai saat fase 4');
    return;
  }

  const problems = compareCatalogs(id.id, en.en);
  const aturan = await allowRules();
  for (const locale of ['id', 'en']) {
    try {
      const sumber = await sourceOf(locale);
      for (const key of duplicatesInSource(sumber, aturan.duplicates)) {
        problems.push(`key ganda di ${locale}.js: ${key}`);
      }
    } catch {
      problems.push(`sumber ${locale}.js tidak dapat dibaca`);
    }
  }

  for (const relasi of targets) {
    try {
      const sumber = await readFile(new URL(`../${relasi}`, import.meta.url), 'utf8');
      for (const temuan of longLiteralsIn(sumber, aturan.literals)) {
        problems.push(`literal UI tersisa di ${relasi}:${temuan.line}: ${JSON.stringify(temuan.value)}`);
      }
    } catch {
      problems.push(`berkas tidak dapat dibaca: ${relasi}`);
    }
  }

  for (const problem of problems) console.error(`FAIL ${problem}`);
  if (problems.length > 0) process.exitCode = 1;
  else console.log(`PASS katalog sejajar dan literal UI bersih${batch === null ? '' : ` pada batch ${batch}`}`);
}

const dipanggilLangsung =
  process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href;
if (dipanggilLangsung) await main();
