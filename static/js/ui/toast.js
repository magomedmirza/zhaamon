/* ═══════════════════════════════════════════════════════════════════════════
   ui/toast.js — notifikasi singkat + pembungkus aksi

   toast()  : pesan di tengah layar, hilang sendiri (4 s; galat 7 s).
   act()    : menjalankan aksi async dan melaporkan hasilnya lewat toast.
   ═══════════════════════════════════════════════════════════════════════════ */

import { $, h, icon } from '../dom.js';
import { errText, errHint } from '../api.js';

/** Notifikasi singkat di tengah layar; hilang otomatis. */
export function toast(kind, msg, hint) {
  const wrap = $('toasts');
  const ikon = kind === 'ok' ? 'check' : (kind === 'err' ? 'alert' : 'info');
  const box = h('div', { class: 'toast ' + kind, role: kind === 'err' ? 'alert' : 'status' },
    icon(ikon),
    h('div', { class: 'toast-body' }, String(msg),
      hint ? h('span', { class: 'toast-hint', text: hint }) : null));
  wrap.append(box);
  setTimeout(() => {
    box.style.transition = 'opacity .2s ease';
    box.style.opacity = '0';
    setTimeout(() => box.remove(), 220);
  }, kind === 'err' ? 7000 : 3800);
}

/** Jalankan aksi async; laporkan hasilnya lewat toast. true bila berhasil. */
export async function act(fn, okMsg) {
  try {
    await fn();
    if (okMsg) toast('ok', okMsg);
    return true;
  } catch (e) {
    toast('err', errText(e), errHint(e));
    return false;
  }
}
