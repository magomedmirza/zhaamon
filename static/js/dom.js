/* ═══════════════════════════════════════════════════════════════════════════
   dom.js — pembantu DOM

   Semua pembuatan elemen lewat `h()`. Nilai dari router selalu dimasukkan
   sebagai teks/DOM (bukan innerHTML) supaya aman dari karakter aneh.
   ═══════════════════════════════════════════════════════════════════════════ */

export const SVG_NS = 'http://www.w3.org/2000/svg';

export const $ = (id) => document.getElementById(id);

/** Pembuat elemen ringkas: h('div', {class:'card'}, anak1, anak2, …). */
export function h(tag, attrs, ...kids) {
  const el = document.createElement(tag);
  if (attrs) {
    for (const [k, v] of Object.entries(attrs)) {
      if (v === null || v === undefined || v === false) continue;
      if (k === 'class') el.className = String(v);
      else if (k === 'text') el.textContent = String(v);
      else if (k === 'dataset') Object.assign(el.dataset, v);
      else if (k === 'style' && typeof v === 'object') Object.assign(el.style, v);
      else if (k.startsWith('on') && typeof v === 'function') {
        el.addEventListener(k.slice(2).toLowerCase(), v);
      } else if (v === true) el.setAttribute(k, '');
      else el.setAttribute(k, String(v));
    }
  }
  appendKids(el, kids);
  return el;
}

export function appendKids(el, kids) {
  for (const kid of kids) {
    if (kid === null || kid === undefined || kid === false) continue;
    if (Array.isArray(kid)) { appendKids(el, kid); continue; }
    el.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
  }
}

/** Ikon dari sprite di index.html (`#i-<nama>`). */
export function icon(name, cls) {
  const svg = document.createElementNS(SVG_NS, 'svg');
  svg.setAttribute('class', 'icon' + (cls ? ' ' + cls : ''));
  svg.setAttribute('aria-hidden', 'true');
  const use = document.createElementNS(SVG_NS, 'use');
  use.setAttribute('href', '#i-' + name);
  svg.append(use);
  return svg;
}

/** Ikon + label dalam satu tombol. */
export function withIcon(name, text) {
  return [icon(name), h('span', { text })];
}

/** Salin teks ke papan klip. Mengembalikan true bila berhasil. */
export async function salinTeks(teks) {
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(teks);
      return true;
    }
  } catch (e) { /* lanjut ke cara lama */ }
  try {
    const ta = h('textarea', { style: { position: 'fixed', top: '-1000px' } });
    ta.value = teks;
    document.body.append(ta);
    ta.select();
    const ok = document.execCommand('copy');
    ta.remove();
    return ok;
  } catch (e) {
    return false;
  }
}
