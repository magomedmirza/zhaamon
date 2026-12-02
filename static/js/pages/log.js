/* ═══════════════════════════════════════════════════════════════════════════
   pages/log.js — log hotspot dari router (maks 200 baris terakhir)
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon, withIcon } from '../dom.js';
import { GET, errText, errHint } from '../api.js';
import { state } from '../state.js';
import { card, emptyState, loadingState, spacer, toolbar } from '../ui/bits.js';
import { t, tCount } from '../i18n/index.js';
import { logLine, withRouter } from './common.js';

export function pageLog() {
  return withRouter(t('nav.log'), t('log.subtitle'), [], (el) => {
    const box = h('div', { class: 'log-box' });
    const jumlah = h('span', { class: 'toolbar-count', text: '' });
    const reload = h('button', { class: 'btn ghost sm', type: 'button', onclick: () => muat() }, withIcon('refresh', t('common.reload')));
    el.append(card(t('nav.log'), 'log', toolbar(jumlah, spacer(), reload), box));

    async function muat() {
      box.replaceChildren(loadingState());
      try {
        const data = await GET(`/api/routers/${state.selected.id}/hotspot/log`);
        jumlah.textContent = tCount('log.lines', data.length);
        if (!data.length) { box.replaceChildren(emptyState('log', t('log.empty'))); return; }
        // Spread wajib: array tanpa `…` diubah jadi teks "[object HTMLDivElement],…".
        box.replaceChildren(...data.map(logLine));
      } catch (e) {
        box.replaceChildren(h('div', { class: 'state error' }, icon('alert'),
          h('strong', { text: errText(e) }), errHint(e) ? h('span', { text: errHint(e) }) : null));
      }
    }
    muat();
  });
}
