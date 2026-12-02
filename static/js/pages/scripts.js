/* ═══════════════════════════════════════════════════════════════════════════
   pages/scripts.js - script RouterOS (/system/script)

   Dipakai untuk mengelola skema kadaluarsa voucher ZhaaMon, script
   "ZhaaMon-Voucher-Expiry" (kadaluarsa voucher), "ZhaaMon-Auto-Reboot",
   "ZhaaMon-Cleanup-Disabled", dan "ZhaaMon-Binding-Limit-Sync"
   (auto-sync target queue limit binding). Berbeda dengan scheduler,
   script BISA dijalankan manual lewat tombol "Jalankan".
   ═══════════════════════════════════════════════════════════════════════════ */

import { h } from '../dom.js';
import { GET, POST, DEL } from '../api.js';
import { t, tCount } from '../i18n/index.js';
import { state } from '../state.js';
import { isOff } from '../format.js';
import { iconBtn, pill, rowActions, statusPill } from '../ui/bits.js';
import { makeList } from '../ui/list.js';
import { confirmDo, openForm } from '../ui/dialog.js';
import { act, toast } from '../ui/toast.js';
import { btnTambah, withRouter } from './common.js';
import { zhaamonTombol } from '../ui/zhaamon-setup.js';

export function pageScripts() {
  let list = null;
  return withRouter(
    t('nav.scripts'),
    t('scripts.subtitle'),
    [zhaamonTombol(() => list && list.reload()), btnTambah(() => formScript(list))],
    (el) => {
      list = makeList({
        sortKey: 'name',
        searchKeys: ['name', 'source', 'policy'],
        empty: t('scripts.empty'),
        load: (r) => GET(`/api/routers/${r.id}/system/scripts`),
        columns: [
          {
            key: 'name', label: t('common.name'), sortable: true,
            render: (s) => h('span', { class: 'cell-strong', style: { display: 'inline-flex', alignItems: 'center', gap: '6px' } },
              s.name,
              s.name === 'ZhaaMon-Voucher-Expiry' ? pill('ZHAAEXP', 'info') : null,
              s.name === 'ZhaaMon-Binding-Limit-Sync' ? pill('LIMIT SYNC', 'info') : null),
          },
          { key: 'policy', label: t('scripts.col.policy'), mono: true, render: (s) => s.policy || t('common.not_available') },
          { key: 'run_count', label: t('scheduler.col.run_count'), num: true, render: (s) => s.run_count || '0' },
          { key: 'last_started', label: t('scripts.col.last_started'), render: (s) => s.last_started || t('common.not_available') },
          { key: 'disabled', label: t('common.status'), render: (s) => statusPill(s.disabled) },
          {
            key: '_act', label: '',
            render: (s) => rowActions(
              iconBtn('refresh', t('scripts.run_now'), () => jalankan(s)),
              iconBtn('pencil', t('scripts.view_edit'), () => formScript(list, s)),
              iconBtn('trash', t('common.remove'), () => hapusScript(list, s), 'danger')),
          },
        ],
      });
      el.append(list.el);
      list.reload();
    });
}

async function formScript(list, s) {
  const r = state.selected;
  let values = s ? { name: s.name, source: s.source, policy: s.policy } : {};
  if (!s) {
    await act(async () => { values = await GET(`/api/routers/${r.id}/system/voucher-expiry-template`); });
  }
  return openForm({
    title: s ? t('scripts.form.edit') : t('scripts.form.add'),
    submitText: s ? t('common.save') : t('common.add'),
    values,
    fields: [
      { name: 'name', label: t('common.name'), required: true, wide: true },
      {
        name: 'source', label: t('scripts.form.source'), type: 'textarea', wide: true, required: true,
        hint: values.source === undefined ? t('scripts.hint.source_empty') : t('scripts.hint.source_scheme'),
      },
      { name: 'policy', label: t('scripts.col.policy'), wide: true, hint: t('scripts.hint.policy') },
    ],
    onSubmit: async (v) => {
      const body = { name: v.name.trim(), source: v.source, policy: v.policy.trim() };
      if (s) {
        await POST(`/api/routers/${r.id}/system/scripts/${encodeURIComponent(s.id)}`, body);
      } else {
        await POST(`/api/routers/${r.id}/system/scripts`, body);
      }
      list.reload();
      toast('ok', s ? t('scripts.toast.updated') : t('scripts.toast.added'));
    },
  });
}

/** Jalankan script RouterOS yang dipilih. */
async function jalankan(s) {
  if (await act(() => POST(
    `/api/routers/${state.selected.id}/system/scripts/${encodeURIComponent(s.id)}/run`),
  t('scripts.toast.run', { nama: s.name }))) return true;
  return false;
}

async function hapusScript(list, s) {
  if (await confirmDo({
    title: t('scripts.confirm.title'), danger: true, confirmText: t('common.remove'), okMsg: t('scripts.toast.removed'),
    body: t('scripts.confirm.body', { nama: s.name }),
  }, () => DEL(`/api/routers/${state.selected.id}/system/scripts/${encodeURIComponent(s.id)}`))) list.reload();
}
