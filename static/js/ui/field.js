/* ═══════════════════════════════════════════════════════════════════════════
   ui/field.js - komponen field formulir

   Satu sumber markup untuk semua field: label, kontrol, hint, catatan, dan
   tombol aksi. Dipakai dialog (openForm) maupun form langsung di halaman.
   Dengan begitu lebar, jarak, dan perilaku responsifnya selalu sama.

   Kontrol majemuk (durasi dan laju) juga dibuat di sini, supaya pengguna tidak
   pernah mengetik "6h" atau "10M/10M" dengan tangan.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon } from '../dom.js';
import { t } from '../i18n/index.js';
import {
  durasiDetik, durasiFaktor, durasiSatuBagian, durasiTeks,
  rapikanLebar, ratePasangan, rateTeks,
} from './logic/field-logic.js';

export { rapikanLebar };

const UNIT_DURASI = [
  ['s', 'unit.second'],
  ['m', 'unit.minute'],
  ['h', 'unit.hour'],
  ['d', 'unit.day'],
  ['w', 'unit.week'],
];

const UNIT_LAJU = [
  ['', 'unit.bps'],
  ['K', 'unit.kbps'],
  ['M', 'unit.mbps'],
  ['G', 'unit.gbps'],
];

const punya = (obj, kunci) => Object.prototype.hasOwnProperty.call(obj, kunci);
const isCheckbox = (el) => !!el && el.tagName === 'INPUT' && el.type === 'checkbox';

/**
 * Satu field formulir.
 *
 * Bentuk objek (disarankan):
 *   Field({ label, id, control, hint, note, action, wide, className })
 *
 * Bentuk lama tetap didukung:
 *   Field('Label', 'id', control, 'hint')
 *
 * `action` = { label, onClick } -> tombol kecil di kanan label.
 */
export function Field(opts, id, control, hint) {
  const f = (opts && typeof opts === 'object' && !opts.nodeType)
    ? opts
    : { label: opts, id, control, hint };
  const checkbox = isCheckbox(f.control);

  const label = checkbox ? null : (f.action
    ? h('div', { class: 'field-head' },
      h('label', { for: f.id, text: f.label }),
      h('button', {
        class: 'btn outline sm', type: 'button',
        text: f.action.label,
        onclick: () => f.action.onClick(),
      }))
    : h('label', { for: f.id, text: f.label }));

  const isi = checkbox
    ? h('label', { class: 'check' }, f.control, h('span', { text: f.hint || f.label }))
    : f.control;

  return h('div', {
    class: 'field' + (f.wide ? ' wide' : '') +
      (checkbox ? ' field-check' : '') +
      (f.className ? ' ' + f.className : ''),
  },
  label,
  isi,
  (!checkbox && f.hint) ? h('span', { class: 'hint', text: f.hint }) : null,
  f.note ? h('div', { class: 'field-note' }, icon('info'), h('span', { text: f.note })) : null);
}

/** Judul kelompok field dipakai sebagai pemisah visual. */
export function formSection(title, hint) {
  return h('div', { class: 'form-section' },
    h('span', { class: 'form-section-title', text: title }),
    hint ? h('span', { class: 'form-section-hint', text: hint }) : null);
}

/** Aturan penyeimbang kisi kini berasal dari lapisan logika. */

/** Kisi field responsif; otomatis merapikan jumlah field ganjil. */
export function FormGrid(fields, className) {
  const grid = h('div', { class: 'form-grid' + (className ? ' ' + className : '') });
  for (const f of rapikanLebar(fields)) {
    grid.append(f.section ? formSection(f.section, f.sectionHint) : Field(f));
  }
  return grid;
}

function bentukPasangan(amount, unit, id, label, satuan, step = '1') {
  const angka = h('input', {
    id, type: 'number', min: '0', step,
    inputmode: 'numeric', autocomplete: 'off',
    value: amount === null || amount === undefined ? '' : String(amount),
    'aria-label': label,
  });
  const pilihSatuan = h('select', { 'aria-label': label });
  for (const [nilai, kunci] of satuan) {
    pilihSatuan.append(h('option', { value: nilai, text: t(kunci) }));
  }
  pilihSatuan.value = unit || satuan[0][0];
  return {
    el: h('div', { class: 'combo-pair' }, angka, pilihSatuan),
    angka,
    satuan: pilihSatuan,
  };
}

/** Durasi disusun dari satu pasangan angka + satuan, bukan dari teks manual. */
export function createDurationControl(f, nilai) {
  const id = 'f-' + f.name;
  const awal = String(nilai ?? '').trim();
  const detik = awal ? durasiDetik(awal) : null;
  const bagian = durasiSatuBagian(detik, f.defaultUnit || 'h');
  const pas = bentukPasangan(bagian.amount, bagian.unit, id, t(f.labelKey || f.label || f.name), UNIT_DURASI);
  const pratinjau = h('span', { class: 'combo-preview' });
  const kontrol = h('div', {
    class: ['combo-control', 'duration-control'].join(' '), id: id + '-control',
  }, h('div', { class: 'combo-pairs' }, pas.el), pratinjau);

  function perbarui() {
    const angka = Number(pas.angka.value);
    const total = Number.isFinite(angka) && angka > 0 ? angka * durasiFaktor(pas.satuan.value) : 0;
    const teks = total > 0 ? durasiTeks(total) : '';
    kontrol.dataset.value = teks;
    pratinjau.textContent = teks ? t('form.duration.preview', { value: teks }) : '';
  }

  function isiUlang(nilaiBaru) {
    const detikBaru = durasiDetik(String(nilaiBaru ?? '').trim());
    const b = durasiSatuBagian(detikBaru, f.defaultUnit || 'h');
    pas.angka.value = b.amount === '' ? '' : String(b.amount);
    pas.satuan.value = b.unit || f.defaultUnit || 'h';
    perbarui();
  }

  pas.angka.addEventListener('input', perbarui);
  pas.satuan.addEventListener('change', perbarui);
  perbarui();

  Object.defineProperty(kontrol, 'value', {
    get: () => kontrol.dataset.value || '',
    set: (v) => isiUlang(v),
  });
  return { kontrol, id };
}

