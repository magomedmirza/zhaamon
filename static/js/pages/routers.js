/* ═══════════════════════════════════════════════════════════════════════════
   pages/routers.js - halaman pengelolaan router

   Kredensial disimpan lokal oleh server; kata sandi tidak pernah dikirim
   kembali ke UI (form edit selalu mulai dengan sandi kosong).
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, withIcon } from '../dom.js';
import { api, GET, POST, DEL, errText, errHint, localizedText } from '../api.js';
import { state } from '../state.js';
import { t } from '../i18n/index.js';
import { memoriHuman, waktuLengkap } from '../format.js';
import { card, iconBtn, pageHead, pill, rowActions } from '../ui/bits.js';
import { wrapPageCards } from '../ui/components/page.js';
import { makeTable } from '../ui/table.js';
import { confirmDialog, openForm, openInfo } from '../ui/dialog.js';
import { act, toast } from '../ui/toast.js';
import { renderRoute } from '../nav.js';
import { pilihRouter, reloadRouters } from '../routers.js';

const DEMO_IDS = ['demo-ros7', 'demo-ros6'];
const isDemoId = (id) => DEMO_IDS.includes(id);

export function pageRouters() {
  const el = h('section', { class: 'page' });
  el.append(pageHead(t('nav.routers'), t('routers.subtitle'), [
    h('button', { class: 'btn', type: 'button', onclick: () => formRouter(null) }, withIcon('plus', t('routers.add'))),
    h('button', { class: 'btn ghost', type: 'button', onclick: () => pakaiDemo('ros7') }, withIcon('play', t('routers.try_demo_ros7'))),
    h('button', { class: 'btn ghost', type: 'button', onclick: () => pakaiDemo('ros6') }, withIcon('play', t('routers.try_demo_ros6'))),
    h('button', { class: 'btn ghost', type: 'button', onclick: () => muat() }, withIcon('refresh', t('common.reload'))),
  ]));

  const table = makeTable({
    sortKey: 'name',
    empty: t('routers.empty'),
    columns: [
      { key: 'name', label: t('common.name'), sortable: true, render: (rt) => h('span', { class: 'cell-strong', text: rt.name }) },
      { key: 'host', label: 'Host', mono: true, render: (rt) => rt.host + ':' + rt.port },
      { key: 'username', label: t('common.username'), render: (rt) => rt.username || t('common.not_available') },
      { key: 'use_tls', label: 'TLS', render: (rt) => {
        if (!rt.use_tls) return pill(t('common.inactive'), 'off');
        return rt.tls_fingerprint ? pill(t('common.active'), 'on') : pill(t('routers.need_fingerprint'), 'warn');
      } },
      {
        key: '_active', label: t('routers.selected'),
        render: (rt) => (state.selected && state.selected.id === rt.id) ? pill(t('common.active'), 'info') : '',
      },
      {
        key: '_act', label: '',
        render: (rt) => {
          const aksi = [
            iconBtn('check', t('routers.set_active'), () => pilihRouter(rt)),
            iconBtn('activity', t('routers.test_connection'), () => ujiRouter(rt)),
          ];
          // Router demo bukan router tersimpan - jangan tampilkan aksi ubah/hapus.
          if (!isDemoId(rt.id)) {
            aksi.push(iconBtn('pencil', t('common.edit'), () => formRouter(rt)));
            if (sumberProfil(rt).length) {
              aksi.push(iconBtn('link', t('routers.link_profile'), () => hubungkanProfil(rt)));
            }
            aksi.push(iconBtn('trash', t('common.remove'), () => hapusRouter(rt), 'danger'));
          }
          return rowActions(...aksi);
        },
      },
    ],
  });

  el.append(card(null, null, table.el));

  async function muat() {
    try {
      const data = await GET('/api/routers');
      state.routers = data;
      table.setRows(data);
    } catch (e) {
      table.setError(errText(e), errHint(e));
    }
  }
  muat();
  return wrapPageCards(el);
}

function statusLines(s) {
  const lines = [
    t('routers.status_model', { value: s.board_name + (s.model ? ' (' + s.model + ')' : '') }),
    t('routers.status_routeros', { value: s.version }),
    t('routers.status_uptime', { value: s.uptime }),
    t('routers.status_cpu', { value: s.cpu_load }),
    t('routers.status_memory', {
      free: memoriHuman(s.free_memory), total: memoriHuman(s.total_memory),
    }),
    t('routers.status_time', { value: waktuLengkap(s.date, s.time) }),
    t('routers.status_hotspot', { active: s.hotspot_active, users: s.hotspot_users }),
  ];
  if (s.partial && s.warnings && s.warnings.length) {
    lines.push('', t('routers.partial_unread'));
    s.warnings.forEach((w, i) => lines.push('  - ' + localizedText((s.warnings_i18n || [])[i], w)));
  }
  return lines.join('\n');
}

async function ujiRouter(rt) {
  try {
    const s = await POST(`/api/routers/${rt.id}/status`);
    openInfo({ title: t('routers.status_title', { nama: rt.name }), body: statusLines(s) });
  } catch (e) {
    toast('err', errText(e), errHint(e));
  }
}

async function formRouter(rt) {
  const sumber = rt ? [] : sumberProfil();
  await openForm({
    title: rt ? t('routers.edit') : t('routers.add'),
    submitText: rt ? t('common.save') : t('dialog.save'),
    fields: [
      { name: 'name', label: t('routers.field_name'), required: true, value: rt ? rt.name : '' },
      { name: 'host', label: t('routers.field_host'), required: true, value: rt ? rt.host : '' },
      { name: 'port', label: t('routers.field_port'), type: 'number', value: rt ? rt.port : 8728 },
      { name: 'username', label: t('routers.field_username'), value: rt ? rt.username : 'admin' },
      {
        name: 'password', label: t('routers.field_password'), type: 'password', value: '', wide: true,
        hint: rt ? t('common.no_change_hint') : '',
      },
      {
        name: 'use_tls', label: t('routers.use_tls'), type: 'checkbox', wide: true,
        value: rt ? !!rt.use_tls : false, hint: t('routers.use_tls'),
      },
      {
        name: 'tls_fingerprint', label: t('routers.fingerprint'), wide: true,
        value: rt ? rt.tls_fingerprint || '' : '', hint: t('routers.fingerprint_hint'),
      },
      ...(sumber.length ? [{
        name: 'profile_source_id', label: t('routers.profile_metadata'), type: 'select', wide: true,
        options: [{ value: '', label: t('routers.separate_metadata') }, ...sumber],
        hint: t('routers.profile_source_hint'),
      }] : []),
    ],
    onSubmit: async (v) => {
      const body = {
        name: v.name.trim(), host: v.host.trim(), port: Number(v.port) || 8728,
        username: v.username.trim(), password: v.password, use_tls: !!v.use_tls,
        tls_fingerprint: v.tls_fingerprint.trim(),
      };
      if (rt) await api(`/api/routers/${rt.id}`, { method: 'PUT', body });
      else await POST('/api/routers', { ...body, profile_source_id: v.profile_source_id || null });
      await reloadRouters();
      toast('ok', rt
        ? t('common.toast.updated', { nama: t('routers.label') })
        : t('common.toast.added', { nama: t('routers.label') }));
      renderRoute();
    },
  });
}

function sumberProfil(rt) {
  return state.routers.filter((router) => !isDemoId(router.id) && router.id !== rt?.id)
    .map((router) => ({ value: router.id, label: `${router.name} (${router.host})` }));
}

async function hubungkanProfil(rt) {
  await openForm({
    title: t('routers.link_profile_title', { nama: rt.name }),
    submitText: t('routers.link'),
    note: t('routers.link_note'),
    fields: [{
      name: 'source_id', label: t('routers.source_entry'), type: 'select', required: true, wide: true,
      options: [{ value: '', label: t('routers.pick_old_profile') }, ...sumberProfil(rt)],
    }],
    onSubmit: async (v) => {
      await POST(`/api/routers/${rt.id}/profile-metadata/link`, { source_id: v.source_id });
      toast('ok', t('routers.metadata_linked'));
    },
  });
}

async function hapusRouter(rt) {
  if (!(await confirmDialog({
    title: t('routers.delete'), danger: true, confirmText: t('common.remove'),
    body: t('routers.delete_body', { nama: rt.name }),
  }))) return;
  if (await act(() => DEL(`/api/routers/${rt.id}`),
    t('common.toast.removed', { nama: t('routers.label') }))) {
    if (state.selected && state.selected.id === rt.id) state.selected = null;
    await reloadRouters();
    renderRoute();
  }
}

function demoRouter(kind) {
  const ros7 = kind === 'ros7';
  return {
    id: ros7 ? 'demo-ros7' : 'demo-ros6',
    name: t(ros7 ? 'routers.demo_ros7_name' : 'routers.demo_ros6_name'),
    host: ros7 ? 'demo-ros7' : 'demo-ros6',
    port: 8728,
    username: 'demo',
    use_tls: false,
  };
}

async function pakaiDemo(kind) {
  state.routers = (state.routers || []).filter((r) => r.id !== 'demo');
  for (const k of ['ros7', 'ros6']) {
    const rt = demoRouter(k);
    if (!state.routers.find((r) => r.id === rt.id)) state.routers.push(rt);
  }
  pilihRouter(demoRouter(kind));
}
