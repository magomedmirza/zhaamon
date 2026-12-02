/* ═══════════════════════════════════════════════════════════════════════════
   pages/print.js — susun & cetak voucher sebagai kartu

   Halaman ini juga yang di-print (aturan @media print ada di app.css), jadi
   hanya kontrol cetak yang punya kelas `no-print`/`print-*`.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon, withIcon } from '../dom.js';
import { buildFieldControls } from '../ui/field.js';
import { wrapPageCards } from '../ui/components/page.js';
import { GET, errText, errHint } from '../api.js';
import { state } from '../state.js';
import { csvText, hasZhaaExp, isOff, mbOf, tanggalHari } from '../format.js';
import { ZM } from '../native.js';
import { card, emptyState, pageHead } from '../ui/bits.js';
import { toast } from '../ui/toast.js';
import { needRouter } from './common.js';
import { voucherText } from './vouchers.js';
import { t, tCount } from '../i18n/index.js';

export function pagePrint() {
  const el = h('section', { class: 'page' });
  el.append(pageHead(t('nav.print'), t('print.page.subtitle')));
  if (!state.selected) { el.append(needRouter()); return el; }

  // Sumber data: ambil langsung dari pengguna yang masih layak dicetak.
  const sumber = buildFieldControls([
    {
      name: 'profile', label: t('vouchers.field.profile'), type: 'select', wide: true,
      options: [{ value: '', label: t('print.option.all_profiles', { all: t('common.all') }) }],
    },
  ]);
  const selSumberProfil = sumber.inputs.profile;
  const btnAmbil = h('button', {
    id: 'pr-source-btn', class: 'btn ghost sm', type: 'button',
    onclick: () => ambilDariPengguna(),
  }, withIcon('users', t('print.action.load_users')));
  const sumberInfo = h('p', { class: 'print-source-status', text: '' });
  const info = h('p', { class: 'no-print print-queue-info', text: '' });
  const area = h('div', { class: 'print-area', 'data-cols': '4' });

  // Label merek otomatis mengikuti nama router yang sedang aktif.
  const { inputs, grid } = buildFieldControls([
    {
      name: 'label', label: t('print.field.brand_label'), type: 'text',
      value: state.selected.name || 'ZHAAMON', hint: t('print.hint.brand_label'),
    },
    {
      name: 'cols', label: t('print.field.columns'), type: 'select', value: '4',
      options: [1, 2, 3, 4].map((n) => ({
        value: String(n), label: t('print.columns.label', { n }),
      })),
      hint: t('print.hint.columns'),
    },
    {
      name: 'cut', label: t('print.field.cut_line'), type: 'checkbox', value: true,
      wide: true, className: 'print-cut',
    },
  ]);
  const inLabel = inputs.label;
  const selCols = inputs.cols;
  const chkCut = inputs.cut;

  el.append(
    h('div', { class: 'no-print print-stack' },
      h('div', { class: 'card' },
        h('div', { class: 'card-title print-source-head' },
          icon('users'), h('span', { text: t('print.card.source_users') }), btnAmbil),
        sumber.grid,
        h('p', { class: 'print-source-hint', text: t('print.hint.source') }),
        sumberInfo),
      card(t('print.card.settings'), 'printer',
        h('div', { class: 'print-settings' }, grid),
        h('div', { class: 'print-actions' },
          h('button', { class: 'btn', type: 'button', onclick: () => cetakSekarang() }, withIcon('printer', t('print.action.print'))),
          h('button', { class: 'btn ghost', type: 'button', onclick: () => bagikanQueue() }, withIcon('share', t('vouchers.action.share'))),
          h('button', { class: 'btn ghost', type: 'button', onclick: () => unduhQueueCsv() }, withIcon('download', 'CSV')),
          h('button', {
            class: 'btn outline', type: 'button',
            onclick: () => { state.printQueue = []; gambar(); },
          }, withIcon('x', t('print.action.clear')))))),
    card(null, null, info, area));

  const gambar = () => renderPrintQueue(area, info, inLabel, selCols, chkCut);
  [inLabel, selCols, chkCut].forEach((x) => x.addEventListener('input', gambar));
  selCols.addEventListener('change', gambar);

  // Isi pilihan profil dari router (profil "default" tidak dipakai voucher).
  GET(`/api/routers/${state.selected.id}/hotspot/profiles`).then((profs) => {
    state.profiles = profs;
    for (const p of profs) {
      if (!p.name || /default/i.test(p.name)) continue;
      selSumberProfil.append(h('option', { value: p.name, text: p.name }));
    }
  }).catch(() => { /* biarkan pilihan "Semua profil" */ });

  async function ambilDariPengguna() {
    btnAmbil.disabled = true;
    sumberInfo.textContent = t('print.status.loading_users');
    try {
      const users = await GET(`/api/routers/${state.selected.id}/hotspot/users`);
      const profil = selSumberProfil.value;
      const layak = users.filter((u) =>
        (!profil || u.profile === profil) && !isOff(u.disabled) && !hasZhaaExp(u.comment));
      if (!layak.length) {
        sumberInfo.textContent = t('print.status.no_users');
        toast('info', t('print.toast.no_users'));
        return;
      }
      state.printQueue = layak.map((u) => ({ name: u.name, password: u.password, profile: u.profile }));
      sumberInfo.textContent = t('print.status.users_loaded', { n: layak.length }) +
        (profil ? t('print.status.profile_suffix', { profile }) : '.');
      gambar();
      toast('ok', tCount('print.toast.users_queued', layak.length));
    } catch (e) {
      sumberInfo.textContent = '';
      toast('err', errText(e), errHint(e));
    } finally {
      btnAmbil.disabled = false;
    }
  }

  gambar();
  return wrapPageCards(el);
}

