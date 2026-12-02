/* ═══════════════════════════════════════════════════════════════════════════
   pages/scheduler.js - jadwal router (/system/scheduler)

   Dipakai untuk mengelola jadwal ZhaaMon: "ZhaaMon-Voucher-Expiry" tiap
   menit, "ZhaaMon-Auto-Reboot" harian, "ZhaaMon-Cleanup-Disabled" mingguan,
   dan "ZhaaMon-Binding-Limit-Sync" tiap menit untuk auto-sync target queue
   limit binding. Catatan: RouterOS tidak punya perintah "run" untuk scheduler
   (hanya script yang bisa dijalankan manual, lihat pages/scripts.js).
   ═══════════════════════════════════════════════════════════════════════════ */

import { h } from '../dom.js';
import { GET, POST, DEL } from '../api.js';
import { t, tCount } from '../i18n/index.js';
import { state } from '../state.js';
import { isOff, waktuLengkap } from '../format.js';
import { iconBtn, pill, rowActions, statusPill } from '../ui/bits.js';
import { makeList } from '../ui/list.js';
import { confirmDo, openForm } from '../ui/dialog.js';
import { act, toast } from '../ui/toast.js';
import { btnTambah, withRouter } from './common.js';
import { btnPasangZhaamon, zhaamonTombol } from '../ui/zhaamon-setup.js';

/** "HH:MM:SS" sekarang (lokal), default waktu mulai jadwal baru. */
function jamSekarang() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, '0');
  return `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
}

export function pageScheduler() {
  let list = null;
  return withRouter(
    t('scheduler.heading'),
    t('scheduler.subtitle'),
    [zhaamonTombol(() => list && list.reload()), btnTambah(() => formSched(list))],
    (el) => {
      list = makeList({
        sortKey: 'name',
        searchKeys: ['name', 'comment', 'on_event'],
        empty: t('scheduler.empty'),
        load: (r) => GET(`/api/routers/${r.id}/system/scheduler`),
        columns: [
          {
            key: 'name', label: t('common.name'), sortable: true,
            render: (s) => h('span', { class: 'cell-strong', style: { display: 'inline-flex', alignItems: 'center', gap: '6px' } },
              s.name,
              s.name === 'ZhaaMon-Voucher-Expiry' ? pill('ZHAAEXP', 'info') : null,
              s.name === 'ZhaaMon-Binding-Limit-Sync' ? pill('LIMIT SYNC', 'info') : null),
          },
          {
            key: 'interval',
            label: t('scheduler.col.interval'),
            render: (s) => [
              h('span', { text: s.interval || t('scheduler.once') }),
              s.next_run && !isOff(s.disabled)
                ? h('span', { class: 'cell-sub', text: t('scheduler.next_run', { value: waktuLengkap(s.next_run) }) })
                : null,
            ],
          },
          { key: 'start_date', label: t('scheduler.col.start'), render: (s) => waktuLengkap(s.start_date, s.start_time) },
          { key: 'on_event', label: t('scheduler.col.event'), wrap: true, mono: true, render: (s) => s.on_event || t('common.not_available') },
          { key: 'run_count', label: t('scheduler.col.run_count'), num: true, render: (s) => s.run_count || '0' },
          { key: 'disabled', label: t('common.status'), render: (s) => statusPill(s.disabled) },
          {
            key: '_act', label: '',
            render: (s) => rowActions(
              iconBtn(isOff(s.disabled) ? 'check' : 'stop', isOff(s.disabled) ? t('common.enable') : t('common.disable'), () => toggleSched(list, s)),
              iconBtn('pencil', t('common.edit'), () => formSched(list, s)),
              iconBtn('trash', t('common.remove'), () => hapusSched(list, s), 'danger')),
          },
        ],
      });
      el.append(list.el);
      list.reload();
    });
}

function formSched(list, s) {
  const r = state.selected;
  return openForm({
    title: s ? t('scheduler.form.edit') : t('scheduler.form.add'),
    submitText: s ? t('common.save') : t('common.add'),
    values: s ? {
      name: s.name, on_event: s.on_event, interval: s.interval,
      start_date: s.start_date, start_time: s.start_time, comment: s.comment,
    } : {},
    fields: [
      { name: 'name', label: t('common.name'), required: true, wide: true, value: s ? '' : 'ZhaaMon-Voucher-Expiry' },
      {
        name: 'on_event', label: t('scheduler.form.event'), wide: true, required: true,
        value: s ? '' : '/system script run ZhaaMon-Voucher-Expiry',
        hint: t('scheduler.hint.event'),
      },
      {
        name: 'interval', label: t('scheduler.col.interval'), type: 'duration', defaultUnit: 'm',
        value: s ? '' : '1m', hint: t('scheduler.hint.interval'),
      },
      {
        name: 'start_time', label: t('scheduler.form.start_time'), type: 'time', step: '1',
        value: s ? '' : jamSekarang(), hint: t('scheduler.hint.start_time'),
      },
      {
        name: 'start_date', label: t('scheduler.form.start_date'), type: 'date',
        value: s ? '' : '', hint: t('scheduler.hint.start_date'),
      },
      { name: 'comment', label: t('common.comment'), wide: true, value: s ? '' : t('scheduler.default.comment') },
      ...(s ? [{ name: 'disabled', label: t('common.disable'), type: 'checkbox', wide: true, value: isOff(s.disabled), hint: t('scheduler.hint.pause') }] : []),
    ],
    onSubmit: async (v) => {
      const body = {
        name: v.name.trim(), on_event: v.on_event.trim(), interval: v.interval.trim(),
        start_date: (v.start_date || '').trim(), start_time: (v.start_time || '').trim(),
        comment: (v.comment || '').trim(),
      };
      if (s) {
        body.disabled = v.disabled ? 'yes' : 'no';
        await POST(`/api/routers/${r.id}/system/scheduler/${encodeURIComponent(s.id)}`, body);
      } else {
        await POST(`/api/routers/${r.id}/system/scheduler`, body);
      }
      list.reload();
      toast('ok', s ? t('scheduler.toast.updated') : t('scheduler.toast.added'));
    },
  });
}

async function toggleSched(list, s) {
  const off = isOff(s.disabled);
  if (await act(() => POST(
    `/api/routers/${state.selected.id}/system/scheduler/${encodeURIComponent(s.id)}`,
    { disabled: off ? 'no' : 'yes' }),
  off ? t('scheduler.toast.enabled') : t('scheduler.toast.disabled'))) list.reload();
}

async function hapusSched(list, s) {
  if (await confirmDo({
    title: t('scheduler.confirm.title'), danger: true, confirmText: t('common.remove'), okMsg: t('scheduler.toast.removed'),
    body: t('scheduler.confirm.body', { nama: s.name }),
  }, () => DEL(`/api/routers/${state.selected.id}/system/scheduler/${encodeURIComponent(s.id)}`))) list.reload();
}
