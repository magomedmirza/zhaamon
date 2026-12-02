/* ═══════════════════════════════════════════════════════════════════════════
   pages/dashboard.js - ringkasan kondisi router dan log terakhir
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon } from '../dom.js';
import { GET, POST, errText, errHint, localizedText } from '../api.js';
import { t, tCount } from '../i18n/index.js';
import { state } from '../state.js';
import { memoriHuman, waktuLengkap } from '../format.js';
import { card, emptyState, kvItem, loadingState, pageHead, pill, statCard } from '../ui/bits.js';
import { wrapPageCards } from '../ui/components/page.js';
import { cpuAccent, logLine, needRouter } from './common.js';

export function pageDashboard() {
  const el = h('section', { class: 'page' });
  el.append(pageHead(t('nav.dashboard'), t('dashboard.subtitle')));
  if (!state.selected) { el.append(needRouter()); return el; }
  const r = state.selected;

  const kv = h('div', { class: 'kv' });
  const warn = h('div');
  const statGrid = h('div', { class: 'stat-grid' });
  const logBox = h('div', { class: 'log-box' });

  const statusPanel = card(t('dashboard.card.status', { nama: r.name }), 'server', kv, warn, statGrid);
  statusPanel.classList.add('router-status');
  el.append(
    statusPanel,
    card(t('dashboard.card.log'), 'log', logBox));

  async function muatStatus() {
    kv.replaceChildren(loadingState());
    warn.replaceChildren();
    statGrid.replaceChildren();
    try {
      const s = await POST(`/api/routers/${r.id}/status`);
      const major = { ros6: '6', ros7: '7', ros8plus: '8+' }[s.family];
      const family = major ? t('dashboard.routeros_family', { major }) : '';
      const versi = family && s.version ? `${family} ${s.version}` : (s.version || '-');
      const cpu = s.cpu && s.cpu !== '-' ? s.cpu : '';
      const cpuCount = s.cpu_count && s.cpu_count !== '-' ? s.cpu_count : '';
      const cpuFreq = s.cpu_frequency && s.cpu_frequency !== '-' ? s.cpu_frequency + ' MHz' : '';
      const prosesor = [cpu, cpuCount ? cpuCount + ' ' + (cpuCount === '1' ? t('dashboard.processor.core') : t('dashboard.processor.cores')) : '', cpuFreq].filter(Boolean).join(', ') || '-';
      const merek = s.platform && s.platform !== '-' ? s.platform : 'MikroTik';
      const arsitektur = s.architecture_name && s.architecture_name !== '-' ? s.architecture_name : '-';
      kv.replaceChildren(
        kvItem(t('dashboard.field.connection'), pill(s.partial ? t('dashboard.connection.partial') : t('dashboard.connection.online'), s.partial ? 'warn' : 'on')),
        kvItem(t('dashboard.field.uptime'), s.uptime),
        kvItem(t('dashboard.field.routeros'), versi),
        kvItem(t('dashboard.field.brand'), merek),
        kvItem(t('dashboard.field.model'), s.board_name + (s.model ? ' (' + s.model + ')' : '')),
        kvItem(t('dashboard.field.processor'), prosesor),
        kvItem(t('dashboard.field.architecture'), arsitektur),
        kvItem(t('dashboard.field.router_time'), waktuLengkap(s.date, s.time)),
        kvItem(t('dashboard.field.hotspot'), t('dashboard.hotspot_summary', { n: s.hotspot_active, count: s.hotspot_users })));
      statGrid.replaceChildren(
        statCard('wifi', t('dashboard.stat.hotspot_active'), s.hotspot_active),
        statCard('users', t('dashboard.stat.users'), s.hotspot_users),
        statCard('activity', t('dashboard.stat.cpu'), s.cpu_load, cpuAccent(s.cpu_load)),
        statCard('database', t('dashboard.stat.memory'),
          memoriHuman(s.free_memory) + ' / ' + memoriHuman(s.total_memory)));
      if (s.partial && s.warnings && s.warnings.length) {
        warn.replaceChildren(h('div', { class: 'warn-box' }, icon('alert'),
          h('div', {}, h('strong', { text: t('status.warning.primary') }),
            h('ul', {}, s.warnings.map((w, i) =>
              h('li', { text: localizedText((s.warnings_i18n || [])[i], w) }))))));
      }
    } catch (e) {
      kv.replaceChildren(h('div', { class: 'state error' }, icon('alert'),
        h('strong', { text: errText(e) }), errHint(e) ? h('span', { text: errHint(e) }) : null));
    }
  }

  async function muatLog() {
    logBox.replaceChildren(loadingState());
    try {
      const list = await GET(`/api/routers/${r.id}/hotspot/log`);
      if (!list.length) { logBox.replaceChildren(emptyState(null, t('dashboard.log.empty'))); return; }
      logBox.replaceChildren(...list.slice(0, 8).map(logLine));
    } catch (e) {
      logBox.replaceChildren(h('div', { class: 'state error' }, h('span', { text: errText(e) })));
    }
  }

  (async () => { await muatStatus(); await muatLog(); })();
  return wrapPageCards(el);
}