function renderPrintQueue(area, info, inLabel, selCols, chkCut) {
  area.dataset.cols = selCols.value;
  area.classList.toggle('no-cut', !chkCut.checked);
  const label = inLabel.value.trim() || state.selected.name || 'ZHAAMON';
  if (!state.printQueue.length) {
    info.textContent = '';
    area.replaceChildren(emptyState('printer',
      t('print.toast.none_to_print'), t('print.queue.empty')));
    return;
  }
  info.textContent = ringkasAntrean();
  area.replaceChildren(...state.printQueue.map((v, i) => {
    const prof = state.profiles.find((p) => p.name === v.profile);
    const bits = [];
    if (v.profile) bits.push(v.profile);
    if (prof?.rate_limit) bits.push(t('print.card.rate_limit', { value: prof.rate_limit }));
    if (prof?.validity) bits.push(t('print.card.validity', { value: prof.validity }));
    if (prof?.expiry) bits.push(t('print.card.expiry', { value: prof.expiry }));
    if (prof?.shared_users) bits.push(t('print.card.shared_users', { value: prof.shared_users }));
    if (prof?.limit_bytes_total != null) bits.push(t('print.card.quota', { value: mbOf(prof.limit_bytes_total) }));
    if (prof?.limit_bytes_down != null) bits.push(t('print.card.quota_down', { value: mbOf(prof.limit_bytes_down) }));
    if (prof?.limit_bytes_up != null) bits.push(t('print.card.quota_up', { value: mbOf(prof.limit_bytes_up) }));

    return h('div', { class: 'voucher' },
      h('button', {
        class: 'voucher-remove no-print', type: 'button',
        title: t('print.action.remove_from_queue'), 'aria-label': t('print.action.remove_from_queue'),
        onclick: () => { state.printQueue.splice(i, 1); renderPrintQueue(area, info, inLabel, selCols, chkCut); },
      }, icon('x')),
      h('div', { class: 'voucher-brand', text: label }),
      h('div', { class: 'voucher-code', text: v.name }),
      (v.password && v.password !== v.name) ? h('div', { class: 'voucher-meta', text: t('vouchers.result.password_prefix', { value: v.password }) }) : null,
      ...bits.map((text) => h('div', { class: 'voucher-meta', text })));
  }));
}

/** Ringkasan antrean cetak beserta rincian per profil. */
function ringkasAntrean() {
  const n = state.printQueue.length;
  const per = new Map();
  for (const v of state.printQueue) {
    const k = v.profile || t('print.queue.no_profile');
    per.set(k, (per.get(k) || 0) + 1);
  }
  const rinci = [...per.entries()].map(([k, c]) => `${k} (${c})`).join(' - ');
  return tCount('print.queue.ready', n) + (rinci ? ', ' + rinci + '.' : '.');
}

function cetakSekarang() {
  if (!state.printQueue.length) { toast('info', t('print.toast.none_to_print')); return; }
  ZM().print();
}

function bagikanQueue() {
  if (!state.printQueue.length) { toast('info', t('print.toast.none_to_share')); return; }
  ZM().share(voucherText(state.printQueue), t('vouchers.share.title'));
}

function unduhQueueCsv() {
  if (!state.printQueue.length) { toast('info', t('print.toast.none_to_export')); return; }
  const teks = csvText([t('vouchers.csv.name'), t('vouchers.csv.password'), t('vouchers.csv.profile')], state.printQueue.map((v) => [v.name, v.password, v.profile]));
  ZM().saveText('voucher-' + tanggalHari() + '.csv', teks);
  toast('ok', t('vouchers.toast.csv_ready'));
}
