/* ═══════════════════════════════════════════════════════════════════════════
   pages/queues.js — monitor simple queue & perbaikan limit yang "jebol"

   Empat gejala yang dideteksi backend:
   - target_placeholder : target queue masih 192.0.2.1/32 (perangkat offline)
   - fasttrack          : rule fasttrack-connection melewati simple queue
   - profile_rate_limit : rate-limit profil/voucher ikut membatasi sesi
   - quota              : kuota bytes/uptime habis tapi sesi masih aktif

   Perbaikan memakai endpoint yang sudah ada: auto-sync limit, putus sesi
   aktif, dan panduan/profile. Halaman ini hanya menambah monitor+rincian.
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, withIcon } from '../dom.js';
import { GET, POST, DEL } from '../api.js';
import { state } from '../state.js';
import { go } from '../nav.js';
import {
  card, emptyState, iconBtn, kvItem, pill, rowActions, statCard, statusPill,
} from '../ui/bits.js';
import { makeCards } from '../ui/cards.js';
import { confirmDo, modalCard, openInfo, showModal } from '../ui/dialog.js';
import { act } from '../ui/toast.js';
import { t } from '../i18n/index.js';
import { withRouter } from './common.js';
import { limitPasangan } from '../format.js';

const URL_QUEUES = (id) => `/api/routers/${id}/queues`;
const URL_LIMIT_SYNC = (id) => `/api/routers/${id}/hotspot/ip-bindings/limit-sync`;
const URL_ACTIVE = (id, aid) =>
  `/api/routers/${id}/hotspot/active/${encodeURIComponent(aid)}`;

const LABEL = {
  target_placeholder: 'queues.label_placeholder',
  fasttrack: 'queues.label_fasttrack',
  profile_rate_limit: 'queues.label_conflict',
  quota: 'queues.label_quota',
};

function labelGejala(kode) {
  return LABEL[kode] ? t(LABEL[kode]) : kode;
}

/** Limit RouterOS jadi pasangan laju dengan satuan Kbps/Mbps/Gbps yang jelas. */
function labelLimit(nilai) {
  const pasangan = limitPasangan(nilai);
  const teks = pasangan ? t('queues.limit_value', pasangan)
    : (nilai || t('common.not_available'));
  return h('span', { text: teks, title: nilai ? String(nilai) : null });
}

function gejalaPill(kode) {
  const kind = kode === 'target_placeholder' || kode === 'quota' ? 'off' : 'warn';
  return pill(labelGejala(kode), kind);
}

/** Judul temuan memakai kunci i18n bila ada, dengan teks lama sebagai fallback. */
function judulIsu(isu) {
  const meta = isu && isu.i18n;
  if (meta && typeof meta.key === 'string') {
    const params = meta.params && typeof meta.params === 'object' ? meta.params : {};
    const nilai = t(meta.key, params);
    if (nilai && nilai !== meta.key) return nilai;
  }
  return isu.title || t('common.not_available');
}

/** Kartu ringkasan: angka yang perlu diperhatikan diberi aksen. */
function tampilRingkasan(wadah, laporan) {
  const s = laporan.summary || {};
  wadah.replaceChildren(
    statCard('list', t('queues.total'), s.total),
    statCard('link', t('queues.tagged'), s.tagged),
    statCard('alert', t('queues.placeholder_check'), s.placeholder,
      s.placeholder > 0 ? 'danger' : null),
    statCard('network', t('queues.fasttrack_rules'), s.fasttrack,
      s.fasttrack > 0 ? 'warn' : null),
    statCard('sliders', t('queues.label_conflict'), s.conflict,
      s.conflict > 0 ? 'warn' : null),
    statCard('clock', t('queues.quota_exceeded'), s.quota,
      s.quota > 0 ? 'danger' : null));
}

