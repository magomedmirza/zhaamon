/* ═══════════════════════════════════════════════════════════════════════════
   pages/vouchers.js — buat voucher + alat bersama untuk antrean cetak

   Diekspor juga: voucherText(), pastikanProfil(), siapkanCetak() — dipakai
   halaman Pengguna dan Cetak Voucher.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon, salinTeks, withIcon } from '../dom.js';
import { buildFieldControls } from '../ui/field.js';
import { GET, POST, errText, errHint } from '../api.js';
import { state } from '../state.js';
import { csvText, tanggalHari } from '../format.js';
import { ZM } from '../native.js';
import { go } from '../nav.js';
import { card, emptyState, loadingState } from '../ui/bits.js';
import { toast } from '../ui/toast.js';
import { withRouter } from './common.js';
import { t, tCount } from '../i18n/index.js';

export const pageVouchersSingle = () => pageVouchers('single');
export const pageVouchersBulk = () => pageVouchers('bulk');
export function pageVouchers(mode = 'bulk') {
  const single = mode === 'single';
  return withRouter(single ? t('nav.vouchers-single') : t('nav.vouchers-bulk'),
    single ? t('vouchers.page.subtitle_single') : t('vouchers.page.subtitle_bulk'), [], (el) => {
    // Semua field berasal dari satu spesifikasi komponen yang sama dengan dialog.
    const { inputs, grid } = buildFieldControls([
      // Mode 1/1 selalu membuat satu voucher, jadi field jumlah tidak ditampilkan.
      ...(single ? [] : [{
        name: 'count', label: t('vouchers.field.count_bulk'), type: 'number',
        min: '1', max: '40', value: '10', hint: t('vouchers.hint.count_bulk'),
      }]),
      {
        name: 'profile', label: t('vouchers.field.profile'), type: 'select',
        options: [{ value: '', label: t('vouchers.option.loading_profile') }],
        hint: t('vouchers.hint.profile'),
      },
      {
        name: 'prefix', label: t('vouchers.field.prefix'), type: 'text',
        placeholder: t('vouchers.placeholder.prefix'), hint: t('vouchers.hint.prefix'),
      },
      {
        name: 'len', label: t('vouchers.field.code_length'), type: 'number',
        min: '4', max: '12', value: '6', hint: t('vouchers.hint.code_length'),
      },
      {
        name: 'code_type', label: t('vouchers.field.code_type'), type: 'select',
        value: 'kapital',
        options: [
          { value: 'kapital', label: t('vouchers.code_type.upper_digits') },
          { value: 'huruf', label: t('vouchers.code_type.upper_only') },
          { value: 'angka', label: t('vouchers.code_type.digits_only') },
        ],
        hint: t('vouchers.hint.code_type'),
      },
      {
        name: 'password', label: t('common.password'), type: 'select',
        value: 'sama',
        options: [
          { value: 'sama', label: t('vouchers.password_option.same') },
          { value: 'beda', label: t('vouchers.password_option.random') },
        ],
        hint: t('vouchers.hint.password'),
      },
    ]);
    const selProfil = inputs.profile;
    const inCount = inputs.count || null;
    const inPrefix = inputs.prefix;
    const inLen = inputs.len;
    const selJenis = inputs.code_type;
    const selSandi = inputs.password;
    const jumlahVoucher = () => single ? 1 : Math.min(40, Math.max(1, Number(inCount.value) || 1));

    const hasil = h('div');
    const buatBtn = h('button', { class: 'btn', type: 'button', onclick: () => buat() },
      withIcon('ticket', tCount('voucher.count', jumlahVoucher())));
    if (inCount) inCount.addEventListener('input', () => {
      buatBtn.replaceChildren(...withIcon('ticket', tCount('voucher.count', jumlahVoucher())));
    });

    el.append(
      card(t('vouchers.card.params', { params: t('common.params') }), 'ticket',
        grid,
        h('p', { class: 'form-note' },
          icon('info'),
          h('span', { text: t('vouchers.note.profile_limits') })),
        h('div', { class: 'voucher-submit' }, buatBtn)),
      card(t('vouchers.card.result'), 'list', hasil));

    async function muatProfil() {
      selProfil.replaceChildren(h('option', { value: '', text: t('vouchers.option.loading_profile') }));
      try {
        const semua = await GET(`/api/routers/${state.selected.id}/hotspot/profiles`);
        state.profiles = semua;
        // Profil "default" bawaan MikroTik tidak bisa dihapus & tak pernah
        // dipakai untuk jualan voucher — sembunyikan dari pilihan.
        const p = semua.filter((x) => x.name && !/default/i.test(x.name));
        const opsi = [{ value: '', label: t('vouchers.option.select_profile') }].concat(
          p.map((x) => ({ value: x.name, label: x.name + (x.rate_limit ? ` (${x.rate_limit})` : '') })));
        selProfil.replaceChildren(...opsi.map((o) => {
          const opt = h('option', { value: o.value, text: o.label });
          return opt;
        }));
        if (!p.length) {
          hasil.replaceChildren(emptyState('sliders', t('vouchers.empty.profile_title'),
            t('vouchers.empty.profile_hint')));
        }
      } catch (e) {
        selProfil.replaceChildren(h('option', { value: '', text: t('vouchers.option.profile_failed') }));
        hasil.replaceChildren(h('div', { class: 'state error' }, icon('alert'),
          h('strong', { text: errText(e) }), errHint(e) ? h('span', { text: errHint(e) }) : null));
      }
    }

    async function buat() {
      const profile = (selProfil.value || '').trim();
      if (!profile || /default/i.test(profile)) {
        toast('err', t('vouchers.toast.select_profile'));
        return;
      }
      if (inCount) {
        const mentah = Number(inCount.value);
        if (!Number.isFinite(mentah) || mentah < 1) {
          toast('err', t('field.min', { field: t('vouchers.field.count_bulk'), min: 1 }));
          return;
        }
        if (mentah > 40) {
          toast('err', t('field.max', { field: t('vouchers.field.count_bulk'), max: 40 }));
          return;
        }
      }
      const count = jumlahVoucher();
      const code_len = Math.min(12, Math.max(4, Number(inLen.value) || 6));
      buatBtn.disabled = true;
      hasil.replaceChildren(loadingState());
      try {
        const res = await POST(`/api/routers/${state.selected.id}/hotspot/vouchers`, {
          count, profile,
          prefix: inPrefix.value.trim(),
          code_len,
          code_type: selJenis.value,
          same_password: selSandi.value === 'sama',
        });
        tampilkanHasil(hasil, res);
      } catch (e) {
        hasil.replaceChildren(h('div', { class: 'state error' }, icon('alert'),
          h('strong', { text: errText(e) }), errHint(e) ? h('span', { text: errHint(e) }) : null));
      } finally {
        buatBtn.disabled = false;
      }
    }

    muatProfil();
  });
}

function tampilkanHasil(hasil, res) {
  const laporan = res.failure ? h('div', { class: 'state error' }, icon('alert'),
    h('strong', { text: t('voucher.partial', { ok: res.count, fail: res.requested - res.count }) }),
    h('span', { text: res.failure.message }),
    res.failure.unconfirmed_code ? h('span', {
      text: t('vouchers.report.unconfirmed', { code: res.failure.unconfirmed_code }),
    }) : null) : null;
  if (res.vouchers.length === 0) {
    hasil.replaceChildren(laporan);
    return;
  }
  const single = res.vouchers.length === 1 && !laporan;
  const v = single ? res.vouchers[0] : null;
  if (single) {
    const sandiSama = !v.password || v.password === v.name;
    hasil.replaceChildren(
      h('div', { class: 'voucher-single' },
        h('div', { class: 'voucher-single-label', text: t('vouchers.result.code_label') }),
        h('div', { class: 'voucher-single-code', text: v.name }),
        sandiSama ? null : h('div', { class: 'voucher-single-sandi', text: t('vouchers.result.password_prefix', { value: v.password }) }),
        h('div', { class: 'voucher-single-meta', text: (res.profile ? res.profile + ' - ' : '') + (v.password && v.password !== v.name ? t('vouchers.result.password_different') : t('vouchers.result.password_same')) }),
        h('div', { class: 'voucher-actions' },
          h('button', { class: 'btn', type: 'button', onclick: async () => {
            if (await salinTeks(v.password && v.password !== v.name ? `${v.name}\t${v.password}` : v.name)) toast('ok', t('common.copied'));
            else toast('err', t('common.copy_failed'));
          } }, withIcon('copy', t('vouchers.action.copy_code'))),
          h('button', { class: 'btn ghost', type: 'button', onclick: async () => {
            await siapkanCetak([{ name: v.name, password: v.password, profile: res.profile }]);
            toast('ok', tCount('vouchers.toast.queued', 1));
          } }, withIcon('printer', t('vouchers.action.print'))),
          h('button', { class: 'btn ghost', type: 'button', onclick: () => {
            const teks = (v.password && v.password !== v.name) ? `${v.name}\t${v.password}` : v.name;
            ZM().share(teks, t('vouchers.share.title'));
          } }, withIcon('share', t('vouchers.action.share'))))));
    return;
  }
  const bedaSandi = res.vouchers.some((v) => v.password && v.password !== v.name);
  const tabel = h('div', { class: 'voucher-bulk' });
  const header = h('div', { class: 'voucher-bulk-head' },
    h('span', { text: t('vouchers.field.code') }),
    bedaSandi ? h('span', { text: t('common.password') }) : null,
    h('span', { class: 'voucher-bulk-act', text: '' }));
  tabel.append(header);
  for (const v of res.vouchers) {
    const sandiSama = !v.password || v.password === v.name;
    const row = h('div', { class: 'voucher-bulk-row' },
      h('span', { class: 'mono', text: v.name }),
      bedaSandi ? h('span', { class: 'mono', text: sandiSama ? v.name : v.password }) : null,
      h('span', { class: 'voucher-bulk-act' },
        h('button', { class: 'btn ghost sm', type: 'button', title: t('common.copy'), onclick: async () => {
          const teks = sandiSama ? v.name : `${v.name}\t${v.password}`;
          if (await salinTeks(teks)) toast('ok', t('common.copied')); else toast('err', t('common.copy_failed'));
        } }, withIcon('copy', '')),
        h('button', { class: 'btn ghost sm', type: 'button', title: t('vouchers.action.print_one'), onclick: async () => {
          await siapkanCetak([{ name: v.name, password: v.password, profile: res.profile }]);
          toast('ok', tCount('vouchers.toast.queued', 1));
        } }, withIcon('printer', ''))));
    tabel.append(row);
  }
  const actions = h('div', { class: 'voucher-actions' },
    h('button', { class: 'btn ghost', type: 'button', onclick: () => salinVoucher(res.vouchers) }, withIcon('copy', t('vouchers.action.copy_all'))),
    h('button', { class: 'btn ghost', type: 'button', onclick: () => bagikanVoucher(res.vouchers, res.profile) }, withIcon('share', t('vouchers.action.share'))),
    h('button', { class: 'btn ghost', type: 'button', onclick: () => unduhVoucherCsv(res.vouchers) }, withIcon('download', 'CSV')),
    h('button', {
      class: 'btn', type: 'button', onclick: async () => {
        await siapkanCetak(res.vouchers.map((v) => ({ name: v.name, password: v.password, profile: res.profile })));
      },
    }, withIcon('printer', t('vouchers.action.prepare_print'))));
  hasil.replaceChildren(
    laporan || h('p', { text: t('vouchers.report.created', { n: res.count, profile: res.profile }) }),
    tabel, actions);
}

// ── Alat bersama (dipakai pages/users.js & pages/print.js) ────────────────────

export const voucherText = (list) => list.map((v) => (v.password && v.password !== v.name ? `${v.name}\t${v.password}` : v.name)).join('\n');

/** Isi state.printQueue lalu buka halaman cetak. */
export async function siapkanCetak(vouchers) {
  state.printQueue = vouchers;
  await pastikanProfil();
  go('print');
}

/** Segarkan cache profil hotspot untuk meta voucher. */
export async function pastikanProfil() {
  if (!state.selected) return;
  try { state.profiles = await GET(`/api/routers/${state.selected.id}/hotspot/profiles`); } catch (e) { /* opsional */ }
}

async function salinVoucher(vouchers) {
  if (await salinTeks(voucherText(vouchers))) toast('ok', t('common.copied'));
  else toast('err', t('common.copy_failed'));
}

function bagikanVoucher(vouchers, profile) {
  const teks = t('vouchers.share.text', { profile: profile || '' }) + '\n' + voucherText(vouchers);
  ZM().share(teks, t('vouchers.share.title'));
}

function unduhVoucherCsv(vouchers) {
  const beda = vouchers.some((v) => v.password && v.password !== v.name);
  const teks = beda
    ? csvText([t('vouchers.csv.name'), t('vouchers.csv.password')], vouchers.map((v) => [v.name, v.password]))
    : csvText([t('vouchers.csv.code')], vouchers.map((v) => [v.name]));
  ZM().saveText('voucher-' + tanggalHari() + '.csv', teks);
  toast('ok', t('vouchers.toast.csv_ready'));
}
