/* ═══════════════════════════════════════════════════════════════════════════
   pages/binding.js — IP binding (bypass/blokir per MAC) + cookie hotspot
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, withIcon } from '../dom.js';
import { GET, POST, DEL, localizedText } from '../api.js';
import { state } from '../state.js';
import { isOff, macNormal } from '../format.js';
import { go, routeQuery } from '../nav.js';
import { iconBtn, pill, rowActions, statusPill } from '../ui/bits.js';
import { makeCards } from '../ui/cards.js';
import { makeList } from '../ui/list.js';
import { confirmDialog, confirmDo, openForm, openInfo } from '../ui/dialog.js';
import { act, toast } from '../ui/toast.js';
import { t, tCount } from '../i18n/index.js';
import { btnTambah, withRouter } from './common.js';

const URL_LIMIT_SYNC = (id) => `/api/routers/${id}/hotspot/ip-bindings/limit-sync`;

/** Baris status dan aksi auto-sync target limit dari MAC. */
function autoSyncTools(rid, setelah) {
  const baris = h('div', { class: 'setup-tools no-print' });
  muatAutoSync(rid, baris, setelah);
  return baris;
}

async function muatAutoSync(rid, baris, setelah) {
  baris.replaceChildren(h('span', { class: 'hint', text: t('binding.checking_auto_sync') }));
  let st;
  try {
    st = await GET(URL_LIMIT_SYNC(rid));
  } catch (e) {
    baris.replaceChildren(
      pill(t('binding.auto_sync_unreadable'), 'off'),
      h('button', {
        class: 'btn ghost', type: 'button',
        onclick: () => muatAutoSync(rid, baris, setelah),
      }, withIcon('refresh', t('common.retry'))));
    return;
  }
  const anak = [
    st.terpasang ? pill(t('binding.auto_sync_installed'), 'on') : pill(t('binding.auto_sync_incomplete'), 'off'),
  ];
  if (st.jadwal_ada && st.interval) anak.push(pill(t('binding.schedule_interval', { label: st.interval }), 'info'));
  if (st.queue_bertag > 0) anak.push(pill(tCount('binding.limits_monitored', st.queue_bertag), 'info'));
  if (st.script_lama || st.script_perlu_perbaikan || st.script_tanpa_cleanup) {
    const label = st.script_perlu_perbaikan ? t('binding.fix_auto_sync_script')
      : st.script_lama ? t('binding.enable_mac_tag') : t('binding.enable_queue_cleanup');
    anak.push(h('button', {
      class: 'btn outline', type: 'button',
      onclick: () => upgradeAutoSync(rid, label, baris, setelah),
    }, label));
  } else if (st.script_ada && st.script_standar === false) {
    anak.push(pill(t('binding.check_mac_tag_custom'), 'warn'));
  }
  if (st.script_perlu_perbaikan) {
    baris.replaceChildren(...anak);
    return;
  }
  const tombol = h('button', {
    class: 'btn ghost', type: 'button',
    onclick: async () => {
      tombol.disabled = true;
      try {
        await jalankanAutoSync(rid, st.terpasang, baris, setelah);
      } finally {
        tombol.disabled = false;
      }
    },
  }, withIcon('refresh', st.terpasang ? t('binding.run_auto_sync_now') : t('binding.install_auto_sync')));
  baris.replaceChildren(...anak, tombol);
}

async function upgradeAutoSync(rid, label, baris, setelah) {
  if (await confirmDo({
    title: label,
    confirmText: t('binding.update_script'),
    body: t('binding.upgrade_auto_sync_body'),
    okMsg: t('binding.toast.auto_sync_updated'),
  }, () => POST(`${URL_LIMIT_SYNC(rid)}/upgrade`))) await muatAutoSync(rid, baris, setelah);
}

async function jalankanAutoSync(rid, terpasang, baris, setelah) {
  if (!terpasang && !await confirmDialog({
    title: t('binding.install_auto_sync_title'),
    confirmText: t('binding.install'),
    body: t('binding.install_auto_sync_body'),
  })) return;

  let hasil;
  const sukses = await act(async () => {
    hasil = await POST(URL_LIMIT_SYNC(rid));
  });
  if (sukses) {
    if (hasil.dibuat === 'tidak ada') toast('ok', t('binding.toast.auto_sync_run'));
    else laporanAutoSync(hasil);
    setelah();
  }
  await muatAutoSync(rid, baris, setelah);
}

