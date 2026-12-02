import test from 'node:test';
import assert from 'node:assert/strict';

import { api, errHint, errText, localizedText } from './api.js';
import { t } from './i18n/index.js';

test('errText memakai i18n.key dan params', () => {
  const params = { ok: 2, fail: 1 };
  const expected = t('voucher.partial', params);
  assert.notEqual(expected, 'voucher.partial');

  const e = Object.assign(new Error('pesan lama'), {
    code: 'conflict',
    hint: 'petunjuk lama',
    i18n: { key: 'voucher.partial', params },
  });
  assert.equal(errText(e), expected);
  assert.notEqual(errText(e), 'pesan lama');

  if (expected !== t('voucher.partial', {})) {
    const other = Object.assign(new Error('pesan lama'), {
      i18n: { key: 'voucher.partial', params: { ok: 9, fail: 8 } },
    });
    assert.notEqual(errText(other), expected);
  }
});

test('errText jatuh ke error.message bila tanpa i18n', () => {
  assert.equal(errText(new Error('pesan lama')), 'pesan lama');
  const e = Object.assign(new Error('pesan lama'), { code: 'validation' });
  assert.equal(errText(e), 'pesan lama');
});

test('errText pakai pesan asli bila kunci generik tanpa params', () => {
  const e = Object.assign(new Error('RouterOS: failure: bad address'), {
    i18n: { key: 'error.validation', params: {} },
  });
  assert.equal(errText(e), 'RouterOS: failure: bad address');
});
test('errText jatuh ke error.message bila key tidak dikenal', () => {
  const e = Object.assign(new Error('pesan lama'), {
    i18n: { key: 'key.yang.tidak.ada' },
  });
  assert.equal(errText(e), 'pesan lama');
});

test('errText jatuh ke teks generik bila Error tanpa message', () => {
  const expected = t('error.unknown');
  assert.ok(expected);
  assert.equal(errText(new Error()), expected);
  assert.equal(errText(null), expected);
  assert.equal(errText(undefined), expected);
});

test('objek i18n malformed tidak membuat errText throw', () => {
  const proxy = new Proxy({}, { get() { throw new Error('boom'); } });
  const broken = [
    ['null', { i18n: null }],
    ['string', { i18n: 'voucher.partial' }],
    ['number', { i18n: 7 }],
    ['empty', { i18n: {} }],
    ['numeric key', { i18n: { key: 42 } }],
    ['null params', { i18n: { key: 'voucher.partial', params: null } }],
    ['string params', { i18n: { key: 'voucher.partial', params: 'x' } }],
    ['throwing getter', { i18n: proxy }],
  ];
  for (const [label, extra] of broken) {
    const e = Object.assign(new Error('pesan lama'), extra);
    assert.doesNotThrow(() => errText(e), label);
  }

  const throwingMessage = { i18n: { key: 123 }, get message() { throw new Error('boom'); } };
  assert.doesNotThrow(() => errText(throwingMessage));
  assert.equal(errText({ i18n: { key: 123, params: [] } }), t('error.unknown'));
});

test('api menyimpan i18n tanpa menimpa field galat lama', async () => {
  const originalFetch = globalThis.fetch;
  globalThis.fetch = async () => ({
    ok: false,
    status: 409,
    text: async () => JSON.stringify({
      error: 'pesan lama',
      code: 'conflict',
      hint: 'petunjuk lama',
      i18n: { key: 'voucher.partial', params: { ok: 2, fail: 1 } },
    }),
  });
  try {
    await assert.rejects(api('/api'), (err) => {
      assert.equal(err.message, 'pesan lama');
      assert.equal(err.status, 409);
      assert.equal(err.code, 'conflict');
      assert.equal(err.hint, 'petunjuk lama');
      assert.deepEqual(err.i18n, { key: 'voucher.partial', params: { ok: 2, fail: 1 } });
      return true;
    });
  } finally {
    globalThis.fetch = originalFetch;
  }
});

test('api mengabaikan metadata i18n yang rusak', async () => {
  const originalFetch = globalThis.fetch;
  const bodies = [
    { error: 'pesan lama', i18n: 'voucher.partial' },
    { error: 'pesan lama', i18n: { key: 7 } },
    { error: 'pesan lama', i18n: { key: 'voucher.partial', params: 'x' } },
  ];
  let index = 0;
  globalThis.fetch = async () => ({
    ok: false,
    status: 400,
    text: async () => JSON.stringify(bodies[index++]),
  });
  try {
    for (let i = 0; i < bodies.length; i++) {
      await assert.rejects(api('/api'), (err) => {
        assert.equal(err.message, 'pesan lama');
        assert.equal(err.hint, undefined);
        if (bodies[i].i18n === 'voucher.partial' || bodies[i].i18n.key === 7) {
          assert.equal(err.i18n, undefined);
        } else {
          assert.deepEqual(err.i18n, { key: 'voucher.partial', params: {} });
        }
        return true;
      });
    }
  } finally {
    globalThis.fetch = originalFetch;
  }
});

test('errHint tetap memakai hint lama', () => {
  assert.equal(errHint({ hint: 'petunjuk lama' }), 'petunjuk lama');
  assert.equal(errHint({}), '');
  assert.equal(errHint(null), '');
});

test('localizedText memakai key payload sukses dan jatuh ke teks lama', () => {
  const meta = { key: 'status.warning.clock', params: { detail: 'timeout' } };
  assert.equal(localizedText(meta, 'jam router: timeout'), t(meta.key, meta.params));
  assert.equal(localizedText({ key: 'key.tidak.ada' }, 'teks lama'), 'teks lama');
  assert.equal(localizedText(null, 'teks lama'), 'teks lama');
  assert.equal(localizedText(undefined), '');
});

test('localizedText tahan metadata rusak', () => {
  const proxy = new Proxy({}, { get() { throw new Error('boom'); } });
  assert.equal(localizedText(proxy, 'teks lama'), 'teks lama');
  assert.equal(localizedText({ key: 7 }, 'teks lama'), 'teks lama');
  assert.equal(localizedText({ key: 'status.warning.clock', params: 'x' }, 'teks lama'), t('status.warning.clock', {}));
});
