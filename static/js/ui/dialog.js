/* ═══════════════════════════════════════════════════════════════════════════
   ui/dialog.js — dialog bawaan (<dialog id="modal">)

   showModal()      : buka dialog generik, selesai saat ditutup.
   modalCard()      : kartu dialog standar (judul + isi + kaki).
   confirmDialog()  : pengganti confirm().
   confirmDo()      : konfirmasi + aksi + toast.
   openInfo()       : tampilkan teks monospace (status router).
   openForm()       : formulir dengan validasi + kotak galat.
   ═══════════════════════════════════════════════════════════════════════════ */

import { $, h, icon, withIcon } from '../dom.js';
import { errText, errHint } from '../api.js';
import { t } from '../i18n/index.js';
import { act } from './toast.js';
import { buildFieldControls, controlValue } from './field.js';
import { validasiForm } from './logic/field-logic.js';

/** Dialog generik. `build(close)` mengembalikan kartu dialog. */
export function showModal(build, { closeOnBackdrop = false } = {}) {
  const dlg = $('modal');
  return new Promise((resolve) => {
    let selesai = false;
    const done = (v) => { if (!selesai) { selesai = true; dlg.onclose = null; dlg.onclick = null; resolve(v); } };
    const close = (v) => { if (dlg.open) dlg.close(); done(v); };
    dlg.onclose = () => done(null);
    dlg.onclick = (e) => { if (closeOnBackdrop && e.target === dlg) close(null); };
    dlg.replaceChildren(build(close));
    dlg.showModal();
  });
}

export function modalCard(title, body, foot, onClose, { tag = 'div', className = '' } = {}) {
  return h(tag, { class: 'modal-card' + (className ? ' ' + className : '') },
    h('div', { class: 'modal-head' },
      h('h3', { text: title }),
      h('button', { class: 'icon-btn', type: 'button', 'aria-label': t('common.close'), onclick: onClose }, icon('x'))),
    h('div', { class: 'modal-body' }, body),
    foot ? h('div', { class: 'modal-foot' }, foot) : null);
}

/** Konfirmasi (pengganti confirm()). Mengembalikan Promise<boolean>. */
export function confirmDialog({ title, body, confirmText = t('dialog.continue'), danger = false }) {
  return showModal((close) => modalCard(
    title,
    typeof body === 'string' ? h('p', { text: body }) : body,
    [
      h('button', { class: 'btn outline', type: 'button', text: t('dialog.cancel'), onclick: () => close(false) }),
      h('button', {
        class: 'btn' + (danger ? ' danger solid' : ''), type: 'button',
        onclick: () => close(true),
      }, withIcon(danger ? 'alert' : 'check', confirmText)),
    ],
    () => close(false)));
}

/** Konfirmasi + aksi + toast. */
export async function confirmDo(opts, fn) {
  if (!(await confirmDialog(opts))) return false;
  return act(fn, opts.okMsg || t('dialog.done'));
}

export function openInfo({ title, body }) {
  return showModal((close) => modalCard(
    title,
    typeof body === 'string' ? h('div', { class: 'log-box', text: body }) : body,
    h('button', { class: 'btn', type: 'button', text: t('common.close'), onclick: () => close(null) }),
    () => close(null)));
}

/**
 * Formulir dalam dialog.
 * fields: [{ name, label, type, value, placeholder, required, options, hint, note,
 *            wide, min, max, step, rows, action }]
 * `hint` = teks kecil di bawah kontrol; `note` = kotak penanda (ikon info) di
 * bawah field, untuk catatan penting tentang batas akun.
 * `action` (opsional) = { label, onClick } → tombol kecil di sebelah label
 * (mis. isi otomatis); onClick menerima objek `inputs` (semua kontrol form,
 * kunci = name field) sehingga bisa membaca/mengisi field lain.
 * Mengembalikan nilai (objek) bila tersimpan, atau null bila dibatalkan.
 */
export function openForm({ title, fields, values = {}, submitText = t('dialog.save'), danger = false, note = '', onSubmit }) {
  return showModal((close) => {
    const { inputs, grid } = buildFieldControls(fields, values);
    const errBox = h('div', { class: 'warn-box error', hidden: true, role: 'alert' });
    const submitBtn = h('button', {
      class: 'btn' + (danger ? ' danger solid' : ''), type: 'submit',
    }, withIcon(danger ? 'alert' : 'check', submitText));

    const form = modalCard(title,
      [note ? h('p', { class: 'form-note', text: note }) : null, grid, errBox],
      [
        h('button', { class: 'btn outline', type: 'button', text: t('dialog.cancel'), onclick: () => close(null) }),
        submitBtn,
      ],
      () => close(null),
      { tag: 'form', className: 'form-modal' });

    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      errBox.hidden = true;
      const hasil = {};
      for (const [k, kontrol] of Object.entries(inputs)) hasil[k] = controlValue(kontrol);

      const galat = Object.values(validasiForm(fields, hasil))[0];
      if (galat) {
        errBox.hidden = false;
        errBox.replaceChildren(icon('alert'), h('span', { text: galat }));
        return;
      }

      submitBtn.disabled = true;
      try {
        const lanjut = await onSubmit(hasil);
        if (lanjut === false) { submitBtn.disabled = false; return; }
        close(hasil);
      } catch (err) {
        errBox.hidden = false;
        errBox.replaceChildren(icon('alert'),
          h('span', { text: errText(err) + (errHint(err) ? ', ' + errHint(err) : '') }));
        submitBtn.disabled = false;
      }
    });
    return form;
  });
}