function laporanAutoSync(hasil) {
  const s = hasil.status || {};
  const baris = [
    [t('binding.report_created'), hasil.dibuat || t('common.none')],
    [t('binding.report_script'), s.script_ada ? t('binding.report_present') : t('binding.report_absent')],
    [t('binding.report_schedule'), s.jadwal_ada ? t('binding.report_present') : t('binding.report_absent')],
    [t('binding.report_interval'), s.interval || '-'],
    [t('binding.report_monitored'), String(s.queue_bertag == null ? '-' : s.queue_bertag)],
  ];
  const body = h('div', { class: 'setup-report' },
    h('table', { class: 'kv' }, ...baris.map(([k, v]) =>
      h('tr', {}, h('th', { text: k }), h('td', { text: v })))),
    ...(hasil.catatan || []).map((c, i) =>
      h('div', { class: 'field-note' }, h('span', { text: localizedText((hasil.catatan_i18n || [])[i], c) }))));
  openInfo({ title: t('binding.report_title'), body });
}

export function pageBinding() {
  let list = null;
  const query = routeQuery();
  const mac = macNormal(query.get('mac'));
  const hostname = query.get('hostname');
  const host = mac ? {
    mac, address: query.get('address') || '',
    comment: hostname === null ? '' : hostname.trim() || '-',
  } : null;
  const awal = location.hash;
  const hapusAksiBuka = () => {
    if (query.get('buka') === '1' && location.hash === awal) {
      query.delete('buka');
      history.replaceState(null, '', `#/binding?${query}`);
    }
  };
  return withRouter(t('nav.binding'), t('binding.subtitle'),
    [btnTambah(() => {
      hapusAksiBuka();
      formBinding(list, null, host);
    })], (el) => {
      list = makeList({
        searchKeys: ['mac', 'address', 'ip_aktif', 'comment'],
        empty: mac ? t('binding.empty_for', { label: mac }) : t('binding.empty'),
        info: mac ? h('div', { class: 'row-actions' },
          pill(mac, 'info'), h('a', { href: '#/binding', text: t('binding.show_all') })) : null,
        load: async (r) => {
          const rows = await GET(`/api/routers/${r.id}/hotspot/ip-bindings`);
          const cocok = mac ? rows.filter((row) => macNormal(row.mac) === mac) : rows;
          if (host && query.get('buka') === '1' && el.isConnected &&
              location.hash === awal && state.selected?.id === r.id) {
            hapusAksiBuka();
            if (cocok.length <= 1 && !document.getElementById('modal')?.open) {
              formBinding(list, cocok[0] || null, host);
            }
          }
          return cocok;
        },
        columns: [
          { key: 'mac', label: t('binding.mac'), mono: true, render: (b) => h('span', { class: 'cell-strong', text: b.mac }) },
          {
            key: 'address', label: t('common.address'), mono: true,
            render: (b) => b.ip_aktif
              ? h('span', { class: 'cell-strong', title: t('binding.current_ip_title') }, b.ip_aktif)
              : (b.address || t('common.not_available')),
          },
          { key: 'type', label: t('binding.type'), render: (b) => pill(b.type || 'regular', b.type === 'blocked' ? 'off' : (b.type === 'bypassed' ? 'info' : null)) },
          { key: 'limit', label: t('common.limit'), render: (b) => (b.limit_down && b.limit_up)
            ? pill(t('binding.limit_value', { n: b.limit_down, count: b.limit_up }), 'info')
            : h('span', { text: t('common.not_available') }) },
          { key: 'server', label: t('binding.server'), render: (b) => b.server || t('common.not_available') },
          { key: 'comment', label: t('common.comment'), wrap: true, render: (b) => b.comment || '' },
          { key: 'disabled', label: t('common.status'), render: (b) => statusPill(b.disabled) },
          {
            key: '_act', label: '',
            render: (b) => rowActions(
              iconBtn('pencil', t('common.edit'), () => formBinding(list, b, host)),
              iconBtn('sliders', t('binding.set_limit'), () => formLimit(list, b)),
              ...((b.limit_down && b.limit_up)
                ? [iconBtn('x', t('binding.remove_limit'), () => hapusLimit(list, b), 'danger')]
                : []),
              iconBtn(isOff(b.disabled) ? 'check' : 'stop', isOff(b.disabled) ? t('common.enable') : t('common.disable'), () => toggleBinding(list, b)),
              iconBtn('trash', t('common.remove'), () => hapusBinding(list, b), 'danger')),
          },
        ],
      });
      el.append(autoSyncTools(state.selected.id, () => list.reload()), list.el);
      list.reload();
    });
}

