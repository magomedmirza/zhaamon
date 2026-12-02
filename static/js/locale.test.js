import test, { afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { t, getLocale } from './i18n/index.js';
import { applyLocale, currentLocale, initLocale, syncLocaleControl } from './locale.js';

const navigatorDesc = Object.getOwnPropertyDescriptor(globalThis, 'navigator');

function fakeNode(attrs = {}) {
  return {
    textContent: '',
    attrs: { ...attrs },
    setAttribute(key, value) { this.attrs[key] = String(value); },
    getAttribute(key) {
      return Object.prototype.hasOwnProperty.call(this.attrs, key) ? this.attrs[key] : null;
    },
  };
}

function setDom(locale) {
  const root = { lang: '', dataset: { locale } };
  const code = fakeNode();
  const toggle = fakeNode();
  const nodes = new Map([
    ['meta[name="description"]', fakeNode({ content: 'deskripsi lama' })],
    ['.skip-link', fakeNode()],
    ['#brand', fakeNode({ 'aria-label': 'ZhaaMon beranda' })],
    ['.router-pick', fakeNode({ title: 'Pilih router' })],
    ['#router-picker', fakeNode({ 'aria-label': 'Router' })],
    ['.router-pick .sr-only', fakeNode()],
    ['#theme-toggle', fakeNode({ 'aria-label': 'Tema', title: 'Tema' })],
    ['#sidebar', fakeNode({ 'aria-label': 'Menu' })],
    ['#bottomnav', fakeNode({ 'aria-label': 'Navigasi' })],
    ['.foot-note', fakeNode()],
  ]);
  globalThis.document = {
    documentElement: root,
    getElementById(id) {
      if (id === 'locale-code') return code;
      if (id === 'locale-toggle') return toggle;
      return null;
    },
    querySelector(selector) { return nodes.get(selector) || null; },
  };
  return { root, code, toggle, nodes };
}

function setStorage(seed) {
  const data = new Map(Object.entries(seed || {}));
  globalThis.localStorage = {
    getItem(key) { return data.has(key) ? data.get(key) : null; },
    setItem(key, value) { data.set(key, String(value)); },
  };
  return data;
}

function setNavigator(language) {
  Object.defineProperty(globalThis, 'navigator', {
    value: { language },
    configurable: true,
  });
}

afterEach(() => {
  delete globalThis.document;
  delete globalThis.localStorage;
  delete globalThis.window;
  if (navigatorDesc) Object.defineProperty(globalThis, 'navigator', navigatorDesc);
  else delete globalThis.navigator;
});

test('currentLocale membaca dataset lalu katalog lalu id', () => {
  const { root } = setDom('');
  assert.equal(currentLocale(), getLocale() || 'id');
  root.dataset.locale = 'en';
  assert.equal(currentLocale(), 'en');
  delete globalThis.document;
  assert.equal(currentLocale(), getLocale() || 'id');
});

test('applyLocale menulis dokumen, storage, dan kontrol', () => {
  const { root, code, toggle } = setDom('');
  const data = setStorage({});
  const hasil = applyLocale('en', { skipRender: true });

  assert.equal(hasil, 'en');
  assert.equal(data.get('zhaamon-locale'), 'en');
  assert.equal(root.lang, 'en');
  assert.equal(root.dataset.locale, 'en');
  assert.equal(code.textContent, t('lang.code.en'));
  const label = t('lang.switch_current', { nama: t('lang.name.en') });
  assert.equal(toggle.getAttribute('aria-label'), label);
  assert.equal(toggle.getAttribute('title'), label);
});

test('applyLocale menutup dialog terbuka agar teks lama tidak tertinggal', () => {
  setDom('');
  setStorage({});
  const closed = [];
  globalThis.document.querySelectorAll = (selector) => (
    selector === 'dialog[open]' ? [{ close() { closed.push(true); } }] : []
  );
  applyLocale('en', { skipRender: true });
  assert.equal(closed.length, 1);
});

test('initLocale memakai pilihan tersimpan lebih dulu', () => {
  setDom('');
  setStorage({ 'zhaamon-locale': 'en' });
  setNavigator('id-ID');
  assert.equal(initLocale(), 'en');
  assert.equal(document.documentElement.dataset.locale, 'en');
});

test('initLocale memakai awalan bahasa navigator bila belum ada pilihan', () => {
  setDom('');
  setStorage({});
  setNavigator('id-ID');
  assert.equal(initLocale(), 'id');
  setStorage({});
  setNavigator('en-US');
  assert.equal(initLocale(), 'en');
});

test('applyLocale memberi tahu jembatan native bila tersedia', () => {
  setDom('');
  setStorage({});
  const seen = [];
  globalThis.window = { ZhaaMon: { setLocale: (value) => seen.push(value) } };
  assert.equal(applyLocale('en', { skipRender: true }), 'en');
  assert.deepEqual(seen, ['en']);

  globalThis.window = { ZhaaMon: { setLocale() { throw new Error('boom'); } } };
  assert.equal(applyLocale('id', { skipRender: true }), 'id');
});

test('syncLocaleControl memakai nama locale aktif', () => {
  const { code, toggle } = setDom('en');
  syncLocaleControl();
  assert.equal(code.textContent, t('lang.code.en'));
  assert.ok(toggle.getAttribute('aria-label').length > 0);
});

test('syncLocaleControl menerjemahkan teks dan atribut shell', () => {
  const { nodes } = setDom('en');
  syncLocaleControl();
  assert.equal(nodes.get('meta[name="description"]').getAttribute('content'), t('shell.meta_description'));
  assert.equal(nodes.get('.skip-link').textContent, t('shell.skip_content'));
  assert.equal(nodes.get('#brand').getAttribute('aria-label'), t('shell.brand_home'));
  assert.equal(nodes.get('.router-pick').getAttribute('title'), t('shell.pick_router'));
  assert.equal(nodes.get('#router-picker').getAttribute('aria-label'), t('routers.active'));
  assert.equal(nodes.get('.router-pick .sr-only').textContent, t('routers.active'));
  assert.equal(nodes.get('#theme-toggle').getAttribute('title'), t('shell.toggle_theme'));
  assert.equal(nodes.get('#sidebar').getAttribute('aria-label'), t('shell.main_menu'));
  assert.equal(nodes.get('#bottomnav').getAttribute('aria-label'), t('shell.quick_nav'));
  assert.equal(nodes.get('.foot-note').textContent, t('shell.lite_version'));
});
