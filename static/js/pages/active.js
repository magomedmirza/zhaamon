/* ═══════════════════════════════════════════════════════════════════════════
   pages/active.js — sesi hotspot yang sedang berjalan + daftar host terdeteksi
   ═══════════════════════════════════════════════════════════════════════════ */

import { h } from '../dom.js';
import { GET, DEL } from '../api.js';
import { state } from '../state.js';
import { zhaaexpEpoch, jamTanggal, macNormal } from '../format.js';
import { iconBtn, pill, rowActions } from '../ui/bits.js';
import { makeList } from '../ui/list.js';
import { confirmDo } from '../ui/dialog.js';
import { t, tCount } from '../i18n/index.js';
import { withRouter } from './common.js';

export function pageActive() {
  let list = null;
  return withRouter(t('nav.active'), t('active.subtitle'), [], (el) => {
    list = makeList({
      searchKeys: ['user', 'ip', 'mac'],
      empty: t('active.empty'),
      load: (r) => GET(`/api/routers/${r.id}/hotspot/active`),
      columns: [
        { key: 'user', label: t('nav.short.users'), sortable: true, render: (a) => h('span', { class: 'cell-strong', text: a.user }) },
        { key: 'ip', label: t('active.ip'), mono: true, render: (a) => a.ip },
        { key: 'mac', label: t('binding.mac'), mono: true, render: (a) => a.mac },
        { key: 'uptime', label: t('active.uptime'), render: (a) => a.uptime },
        {
          key: '_act', label: '',
          render: (a) => rowActions(iconBtn('plug', t('active.disconnect'), () => putusSesi(list, a), 'danger')),
        },
      ],
    });
    el.append(list.el);
    list.reload();
  });
}

async function putusSesi(list, a) {
  if (await confirmDo({
    title: t('active.disconnect'), danger: true, confirmText: t('active.disconnect_confirm'), okMsg: t('active.toast.disconnected'),
    body: t('active.confirm_disconnect', { label: a.user, sumber: a.ip }),
  }, () => DEL(`/api/routers/${state.selected.id}/hotspot/active/${encodeURIComponent(a.id)}`))) list.reload();
}

export function pageHosts() {
  let list = null;
  return withRouter(t('nav.hosts'), t('active.hosts_subtitle'), [], (el) => {
    list = makeList({
      searchKeys: ['hostname', 'mac', 'address', 'status', 'comment'],
      empty: t('active.hosts_empty'),
      load: (r) => GET(`/api/routers/${r.id}/hotspot/hosts`),
      columns: [
        { key: 'hostname', label: t('active.host_name'), sortable: true, wrap: true,
          render: (v) => v.hostname ? linkBindingHost(v, v.hostname) : t('common.not_available') },
        { key: 'mac', label: t('binding.mac'), mono: true, render: (v) => v.hostname
          ? h('span', { class: 'cell-strong', text: v.mac }) : linkBindingHost(v, v.mac) },
        { key: 'address', label: t('common.address'), mono: true, render: (v) => v.address },
        { key: 'server', label: t('binding.server'), render: (v) => v.server || t('common.not_available') },
        {
          key: 'status', label: t('common.status'),
          render: (v) => pill(v.status || t('common.not_available'), {
            Authorized: 'on', Bypassed: 'info', Dynamic: 'info', Static: null,
          }[v.status] || null),
        },
        { key: 'comment', label: t('common.comment'), wrap: true, render: (v) => {
          const c = v.comment || '';
          const exp = zhaaexpEpoch(c);
          if (exp != null) {
            const lewat = exp * 1000 <= Date.now();
            return pill(lewat ? t('users.expired', { label: jamTanggal(exp) }) : t('users.valid_until', { label: jamTanggal(exp) }), lewat ? 'off' : 'warn');
          }
          if (!c) return t('common.not_available');
          if (c.length <= 36) return c;
          return h('span', { title: c, text: c.slice(0, 36) + '...' });
        } },
        {
          key: '_act', label: '',
          render: (v) => rowActions(iconBtn('trash', t('common.remove'), () => hapusHost(list, v), 'danger')),
        },
      ],
    });
    el.append(list.el);
    list.reload();
  });
}

function linkBindingHost(host, label) {
  const mac = macNormal(host.mac);
  if (!mac) return label || t('common.not_available');
  const sumberKey = {
    arp: 'active.source_arp', dhcp: 'active.source_dhcp', 'arp-comment': 'active.source_arp_comment',
  }[host.hostname_source];
  const sumber = sumberKey ? t(sumberKey) : '';
  const params = new URLSearchParams({ mac, address: host.address || '', hostname: host.hostname || '', buka: '1' });
  return h('a', {
    class: 'cell-strong', href: `#/binding?${params}`,
    'aria-label': t('active.manage_binding_aria', { label }),
    title: sumber ? t('active.manage_binding_source', { label: sumber }) : t('active.manage_binding'), text: label,
  });
}

async function hapusHost(list, v) {
  if (await confirmDo({
    title: t('active.delete_host'), danger: true, confirmText: t('common.remove'), okMsg: t('active.toast.host_deleted'),
    body: t('active.confirm_delete_host', { label: v.mac }),
  }, () => DEL(`/api/routers/${state.selected.id}/hotspot/hosts/${encodeURIComponent(v.id)}`))) list.reload();
}