async function formBinding(list, b = null, host = null) {
  const r = state.selected;
  const edit = Boolean(b);
  const url = edit
    ? `/api/routers/${r.id}/hotspot/ip-bindings/${encodeURIComponent(b.id)}`
    : `/api/routers/${r.id}/hotspot/ip-bindings`;
  const bersih = (v) => {
    const s = (v || '').trim();
    if (!s || s === '-') return '';
    // RouterOS memakai wildcard ini untuk binding MAC-only; kosongkan di form.
    if (['0.0.0.0', '0.0.0.0/0', '::', '::/0'].includes(s)) return '';
    return s;
  };
  await openForm({
    title: edit ? t('binding.edit_title', { label: b.mac || b.address }) : t('binding.add_title'),
    submitText: edit ? t('common.save') : t('common.add'),
    note: edit ? t('binding.edit_note') : t('binding.add_note'),
    values: edit ? {
      mac: bersih(b.mac), address: bersih(b.address),
      binding_type: b.type || 'regular', comment: b.comment?.trim() ? b.comment : host?.comment || '',
    } : host ? { mac: host.mac, address: bersih(host.address), comment: host.comment } : undefined,
    fields: [
      { name: 'mac', label: t('binding.mac_address'), required: true, placeholder: 'XX:XX:XX:XX:XX:XX' },
      { name: 'address', label: t('binding.ip_address'), placeholder: t('binding.ip_placeholder') },
      {
        name: 'binding_type', label: t('binding.type'), type: 'select', value: 'regular', wide: true,
        options: [
          { value: 'regular', label: t('binding.type_regular') },
          { value: 'bypassed', label: t('binding.type_bypassed') },
          { value: 'blocked', label: t('binding.type_blocked') },
        ],
      },
      ...(edit ? [] : [
        { section: t('binding.limit_section') },
        { name: 'limit_down', label: t('binding.download_mbps'), type: 'number', min: 0.1, step: 0.1, placeholder: t('common.example', { value: '10' }), hint: t('common.no_limit_hint') },
        { name: 'limit_up', label: t('binding.upload_mbps'), type: 'number', min: 0.1, step: 0.1, placeholder: t('common.example', { value: '2' }), hint: t('binding.upload_hint') },
      ]),
      { name: 'comment', label: t('common.comment'), wide: true },
    ],
    onSubmit: async (v) => {
      const isi = {
        mac: v.mac.trim(), address: v.address.trim(),
        binding_type: v.binding_type, comment: v.comment.trim(),
      };
      if (!edit) {
        isi.limit_down = v.limit_down;
        isi.limit_up = v.limit_up;
      }
      await POST(url, isi);
      toast('ok', edit ? t('binding.toast.updated') : t('binding.toast.added'));
      if (host && macNormal(isi.mac) !== host.mac) go('binding');
      else list.reload();
    },
  });
}

/** Form limit bandwidth — memakai endpoint /limit yang dikerjakan server
 *  sebagai simple queue di RouterOS. */
async function formLimit(list, b) {
  const rid = state.selected.id;
  const url = `/api/routers/${rid}/hotspot/ip-bindings/${encodeURIComponent(b.id)}/limit`;
  let awal = { limit_down: b.limit_down || '', limit_up: b.limit_up || '' };
  try {
    const cur = await GET(url);
    awal = { limit_down: cur.down || '', limit_up: cur.up || '' };
  } catch (e) { /* pakai nilai yang sudah ada di baris tabel */ }

  await openForm({
    title: t('binding.limit_title', { label: b.mac || b.address }),
    submitText: t('binding.save_limit'),
    note: (b.address && b.address !== '-'
      ? t('binding.limit_note_with_ip')
      : t('binding.limit_note_without_ip'))
      + t('binding.limit_note_routeros'),
    values: awal,
    fields: [
      { name: 'limit_down', label: t('binding.download_mbps'), type: 'number', min: 0.1, step: 0.1, required: true, hint: t('binding.to_device') },
      { name: 'limit_up', label: t('binding.upload_mbps'), type: 'number', min: 0.1, step: 0.1, required: true, hint: t('binding.from_device') },
    ],
    onSubmit: async (v) => {
      await POST(url, { limit_down: v.limit_down, limit_up: v.limit_up });
      toast('ok', t('binding.toast.limit_saved'));
      list.reload();
    },
  });
}