/** Daftar temuan, lengkap dengan tombol perbaikan yang aman. */
function tampilIsu(wadah, laporan, setelah) {
  const daftar = laporan.issues || [];
  if (!daftar.length) {
    wadah.replaceChildren(card(t('queues.findings'), 'check',
      emptyState('check', t('queues.no_issues'), t('queues.no_issues_hint'))));
    return;
  }
  wadah.replaceChildren(card(t('queues.findings'), 'alert',
    h('div', { class: 'finding-list' },
      ...daftar.map((isu) => {
        const ikon = isu.repair === 'kick' ? 'stop'
          : isu.repair === 'sync' ? 'refresh' : 'info';
        const tombol = h('button', {
          class: 'btn outline sm', type: 'button',
          onclick: () => perbaiki(isu, setelah),
        }, withIcon(ikon, labelPerbaikan(isu.repair)));
        return h('article', { class: 'data-card' },
          h('div', { class: 'data-card-head' },
            h('div', { class: 'data-card-title' },
              h('strong', { text: judulIsu(isu) }),
              h('span', { class: 'data-sub', text: isu.detail || t('common.not_available') })),
            pill(labelGejala(isu.code), isu.severity === 'danger' ? 'off' : 'warn')),
          h('div', { class: 'data-note' }, h('code', {
            text: isu.command || t('common.not_available'),
          })),
          rowActions(tombol));
      }))));
}

function labelPerbaikan(repair) {
  if (repair === 'sync') return t('queues.repair_sync');
  if (repair === 'kick') return t('queues.repair_kick');
  if (repair === 'buka_profil') return t('queues.repair_profile');
  return t('queues.repair_guide');
}

/** Salin perintah; clipboard API tidak tersedia dari HTTP di jaringan lokal. */
async function salin(teks) {
  if (navigator.clipboard && window.isSecureContext) {
    await navigator.clipboard.writeText(teks);
    return;
  }
  const ta = h('textarea', { style: { position: 'fixed', opacity: '0' } });
  ta.value = teks;
  document.body.append(ta);
  ta.select();
  try {
    if (!document.execCommand('copy')) throw new Error(t('queues.error_copy_failed'));
  } finally {
    ta.remove();
  }
}

/** Panduan untuk temuan yang tidak bisa diperbaiki otomatis. */
async function panduan(isu) {
  const badan = () => h('div', { class: 'setup-report' },
    h('p', { text: isu.detail }),
    h('p', { class: 'field-note' }, h('span', { text: isu.command })));
  if (isu.repair === 'buka_profil') {
    await showModal((close) => modalCard(isu.title, badan(), [
      h('button', { class: 'btn outline', type: 'button', text: t('common.close'), onclick: () => close(null) }),
      h('button', {
        class: 'btn', type: 'button', onclick: () => { close(null); go('profiles'); },
      }, withIcon('sliders', t('queues.open_profiles'))),
    ], () => close(null)));
    return;
  }
  openInfo({
    title: isu.title,
    body: h('div', { class: 'setup-report' },
      h('p', { text: isu.detail }),
      h('p', { class: 'field-note' }, h('span', { text: isu.command })),
      h('button', {
        class: 'btn ghost', type: 'button',
        onclick: () => act(() => salin(isu.command), t('queues.toast.command_copied')),
      }, withIcon('copy', t('queues.copy_command')))),
  });
}

async function perbaiki(isu, setelah) {
  const rid = state.selected.id;
  if (isu.repair === 'sync') {
    const ok = await confirmDo({
      title: t('queues.sync_title'),
      confirmText: t('queues.repair_sync'),
      body: t('queues.sync_body'),
      okMsg: t('binding.toast.auto_sync_run'),
    }, () => POST(URL_LIMIT_SYNC(rid)));
    if (ok) setelah();
    return;
  }
  if (isu.repair === 'kick') {
    const ok = await confirmDo({
      title: t('queues.kick_title'),
      confirmText: t('queues.kick_confirm'),
      danger: true,
      body: t('queues.kick_body'),
      okMsg: t('queues.toast.session_disconnected'),
    }, () => DEL(URL_ACTIVE(rid, isu.active_id)));
    if (ok) setelah();
    return;
  }
  await panduan(isu);
}

