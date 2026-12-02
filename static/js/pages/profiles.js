/* ═══════════════════════════════════════════════════════════════════════════
   pages/profiles.js — profil hotspot: paket layanan (masa aktif, kuota, harga)
   ═══════════════════════════════════════════════════════════════════════════ */

import { h } from '../dom.js';
import { GET, POST, DEL } from '../api.js';
import { state } from '../state.js';
import { MB, mbOf, toBytes } from '../format.js';
import { iconBtn, rowActions, pill } from '../ui/bits.js';
import { makeCards } from '../ui/cards.js';
import { confirmDo, openForm } from '../ui/dialog.js';
import { toast } from '../ui/toast.js';
import { btnTambah, withRouter } from './common.js';
import { t, tCount } from '../i18n/index.js';

export function pageProfiles() {
  let list = null;
  return withRouter(t('nav.profiles'), t('profiles.page_subtitle'),
    [btnTambah(() => formProfile(list, null), t('common.add'))], (el) => {
      list = makeCards({
        sortKey: 'name',
        searchKeys: ['name', 'comment'],
        empty: t('profiles.empty'),
        load: async (r) => {
          const data = await GET(`/api/routers/${r.id}/hotspot/profiles`);
          const tampil = data.filter((p) => p.name && !/default/i.test(p.name));
          state.profiles = tampil;
          return tampil;
        },
        render: (p) => kartuProfil(p, list),
      });
      el.append(list.el);
      list.reload();
    });
}

/** Satu kartu data profil hotspot. */
function kartuProfil(p, list) {
  const mb = (v) => (v == null ? t('common.unlimited') : mbOf(v) + ' MB');
  const missing = p.template_pending ? t('profiles.needs_save') : '';
  return h('article', { class: 'data-card' },
    h('div', { class: 'data-card-head' },
      h('div', { class: 'data-card-title' },
        h('strong', { text: p.name }),
        h('span', { class: 'data-sub', text: p.rate_limit || t('profiles.no_rate_limit') })),
      p.has_expiry_script ? pill('ZHAAEXP', 'info') : null),
    h('dl', { class: 'data-meta' },
      kv(t('profiles.field.rate_limit'), p.rate_limit || t('common.unlimited')),
      kv(t('profiles.field.shared_users'), p.shared_users || t('common.not_available')),
      kv(t('profiles.field.limit_uptime'), p.validity || missing || t('common.unlimited')),
      kv(t('profiles.field.expiry'), p.expiry || t('common.not_available')),
      kv(t('profiles.field.quota_total'), missing || mb(p.limit_bytes_total)),
      kv(t('profiles.field.download_upload'), missing || `${mb(p.limit_bytes_down)} / ${mb(p.limit_bytes_up)}`)),
    p.comment ? h('p', { class: 'data-note', text: p.comment }) : null,
    rowActions(
      iconBtn('pencil', t('common.edit'), () => formProfile(list, p)),
      iconBtn('trash', t('common.remove'), () => hapusProfil(list, p), 'danger')));
}

/** Pasangan label–nilai ringkas untuk kartu. */
function kv(label, value) {
  return h('div', { class: 'kv-item' },
    h('dt', { class: 'kv-label', text: label }), h('dd', { class: 'kv-value', text: value }));
}

