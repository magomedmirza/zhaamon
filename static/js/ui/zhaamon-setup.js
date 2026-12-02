/* ═══════════════════════════════════════════════════════════════════════════
   ui/zhaamon-setup.js - pemasangan skema kadaluarsa ZhaaMon sekali klik

   Memasang 4 script + jadwalnya: "ZhaaMon-Voucher-Expiry",
   "ZhaaMon-Auto-Reboot", "ZhaaMon-Cleanup-Disabled", dan
   "ZhaaMon-Binding-Limit-Sync" (auto-sync target queue limit binding).
   Lalu melaporkan keadaan sebenarnya (NTP, profil ber-on-login, apa yang
   dibuat). Dipakai halaman Jadwal & Script Router supaya tombolnya selalu
   di tempat yang sama.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h } from '../dom.js';
import { GET, POST, localizedText } from '../api.js';
import { t } from '../i18n/index.js';
import { state } from '../state.js';
import { pill } from './bits.js';
import { confirmDialog, openInfo } from './dialog.js';
import { act } from './toast.js';
import { btnTambah } from '../pages/common.js';

const URL_SETUP = (id) => `/api/routers/${id}/system/setup-zhaamon`;

/** Tombol "Pasang ZhaaMon" / "Pasang ulang" (untuk baris aksi halaman). */
export function btnPasangZhaamon(setelah, timpa = false) {
  const btn = btnTambah(() => pasang(timpa, setelah), timpa ? t('setup.reinstall') : t('setup.install'));
  if (timpa) btn.classList.add('outline');
  return btn;
}

/**
 * Baris status skema (pill) + tombol pasang. Elemen langsung dikembalikan,
 * isinya diisi sendiri setelah status dibaca dari router.
 */
export function zhaamonTombol(setelah) {
  const baris = h('div', { class: 'setup-tools no-print' },
    h('span', { class: 'hint', text: t('setup.checking') }));
  if (state.selected) muat(baris, setelah);
  return baris;
}

async function muat(baris, setelah) {
  baris.replaceChildren(h('span', { class: 'hint', text: t('setup.checking') }));
  let st = null;
  try {
    st = await GET(URL_SETUP(state.selected.id));
  } catch (e) {
    // Status gagal dibaca? Jangan kunci fitur, tetap sediakan tombol pasang.
    baris.replaceChildren(pill(t('setup.status_unread'), 'off'), btnPasangZhaamon(setelah));
    return;
  }
  const anak = [
    st.terpasang ? pill(t('setup.ready'), 'on') : pill(t('setup.not_installed'), 'off'),
    st.ntp_siap ? pill(t('setup.ntp_synced'), 'on') : pill(t('setup.ntp_unsynced'), 'warn'),
  ];
  if (st.profil_onlogin > 0) anak.push(pill(t('setup.profile_count', { n: st.profil_onlogin }), 'info'));
  if (!st.ntp_siap) anak.push(h('a', { class: 'btn ghost sm', href: '#/ntp-client', text: t('setup.open_ntp') }));
  if (st.sync_terpasang) anak.push(pill(t('setup.sync_ready'), 'on'));
  else if (st.script_sync_ada || st.jadwal_sync_ada) anak.push(pill(t('setup.sync_incomplete'), 'warn'));
  anak.push(st.terpasang
    ? btnPasangZhaamon(setelah, true)
    : btnPasangZhaamon(setelah));
  baris.replaceChildren(...anak);
}

/** `timpa` = tulis ulang script & jadwal yang sudah ada. */
async function pasang(timpa, setelah) {
  const ok = await confirmDialog({
    title: timpa ? t('setup.confirm.reinstall_title') : t('setup.confirm.install_title'),
    confirmText: timpa ? t('setup.reinstall') : t('setup.install_now'),
    danger: timpa,
    body: h('div', { class: 'setup-body' },
      h('p', { text: timpa
        ? t('setup.confirm.rewrite')
        : t('setup.confirm.install') }),
      h('ul', {},
        h('li', { text: t('setup.script.expiry') }),
        h('li', { text: t('setup.script.reboot') }),
        h('li', { text: t('setup.script.cleanup') }),
        h('li', { text: t('setup.script.sync') }),
        h('li', { text: timpa
          ? t('setup.confirm.overwrite')
          : t('setup.confirm.keep') })),
      h('p', { class: 'hint', text: t('setup.confirm.hint') })),
  });
  if (!ok) return;

  let hasil = null;
  if (!(await act(async () => {
    hasil = await POST(URL_SETUP(state.selected.id), { timpa });
  }, t('setup.toast.installed')))) return;
  laporan(hasil);
  if (setelah) setelah();
}

/** Tampilkan hasil (status + catatan) supaya pemasangan tidak "buta". */
function laporan(hasil) {
  const s = hasil.status || {};
  const baris = [
    [t('setup.report.created'), hasil.dibuat || t('setup.value.none')],
    [t('setup.report.scripts'), s.script_ada ? t('setup.value.present') : t('setup.value.absent')],
    [t('setup.report.schedules'), s.jadwal_ada ? t('setup.value.present') : t('setup.value.absent')],
    [t('setup.report.script_sync'), s.script_sync_ada ? t('setup.value.present') : t('setup.value.absent')],
    [t('setup.report.schedule_sync'), s.jadwal_sync_ada ? t('setup.value.present') : t('setup.value.absent')],
    [t('setup.report.ntp'), s.ntp_siap ? t('setup.value.synced')
      : t('setup.value.not_ready', { status: s.ntp_status || t('common.unknown') })],
    [t('setup.report.profiles'), String(s.profil_onlogin == null ? '-' : s.profil_onlogin)],
  ];
  const body = h('div', { class: 'setup-report' },
    h('table', { class: 'kv' }, ...baris.map(([k, v]) =>
      h('tr', {}, h('th', { text: k }), h('td', { text: v })))),
    ...(hasil.catatan || []).map((c, i) =>
      h('div', { class: 'field-note' }, h('span', { text: localizedText((hasil.catatan_i18n || [])[i], c) }))));
  openInfo({ title: t('setup.report.title', { value: hasil.dibuat || t('setup.value.done') }), body });
}