/** Laju ditampilkan sebagai unduh/unggah, disimpan sebagai unggah/unduh. */
export function createRateControl(f, nilai) {
  const id = 'f-' + f.name;
  const awal = ratePasangan(nilai) || {
    up: { amount: '', unit: 'M' },
    down: { amount: '', unit: 'M' },
  };
  const bawah = bentukPasangan(
    awal.down.amount, awal.down.unit || 'M', id, t('form.rate.download'), UNIT_LAJU, 'any');
  const atas = bentukPasangan(
    awal.up.amount, awal.up.unit || 'M', id + '-up', t('form.rate.upload'), UNIT_LAJU, 'any');
  const pratinjau = h('span', { class: 'combo-preview' });
  const kontrol = h('div', { class: ['combo-control', 'rate-control'].join(' '), id: id + '-control' },
    h('div', { class: 'combo-pairs' },
      h('div', { class: 'combo-pair-wrap' },
        h('span', { class: 'combo-label', text: t('form.rate.download') }), bawah.el),
      h('div', { class: 'combo-pair-wrap' },
        h('span', { class: 'combo-label', text: t('form.rate.upload') }), atas.el)),
    pratinjau);

  function perbarui() {
    const teks = rateTeks(
      { amount: atas.angka.value, unit: atas.satuan.value },
      { amount: bawah.angka.value, unit: bawah.satuan.value });
    kontrol.dataset.value = teks;
    pratinjau.textContent = teks ? t('form.rate.preview', { value: teks }) : '';
  }

  for (const pas of [atas, bawah]) {
    pas.angka.addEventListener('input', perbarui);
    pas.satuan.addEventListener('change', perbarui);
  }
  perbarui();

  Object.defineProperty(kontrol, 'value', {
    get: () => kontrol.dataset.value || '',
    set: (v) => {
      const pasangan = ratePasangan(v) || {
        up: { amount: '', unit: 'M' }, down: { amount: '', unit: 'M' },
      };
      atas.angka.value = pasangan.up.amount;
      atas.satuan.value = pasangan.up.unit || 'M';
      bawah.angka.value = pasangan.down.amount;
      bawah.satuan.value = pasangan.down.unit || 'M';
      perbarui();
    },
  });
  return { kontrol, id };
}

/**
 * Buat kontrol form dari spesifikasi field.
 * Mengembalikan { kontrol, id }. Id dipakai untuk atribut `for` label.
 */
export function createControl(f, value) {
  const id = 'f-' + f.name;
  if (f.type === 'duration') return createDurationControl(f, value);
  if (f.type === 'rate') return createRateControl(f, value);

  let kontrol;
  if (f.type === 'select') {
    kontrol = h('select', { id, name: f.name });
    for (const o of (f.options || [])) {
      kontrol.append(h('option', { value: o.value, text: o.label }));
    }
    kontrol.value = value === null || value === undefined ? '' : String(value);
  } else if (f.type === 'checkbox') {
    kontrol = h('input', { id, name: f.name, type: 'checkbox' });
    kontrol.checked = !!value;
  } else if (f.type === 'textarea') {
    kontrol = h('textarea', {
      id, name: f.name, class: 'ta',
      placeholder: f.placeholder || '', rows: f.rows || 10,
    });
    // Nilai lewat properti (atribut `value` tidak berlaku untuk textarea).
    kontrol.value = value === null || value === undefined ? '' : String(value);
  } else {
    kontrol = h('input', {
      id, name: f.name, type: f.type || 'text',
      value: value === null || value === undefined ? '' : String(value),
      placeholder: f.placeholder || '', min: f.min, max: f.max, step: f.step,
      inputmode: f.inputmode, autocomplete: 'off',
    });
  }
  if (f.required && kontrol.tagName !== 'DIV') kontrol.required = true;
  return { kontrol, id };
}

/** Satu pembaca nilai untuk semua jenis kontrol, termasuk kontrol majemuk. */
export function controlValue(kontrol) {
  if (!kontrol) return '';
  if (isCheckbox(kontrol)) return kontrol.checked;
  return kontrol.value;
}

/**
 * Bangun sekumpulan field dari spesifikasi yang sama untuk dialog dan halaman.
 * Mengembalikan { inputs, specs, grid } supaya pemanggil bisa memakai kontrol
 * langsung tanpa membuat <input>/<select> sendiri.
 */
export function buildFieldControls(fields, values = {}) {
  const inputs = {};
  const specs = [];
  for (const f of fields || []) {
    if (!f || f.section) { specs.push(f); continue; }
    const nilai = punya(values, f.name)
      ? values[f.name]
      : (f.value === undefined ? '' : f.value);
    const { kontrol, id } = createControl(f, nilai);
    inputs[f.name] = kontrol;
    specs.push({
      ...f,
      id,
      control: kontrol,
      action: f.action
        ? { label: f.action.label, onClick: () => f.action.onClick(inputs) }
        : null,
    });
  }
  return { inputs, specs, grid: FormGrid(specs) };
}