async function hapusLimit(list, b) {
  if (await confirmDo({
    title: t('binding.remove_limit_title'), danger: true, confirmText: t('common.remove'), okMsg: t('binding.toast.limit_removed'),
    body: t('binding.confirm_remove_limit', { n: b.limit_down, count: b.limit_up, label: b.mac }),
  }, () => DEL(`/api/routers/${state.selected.id}/hotspot/ip-bindings/${encodeURIComponent(b.id)}/limit`))) list.reload();
}

async function toggleBinding(list, b) {
  const off = isOff(b.disabled);
  if (await act(() => POST(`/api/routers/${state.selected.id}/hotspot/ip-bindings/${encodeURIComponent(b.id)}`, { disabled: off ? 'no' : 'yes' }),
    off ? t('binding.toast.enabled') : t('binding.toast.disabled'))) list.reload();
}

async function hapusBinding(list, b) {
  if (await confirmDo({
    title: t('binding.delete_title'), danger: true, confirmText: t('common.remove'), okMsg: t('binding.toast.deleted'),
    body: t('binding.confirm_delete', { label: b.mac }),
  }, () => DEL(`/api/routers/${state.selected.id}/hotspot/ip-bindings/${encodeURIComponent(b.id)}`))) list.reload();
}

/** Pasangan label-nilai untuk kartu cookie. */
function kvCookie(label, value) {
  const dd = h('dd', { class: 'kv-value' });
  dd.textContent = value === null || value === undefined || value === ''
    ? t('common.not_available') : String(value);
  return h('div', { class: 'kv-item' },
    h('dt', { class: 'kv-label', text: label }), dd);
}

/** Satu kartu cookie hotspot. */
function kartuCookie(c, list) {
  return h('article', { class: 'data-card' },
    h('div', { class: 'data-card-head' },
      h('div', { class: 'data-card-title' },
        h('strong', { text: c.user || t('common.not_available') }),
        h('span', { class: 'data-sub' },
          h('span', { class: 'mono', text: c.host || t('common.not_available') }))),
      pill(c.server || t('common.not_available'), 'info')),
    h('dl', { class: 'data-meta' },
      kvCookie(t('binding.mac'), c.mac),
      kvCookie(t('binding.server'), c.server),
      kvCookie(t('binding.ttl'), c.ttl)),
    rowActions(iconBtn('trash', t('common.remove'), () => hapusCookie(list, c), 'danger')));
}

export function pageCookies() {
  let list = null;
  return withRouter(t('nav.cookies'), t('binding.cookies_subtitle'),
    [h('button', { class: 'btn danger', type: 'button', onclick: () => hapusSemuaCookie(list) }, withIcon('trash', t('binding.delete_all')))],
    (el) => {
      list = makeCards({
        sortKey: 'user',
        searchKeys: ['user', 'host', 'mac'],
        empty: t('binding.cookies_empty'),
        pageSize: 10,
        load: (r) => GET(`/api/routers/${r.id}/hotspot/cookies`),
        render: (c) => kartuCookie(c, list),
      });
      el.append(list.el);
      list.reload();
    });
}

async function hapusCookie(list, c) {
  if (await act(() => DEL(`/api/routers/${state.selected.id}/hotspot/cookies/${encodeURIComponent(c.id)}`), t('binding.toast.cookie_deleted'))) list.reload();
}

async function hapusSemuaCookie(list) {
  if (await confirmDo({
    title: t('binding.cookies_delete_all_title'), danger: true, confirmText: t('binding.delete_all'), okMsg: t('binding.toast.all_cookies_deleted'),
    body: t('binding.confirm_delete_all_cookies'),
  }, async () => { await DEL(`/api/routers/${state.selected.id}/hotspot/cookies`); })) list.reload();
}