async function formProfile(list, p) {
  const r = state.selected;
  const mb = (v) => (v == null ? '' : v / MB);
  // Dropdown seperti Winbox: daftar IP pool dari router (/ip/pool).
  let pools = [];
  try { pools = await GET(`/api/routers/${r.id}/ip-pool`); } catch (e) { /* opsional */ }
  const namaPool = pools.map((x) => x.name);
  // Nilai tersimpan bisa "none" atau nama pool yang sudah dihapus dari router —
  // tetap tampilkan supaya tidak hilang saat form dibuka.
  const poolKini = p ? p.address_pool : '';
  if (poolKini && !namaPool.includes(poolKini)) namaPool.push(poolKini);
  // "none" = tanpa alamat pool (nilai sah RouterOS) — selalu tawarkan agar
  // pool lama bisa dikosongkan; "— tanpa pool —" (kosong) = tidak dikirim.
  if (!namaPool.includes('none')) namaPool.push('none');
  const opsiPool = [{ value: '', label: t('profiles.pool.empty') }]
    .concat(namaPool.map((n) => ({ value: n, label: n === 'none' ? t('profiles.pool.none') : n })));
  await openForm({
    title: p ? t('profiles.form.edit_title') : t('profiles.form.add_title'),
    submitText: p ? t('common.save') : t('common.add'),
    note: p?.template_pending ? t('profiles.form.template_note') : '',
    fields: [
      { name: 'name', label: t('profiles.field.name'), required: true, wide: true, value: p ? p.name : '' },
      {
        name: 'rate_limit', label: t('profiles.field.rate_limit'), type: 'rate',
        value: p ? p.rate_limit : '', hint: t('profiles.hint.rate_limit'),
      },
      { name: 'shared_users', label: t('profiles.field.shared_users'), type: 'number', min: '0', wide: true, value: p ? p.shared_users : '' },
      { name: 'session_timeout', label: t('profiles.field.session_timeout'), type: 'duration', defaultUnit: 'd', value: p ? p.session_timeout : '' },
      { name: 'idle_timeout', label: t('profiles.field.idle_timeout'), type: 'duration', defaultUnit: 'm', value: p ? p.idle_timeout : '' },
      { name: 'address_pool', label: t('profiles.field.address_pool'), type: 'select', options: opsiPool, value: poolKini, wide: true, hint: t('profiles.hint.address_pool') },
      { name: 'parent_queue', label: t('profiles.field.parent_queue'), wide: true, value: p ? p.parent_queue : '' },
      {
        section: t('profiles.section.account_limit'),
        sectionHint: t('profiles.section.account_limit_hint'),
      },
      {
        name: 'validity', label: t('profiles.field.validity'), type: 'duration', defaultUnit: 'h',
        value: p ? p.validity : '', hint: t('profiles.hint.validity'),
      },
      {
        name: 'expiry', label: t('profiles.field.expiry_voucher'), type: 'duration', defaultUnit: 'd',
        value: p ? p.expiry : '', hint: t('profiles.hint.expiry'),
        action: {
          label: t('profiles.action.fill_from_validity', { field: t('profiles.field.limit_uptime') }),
          onClick: (kontrol) => {
            const dur = (kontrol.validity.value || '').trim();
            if (!dur) {
              toast('err', t('profiles.toast.fill_validity_first', { field: t('profiles.field.limit_uptime') }));
              return;
            }
            kontrol.expiry.value = dur;
          },
        },
      },
      { name: 'quota', label: t('profiles.field.quota'), type: 'number', min: '0', step: 'any', value: p ? mb(p.limit_bytes_total) : '', hint: t('profiles.hint.quota') },
      { name: 'quota_down', label: t('profiles.field.quota_down'), type: 'number', min: '0', step: 'any', value: p ? mb(p.limit_bytes_down) : '', hint: t('profiles.hint.quota_down') },
      { name: 'quota_up', label: t('profiles.field.quota_up'), type: 'number', min: '0', step: 'any', wide: true, value: p ? mb(p.limit_bytes_up) : '', hint: t('profiles.hint.quota_up') },
      {
        name: 'comment', label: t('common.comment'), wide: true, value: p ? p.comment : '',
        hint: t('profiles.hint.comment'),
        note: t('profiles.note.comment'),
      },
    ],
    onSubmit: async (v) => {
      const body = {
        replace_template: true,
        name: v.name.trim(),
        rate_limit: v.rate_limit.trim(),
        shared_users: v.shared_users.trim(),
        validity: v.validity.trim(),
        expiry: v.expiry.trim(),
        session_timeout: v.session_timeout.trim(),
        idle_timeout: v.idle_timeout.trim(),
        address_pool: v.address_pool.trim(),
        parent_queue: v.parent_queue.trim(),
        limit_bytes_total: toBytes(v.quota),
        limit_bytes_down: toBytes(v.quota_down),
        limit_bytes_up: toBytes(v.quota_up),
        comment: v.comment.trim(),
      };
      const base = `/api/routers/${r.id}/hotspot/profiles`;
      if (p) await POST(`${base}/${encodeURIComponent(p.id)}`, body);
      else await POST(base, body);
      toast('ok', p ? t('common.toast.updated', { nama: t('profiles.label') }) : t('common.toast.added', { nama: t('profiles.label') }));
      list.reload();
    },
  });
}

async function hapusProfil(list, p) {
  if (await confirmDo({
    title: t('profiles.confirm.title'), danger: true, confirmText: t('common.remove'),
    okMsg: t('common.toast.removed', { nama: t('profiles.label') }),
    body: t('profiles.confirm.body', { nama: p.name }),
  }, () => DEL(`/api/routers/${state.selected.id}/hotspot/profiles/${encodeURIComponent(p.id)}`))) list.reload();
}