export function pageQueues() {
  let list = null;
  let laporanTerakhir = { issues: [] };
  const ringkasan = h('div', { class: 'stat-grid' });
  ringkasan.classList.add('queue-stats');
  const isu = h('div', { class: 'card-list' });

  return withRouter(t('nav.queues'), t('queues.subtitle'), [], (el) => {
    list = makeCards({
      sortKey: 'name',
      searchKeys: ['name', 'target', 'comment', 'mac', 'address', 'issues'],
      empty: t('queues.empty'),
      pageSize: 10,
      load: async (r) => {
        const laporan = await GET(URL_QUEUES(r.id));
        laporanTerakhir = laporan || { issues: [] };
        tampilRingkasan(ringkasan, laporanTerakhir);
        tampilIsu(isu, laporanTerakhir, () => list.reload());
        return laporanTerakhir.queues || [];
      },
      render: (q) => kartuQueue(q, list, laporanTerakhir),
    });
    el.append(ringkasan, isu, list.el);
    list.reload();
  });
}

/** Pasangan label-nilai yang memakai struktur `dl` seperti Users dan Profiles. */
function kv(label, value) {
  const dd = h('dd', { class: 'kv-value' });
  if (value && value.nodeType) dd.append(value);
  else dd.textContent = value === null || value === undefined || value === ''
    ? t('common.not_available') : String(value);
  return h('div', { class: 'kv-item' },
    h('dt', { class: 'kv-label', text: label }), dd);
}

/** Satu kartu queue. Semua bagian memakai komponen bersama. */
function kartuQueue(q, list, laporan) {
  const gejala = q.issues || [];
  const target = q.waiting_for_ip
    ? t('queues.waiting_for_ip')
    : gejala.includes('target_placeholder')
      ? pill(q.target || t('common.not_available'), 'off')
      : (q.target || t('common.not_available'));
  const perangkat = q.mac
    ? h('span', {}, h('span', { text: q.mac }),
      q.address ? h('span', { class: 'hint', text: ' - ' + q.address }) : null)
    : t('common.not_available');
  const bisa = (laporan.issues || []).filter((i) =>
    (i.queue_id === q.id || !i.queue_id) && i.repair !== 'none');
  const pertama = bisa[0];
  const rincian = () => openInfo({
    title: q.name || t('queues.queue_default'),
    body: h('div', { class: 'kv' },
      kvItem(t('common.target'), q.target || t('common.not_available')),
      kvItem(t('common.limit'), labelLimit(q.max_limit)),
      kvItem(t('common.comment'), q.comment || t('common.not_available')),
      kvItem(t('binding.mac'), q.mac || t('common.not_available')),
      kvItem(t('common.address'), q.address || t('common.not_available')),
      kvItem(t('queues.tag'), q.tagged ? t('common.yes') : t('common.no')),
      ...gejala.map((kode) => kvItem(t('queues.symptom'), labelGejala(kode)))),
  });

  return h('article', { class: 'data-card' },
    h('div', { class: 'data-card-head' },
      h('div', { class: 'data-card-title' },
        h('strong', { text: q.name || t('queues.queue_default') }),
        h('span', { class: 'data-sub' }, labelLimit(q.max_limit))),
      statusPill(q.disabled)),
    h('dl', { class: 'data-meta' },
      kv(t('common.target'), target),
      kv(t('common.limit'), labelLimit(q.max_limit)),
      kv(t('queues.device'), perangkat),
      kv(t('queues.tag'), q.tagged ? t('common.yes') : t('common.no')),
      kv(t('common.comment'), q.comment || t('common.not_available'))),
    h('div', { class: 'data-note' }, gejala.length
      ? h('div', { class: 'setup-tools' }, ...gejala.map(gejalaPill))
      : pill(t('queues.good'), 'on')),
    rowActions(
      pertama ? iconBtn('refresh', t('queues.fix', { label: labelGejala(pertama.code) }),
        () => perbaiki(pertama, () => list.reload())) : null,
      iconBtn('info', t('queues.details'), rincian)));
}
