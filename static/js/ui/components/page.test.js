import test from 'node:test';
import assert from 'node:assert/strict';

class Elemen {
  constructor(tag) {
    this.tagName = String(tag).toUpperCase();
    this.nodeType = 1;
    this.className = '';
    this.textContent = '';
    this.dataset = {};
    this.style = {};
    this.attrs = {};
    this.children = [];
    this.parentNode = null;
    this.listeners = {};
    this.classList = {
      contains: (nama) => this.className.split(' ').includes(nama),
      add: (nama) => { if (!this.classList.contains(nama)) this.className += ' ' + nama; },
    };
  }

  setAttribute(kunci, nilai) {
    if (kunci === 'class') this.className = String(nilai);
    else this.attrs[kunci] = String(nilai);
  }

  getAttribute(kunci) {
    return this.attrs[kunci];
  }

  append(...anak) {
    for (const item of anak) {
      if (item === null || item === undefined || item === false) continue;
      if (Array.isArray(item)) { this.append(...item); continue; }
      if (!item.nodeType) {
        const teks = new Elemen('#text');
        teks.nodeType = 3;
        teks.textContent = String(item);
        item = teks;
      }
      if (item.parentNode) item.parentNode.removeChild(item);
      item.parentNode = this;
      this.children.push(item);
    }
  }

  insertBefore(baru, referensi) {
    const indeks = this.children.indexOf(referensi);
    if (baru.parentNode) baru.parentNode.removeChild(baru);
    baru.parentNode = this;
    if (indeks < 0) this.children.push(baru);
    else this.children.splice(indeks, 0, baru);
    return baru;
  }

  removeChild(anak) {
    const indeks = this.children.indexOf(anak);
    if (indeks >= 0) this.children.splice(indeks, 1);
    anak.parentNode = null;
    return anak;
  }

  remove() {
    if (this.parentNode) this.parentNode.removeChild(this);
  }

  querySelector(pemilih) {
    const kelas = pemilih.startsWith('.') ? pemilih.slice(1) : null;
    for (const anak of this.children) {
      if (anak.nodeType !== 1) continue;
      if (kelas ? anak.classList.contains(kelas) : anak.tagName === pemilih.toUpperCase()) return anak;
      const temuan = anak.querySelector(pemilih);
      if (temuan) return temuan;
    }
    return null;
  }

  addEventListener(tipe, fn) {
    if (!this.listeners[tipe]) this.listeners[tipe] = [];
    this.listeners[tipe].push(fn);
  }
}

globalThis.document = {
  createElement: (tag) => new Elemen(tag),
  createElementNS: (_ns, tag) => new Elemen(tag),
  createTextNode: (teks) => {
    const el = new Elemen('#text');
    el.nodeType = 3;
    el.textContent = String(teks);
    return el;
  },
};

const { wrapPageCards } = await import('./page.js');

test('wrapPageCards membungkus anak tanpa memindahkan induk ke dalam dirinya', () => {
  const page = new Elemen('section');
  page.className = 'page';
  const head = new Elemen('div');
  head.className = 'page-head';
  const isi = new Elemen('div');
  page.append(head, isi);

  assert.equal(wrapPageCards(page), page);
  assert.equal(page.children[0], head);
  assert.equal(page.children[1].className, 'card');
  assert.deepEqual(page.children[1].children, [isi]);
  assert.equal(isi.parentNode, page.children[1]);
});

test('wrapPageCards tidak membungkus ulang kartu yang sudah ada', () => {
  const page = new Elemen('section');
  const sudah = new Elemen('div');
  sudah.className = 'card';
  const bersarang = new Elemen('div');
  bersarang.append(new Elemen('div'));
  bersarang.children[0].className = 'card';
  page.append(sudah, bersarang);

  wrapPageCards(page);

  assert.deepEqual(page.children, [sudah, bersarang]);
  assert.equal(bersarang.parentNode, page);
});
