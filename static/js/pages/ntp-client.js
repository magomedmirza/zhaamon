import { api, DEL, GET, POST, errHint, errText } from '../api.js';
import { h, withIcon } from '../dom.js';
import { t, tCount } from '../i18n/index.js';
import { state } from '../state.js';
import { card, emptyState, iconBtn, kvItem, loadingState, pill, rowActions } from '../ui/bits.js';
import { confirmDo, openForm } from '../ui/dialog.js';
import { makeTable } from '../ui/table.js';
import { act, toast } from '../ui/toast.js';
import { btnTambah, withRouter } from './common.js';

const LABEL_STATUS = {
  enabled: ['common.active', 'on'],
  stopped: ['common.inactive', 'off'],
  waiting: ['ntp.status.waiting', 'warn'],
  synchronized: ['ntp.status.synchronized', 'on'],
  'using-local-clock': ['ntp.status.local_clock', 'warn'],
};

export function pageNtpClient() {
  const router = state.selected;
  const url = `/api/routers/${router?.id}/system/ntp-client`;
  const serversUrl = `${url}/servers`;
  const put = (path, body) => api(path, { method: 'PUT', body });
  const serverUrl = (server) => `${serversUrl}/${encodeURIComponent(server.id)}`;
  const status = h('div');
  const toggle = h('button', { class: 'btn outline', type: 'button' });
  const clientActions = h('div', { hidden: true }, toggle);
  const refresh = h('button', { class: 'btn ghost', type: 'button', onclick: () => reload() }, withIcon('refresh', t('common.reload')));
  const add = btnTambah(() => formServer(), t('ntp.add_server'));
  const table = makeTable({
    sortKey: 'address',
    empty: t('ntp.empty_servers'),
    columns: [
      { key: 'address', label: t('ntp.col.server'), sortable: true, mono: true },
      { key: 'resolved_address', label: t('ntp.col.target_ip'), mono: true, render: (server) => server.resolved_address || t('common.not_available') },
      { key: 'dynamic', label: t('common.source'), render: (server) => server.dynamic ? pill(t('ntp.source.dynamic'), 'info') : t('ntp.source.static') },
      { key: 'disabled', label: t('common.status'), render: (server) => server.disabled ? pill(t('common.inactive'), 'off') : pill(t('common.active'), 'on') },
      {
        key: '_actions', label: '',
        render: (server) => server.dynamic || !server.id ? null : rowActions(
          iconBtn('pencil', t('ntp.edit_server'), () => formServer(server)),
          iconBtn('trash', t('ntp.remove_server'), () => removeServer(server), 'danger')),
      },
    ],
  });
  const serversCard = card(t('ntp.card.servers'), 'server', table.el);
  let loadId = 0;

  return withRouter(t('nav.ntp-client'), t('ntp.subtitle'), [refresh, add], (el) => {
    el.append(card(t('ntp.card.status'), 'clock', status, clientActions),
      serversCard);
    reload();
  });

  async function reload() {
    const request = ++loadId;
    clientActions.hidden = true;
    add.hidden = true;
    serversCard.hidden = true;
    table.setRows([]);
    status.replaceChildren(loadingState());
    try {
      const config = await GET(url);
      if (request !== loadId) return;
      const [labelKey, color] = LABEL_STATUS[config.status] || [null, 'warn'];
      const label = labelKey ? t(labelKey) : (config.status || t('common.not_available'));
      if (config.sntp) {
        const settings = config.sntp;
        status.replaceChildren(h('div', { class: 'kv' },
          kvItem(t('ntp.field.sntp_client'), pill(label, color)),
          kvItem(t('ntp.field.primary_ntp'), settings.primary_ntp),
          kvItem(t('ntp.field.secondary_ntp'), settings.secondary_ntp),
          ...(settings.server_dns_names == null ? [] : [kvItem(t('ntp.field.dns_names'), settings.server_dns_names)]),
          kvItem(t('ntp.field.active_server'), settings.active_server),
          kvItem(t('ntp.field.last_update_from'), settings.last_update_from),
          kvItem(t('ntp.field.last_update_before'), settings.last_update_before)));
        toggle.replaceChildren(...withIcon('pencil', t('ntp.configure_sntp')));
        toggle.onclick = () => formSntp(config);
        clientActions.hidden = false;
        return;
      }
      status.replaceChildren(h('div', { class: 'kv' },
        kvItem(t('common.status'), pill(label, color)),
        kvItem(t('ntp.field.synced_server'), config.synced_server),
        kvItem(t('ntp.field.stratum'), config.synced_stratum),
        kvItem(t('ntp.field.offset'), config.system_offset),
        kvItem(t('ntp.field.mode'), config.mode),
        kvItem(t('ntp.field.vrf'), config.vrf)));
      table.setRows(config.servers);
      toggle.replaceChildren(...withIcon(config.enabled ? 'stop' : 'check',
        config.enabled ? t('ntp.disable') : t('ntp.enable')));
      toggle.onclick = async () => {
        toggle.disabled = true;
        if (await act(() => put(url, { enabled: !config.enabled }), t('ntp.toast.saved'))) await reload();
        toggle.disabled = false;
      };
      clientActions.hidden = false;
      serversCard.hidden = false;
      add.hidden = false;
    } catch (error) {
      if (request !== loadId) return;
      status.replaceChildren(emptyState('alert', errText(error), errHint(error)));
      table.setRows([]);
    }
  }

  async function formSntp(config) {
    const settings = config.sntp;
    const values = {
      enabled: config.enabled,
      primary_ntp: settings.primary_ntp === '0.0.0.0' ? '' : settings.primary_ntp,
      secondary_ntp: settings.secondary_ntp === '0.0.0.0' ? '' : settings.secondary_ntp,
      server_dns_names: settings.server_dns_names,
    };
    await openForm({
      title: t('ntp.form.sntp_title'),
      values,
      fields: [
        { name: 'enabled', label: t('ntp.form.enable_sntp'), type: 'checkbox' },
        { name: 'primary_ntp', label: t('ntp.field.primary_ntp'), placeholder: t('ntp.placeholder.ip') },
        { name: 'secondary_ntp', label: t('ntp.field.secondary_ntp'), placeholder: t('ntp.placeholder.ip'), wide: settings.server_dns_names == null },
        ...(settings.server_dns_names == null ? [] : [{
          name: 'server_dns_names', label: t('ntp.field.dns_names'), placeholder: 'time.cloudflare.com',
          hint: t('ntp.hint.dns'),
        }]),
      ],
      onSubmit: async (input) => {
        const changes = Object.fromEntries(Object.entries(input).filter(([key, value]) => value !== values[key]));
        if (!Object.keys(changes).length) return;
        await put(url, changes);
        toast('ok', t('ntp.toast.sntp_saved'));
        await reload();
      },
    });
  }

  async function formServer(server) {
    await openForm({
      title: server ? t('ntp.form.edit_server') : t('ntp.form.add_server'),
      fields: [
        { name: 'address', label: t('ntp.form.address'), required: true, value: server?.address || '',
          placeholder: t('ntp.placeholder.host_or_ip'), wide: !server },
        ...(server ? [{ name: 'disabled', label: t('ntp.form.disable_server'), type: 'checkbox', value: server.disabled }] : []),
      ],
      onSubmit: async (values) => {
        const address = values.address.trim();
        if (server) {
          const changes = {};
          if (address !== server.address) changes.address = address;
          if (values.disabled !== server.disabled) changes.disabled = values.disabled;
          if (!Object.keys(changes).length) return;
          await put(serverUrl(server), changes);
        } else {
          await POST(serversUrl, { address });
        }
        toast('ok', server
          ? t('common.toast.updated', { nama: t('ntp.entity.server') })
          : t('common.toast.added', { nama: t('ntp.entity.server') }));
        reload();
      },
    });
  }

  async function removeServer(server) {
    if (await confirmDo({
      title: t('ntp.remove_server'),
      body: t('ntp.confirm.remove', { address: server.address }),
      confirmText: t('common.remove'),
      danger: true,
      okMsg: t('common.toast.removed', { nama: t('ntp.entity.server') }),
    }, () => DEL(serverUrl(server)))) reload();
  }
}
