import test from 'node:test';
import assert from 'node:assert/strict';

class Elemen {
  constructor(tag) {
    this.tagName = String(tag).toUpperCase();
    this.children = [];
    this.attrs = {};
    this.dataset = {};
    this.style = {};
    this.listeners = {};
    this.className = '';
    this.textContent = '';
    this._value = '';
    this.nodeType = 1;
    this.classList = {
      contains: (nama) => this.className.split(' ').includes(nama),
      add: (nama) => { if (!this.classList.contains(nama)) this.className += ' ' + nama; },
    };
  }

  setAttribute(kunci, nilai) {
    if (kunci === 'class') this.className = String(nilai);
    else if (kunci === 'value') this.value = nilai;
    else {
      this.attrs[kunci] = String(nilai);
      if (kunci === 'type') this.type = String(nilai);
    }
  }

  getAttribute(kunci) {
    return this.attrs[kunci];
  }

  get value() { return this._value; }
  set value(nilai) { this._value = nilai === null || nilai === undefined ? '' : String(nilai); }

  append(...anak) {
    for (const item of anak) {
      if (item === null || item === undefined || item === false) continue;
      if (Array.isArray(item)) { this.append(...item); continue; }
      if (item.nodeType) this.children.push(item);
      else {
        const teks = new Elemen('#text');
        teks.textContent = String(item);
        this.children.push(teks);
      }
    }
  }

  replaceChildren(...anak) {
    this.children = [];
    this.append(...anak);
  }

  addEventListener(tipe, fn) {
    if (!this.listeners[tipe]) this.listeners[tipe] = [];
    this.listeners[tipe].push(fn);
  }

  dispatch(tipe) {
    for (const fn of this.listeners[tipe] || []) fn({ target: this });
  }
}

function cari(el, tag, hasil = []) {
  for (const anak of el.children || []) {
    if (anak.tagName === tag) hasil.push(anak);
    cari(anak, tag, hasil);
  }
  return hasil;
}

globalThis.document = {
  createElement: (tag) => new Elemen(tag),
  createElementNS: (_ns, tag) => new Elemen(tag),
  createTextNode: (teks) => {
    const el = new Elemen('#text');
    el.textContent = String(teks);
    return el;
  },
};

const { controlValue, createControl } = await import('./field.js');

test('kontrol durasi merakit nilai RouterOS dari angka dan satuan', () => {
  const { kontrol } = createControl({ name: 'validity', type: 'duration' }, '6h');
  assert.equal(controlValue(kontrol), '6h');

  const angka = cari(kontrol, 'INPUT');
  angka[0].value = '2';
  angka[0].dispatch('input');
  assert.equal(controlValue(kontrol), '2h');

  const pilih = cari(kontrol, 'SELECT');
  pilih[0].value = 'm';
  pilih[0].dispatch('change');
  assert.equal(controlValue(kontrol), '2m');

  kontrol.value = '1d02:03:04';
  assert.equal(controlValue(kontrol), '1d2h3m4s');
  assert.equal(cari(kontrol, 'BUTTON').length, 0);
});

test('kontrol laju menampilkan unduh/unggah dan menyimpan unggah/unduh', () => {
  const { kontrol } = createControl({ name: 'rate_limit', type: 'rate' }, '2M/10M');
  assert.equal(controlValue(kontrol), '2M/10M');

  const angka = cari(kontrol, 'INPUT');
  angka[0].value = '5';
  angka[0].dispatch('input');
  assert.equal(controlValue(kontrol), '2M/5M');

  kontrol.value = '1G/512K';
  assert.equal(controlValue(kontrol), '1G/512K');
});
