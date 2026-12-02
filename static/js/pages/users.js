/* ═══════════════════════════════════════════════════════════════════════════
   pages/users.js — pengguna hotspot: daftar, tambah/ubah, reset, hapus
   ═══════════════════════════════════════════════════════════════════════════ */

import { h, icon, withIcon, salinTeks } from '../dom.js';
import { GET, POST, DEL, errText, errHint } from '../api.js';
import { state } from '../state.js';
import { bytesHuman, hasZhaaExp, isOff, jamTanggal, mbOf, toBytes, zhaaexpEpoch } from '../format.js';
import { card, iconBtn, pill, rowActions } from '../ui/bits.js';
import { makeCards } from '../ui/cards.js';
import { confirmDialog, confirmDo, openForm } from '../ui/dialog.js';
import { act, toast } from '../ui/toast.js';
import { t, tCount } from '../i18n/index.js';
import { btnCetak, btnTambah, withRouter } from './common.js';
import { siapkanCetak } from './vouchers.js';

const selected = new Set();
let filterProfil = '';
let filterStatus = 'all'; // all | enabled | unused | used | disabled
let profilByName = new Map();

/** Hanya user aktif dan belum pernah dipakai yang boleh dicetak. */
const bisaDicetak = (u) => !isOff(u.disabled) && !hasZhaaExp(u.comment);

export function pageUsers() {
  let list = null;
  const actions = [
    btnTambah(() => formUser(list, null)),
    btnCetak(() => cetakDariPengguna(list)),
  ];
  return withRouter(t('users.title'), t('users.subtitle'), actions, (el) => {
    // Filter per profil: opsi diambil dari profil router saat halaman dibuka,
    // pergantian langsung memuat ulang daftar (tanpa buka halaman lain).
    const selProfil = h('select', {
      class: 'grow', 'aria-label': t('users.filter_profile_aria'),
      onchange: (e) => { filterProfil = e.target.value; list.reload(); },
    }, h('option', { value: '', text: t('users.filter_profile_all') }));
    GET(`/api/routers/${state.selected.id}/hotspot/profiles`).then((profs) => {
      profilByName = new Map(profs.map((p) => [p.name, p]));
      for (const p of profs) {
        if (p.name && /default/i.test(p.name)) continue;
        selProfil.append(h('option', { value: p.name, text: p.name }));
      }
      // Pertahankan pilihan filter saat halaman digambar ulang.
      if (filterProfil) selProfil.value = filterProfil;
      list.reload();
    }).catch(() => { /* filter tetap berfungsi walau daftar profil gagal dimuat */ });

    const selStatus = h('select', {
      class: 'grow', 'aria-label': t('users.filter_status_aria'),
      onchange: (e) => { filterStatus = e.target.value; list.reload(); },
    },
      h('option', { value: 'all', text: t('users.filter_status_all') }),
      h('option', { value: 'siap', text: t('users.filter_ready_print') }),
      h('option', { value: 'enabled', text: t('common.active') }),
      h('option', { value: 'unused', text: t('users.filter_unused') }),
      h('option', { value: 'used', text: t('users.filter_used') }),
      h('option', { value: 'disabled', text: t('common.inactive') })
    );
    // Pertahankan pilihan filter saat halaman digambar ulang.
    selStatus.value = filterStatus;

    const infoWrap = h('div', { class: 'toolbar-filters' }, selProfil, selStatus);

    list = makeCards({
      sortKey: 'name',
      searchKeys: ['name', 'profile', 'comment'],
      empty: t('users.empty'),
      info: infoWrap,
      pageSize: 10,
      load: async (r) => {
        const users = await GET(`/api/routers/${r.id}/hotspot/users`);
        let hasil = filterProfil ? users.filter((u) => u.profile === filterProfil) : users.slice();
        const dipakai = (u) => hasZhaaExp(u.comment);
        if (filterStatus === 'enabled') hasil = hasil.filter((u) => !isOff(u.disabled));
        else if (filterStatus === 'siap') hasil = hasil.filter(bisaDicetak);
        else if (filterStatus === 'unused') hasil = hasil.filter((u) => !dipakai(u));
        else if (filterStatus === 'used') hasil = hasil.filter((u) => dipakai(u));
        else if (filterStatus === 'disabled') hasil = hasil.filter((u) => isOff(u.disabled));
        const ids = new Set(hasil.map((u) => u.id));
        for (const s of selected) if (!ids.has(s)) selected.delete(s);
        return hasil;
      },
      render: (u) => kartuUser(u, list),
    });
    const bulk = card(t('users.bulk_title'), 'list',
      h('div', { class: 'bulk-actions' },
        h('button', { class: 'btn ghost sm', type: 'button', onclick: () => cetakTerpilih(list) }, withIcon('printer', t('users.print_selected_btn'))),
        h('button', { class: 'btn danger sm', type: 'button', onclick: () => hapusTerpilih(list) }, withIcon('trash', t('users.delete_selected_btn'))),
        h('button', { class: 'btn danger sm', type: 'button', onclick: () => hapusSemua(list) }, withIcon('trash', t('users.delete_all_btn')))),
      h('p', { class: 'bulk-hint', text: t('users.bulk_hint') }));
    el.append(list.el, bulk);
    list.reload();
  });
}

/** Satu kartu data pengguna hotspot. */
function kartuUser(u, list) {
  const cb = h('input', { type: 'checkbox', 'aria-label': t('users.pick_user_aria', { label: u.name }) });
  cb.checked = selected.has(u.id);
  cb.addEventListener('change', () => {
    if (cb.checked) selected.add(u.id);
    else selected.delete(u.id);
  });

  const exp = zhaaexpEpoch(u.comment);
  const lewat = exp != null && exp * 1000 <= Date.now();
  const total = u.limit_bytes_total == null ? t('common.unlimited') : mbOf(u.limit_bytes_total) + ' MB';
  const terpakai = (u.bytes_in == null && u.bytes_out == null)
    ? t('common.not_available') : bytesHuman((u.bytes_in || 0) + (u.bytes_out || 0));
  const unduh = u.limit_bytes_down == null ? t('common.unlimited') : mbOf(u.limit_bytes_down) + ' MB';
  const unggah = u.limit_bytes_up == null ? t('common.unlimited') : mbOf(u.limit_bytes_up) + ' MB';
  const aktif = u.limit_uptime && u.limit_uptime !== '00:00:00' ? u.limit_uptime : t('common.unlimited');

  const sama = !!u.password && u.password === u.name;
  const satuNilai = sama || !u.password;
  const teksSalin = satuNilai ? u.name : `${u.name} - ${u.password}`;
  const salinKredensial = h('button', {
    class: 'data-copy', type: 'button', title: t('users.copy_credentials'), 'aria-label': t('users.copy_credentials'),
    onclick: async () => {
      if (await salinTeks(teksSalin)) toast('ok', t('users.toast.credentials_copied'));
      else toast('err', t('users.toast.credentials_copy_failed'));
    },
  }, icon('copy'));

  const dipakai = hasZhaaExp(u.comment);
  const status = isOff(u.disabled)
    ? pill(t('common.inactive'), 'off')
    : dipakai
      ? pill(t('users.filter_used'), 'warn')
      : pill(t('common.active'), 'on');

  const kredensial = satuNilai
    ? [h('div', { class: 'data-cred' },
        h('span', { class: 'data-label', text: t(sama ? 'users.credential_same' : 'common.username') }),
        h('strong', { class: ['mono', 'data-user'].join(' '), text: u.name }),
        salinKredensial)]
    : [h('div', { class: 'data-cred' },
        h('span', { class: 'data-label', text: t('common.username') }),
        h('strong', { class: ['mono', 'data-user'].join(' '), text: u.name }),
        salinKredensial),
      h('div', { class: 'data-cred' },
        h('span', { class: 'data-label', text: t('common.password') }),
        h('span', { class: ['mono', 'data-pass'].join(' '), text: u.password }))];

  return h('article', { class: 'data-card' },
    h('div', { class: 'data-card-head' },
      h('label', { class: 'data-pick', title: t('users.pick_user') }, cb),
      h('div', { class: 'data-card-title' }, ...kredensial),
      status),
    h('dl', { class: 'data-meta' },
      kvProfilRingkas(u.profile),
      kv(t('users.quota'), total),
      kv(t('users.used'), terpakai),
      kv(t('users.active_time'), aktif),
      kv(t('users.download'), unduh),
      kv(t('users.upload'), unggah)),
    exp != null
      ? h('div', { class: 'data-note' }, pill(
          lewat ? t('users.expired', { label: jamTanggal(exp) }) : t('users.valid_until', { label: jamTanggal(exp) }),
          lewat ? 'off' : 'warn'))
      : (u.comment && !dipakai)
        ? h('p', { class: 'data-note', text: u.comment })
        : dipakai
          ? h('p', { class: 'data-note data-note-muted', text: t('users.used_before') })
          : null,
    rowActions(
      iconBtn('pencil', t('common.edit'), () => formUser(list, u)),
      tombolCetak(u),
      iconBtn('refresh', t('users.reset_usage'), () => resetPemakaian(list, u)),
      iconBtn('trash', t('common.remove'), () => hapusUser(list, u), 'danger')));
}

/** Tombol cetak per kartu; nonaktif bila user tidak layak dicetak. */
function tombolCetak(u) {
  const boleh = bisaDicetak(u);
  return h('button', {
    class: 'btn sm icon-only', type: 'button',
    title: boleh ? t('users.print') : t('users.print_only_eligible'),
    'aria-label': t('users.print'),
    disabled: !boleh,
    onclick: () => { if (boleh) cetakSatu(u); },
  }, icon('printer'));
}

/** Pasangan label–nilai ringkas untuk kartu. */
function kv(label, value) {
  return h('div', {}, h('dt', { text: label }), h('dd', { text: value }));
}

function detailProfil(namaProfil) {
  const p = profilByName.get(namaProfil);
  if (!p) return '';
  const bits = [];
  const tambah = (value) => {
    const v = String(value ?? '').trim();
    if (v && v !== '-') bits.push(v);
  };
  tambah(p.rate_limit);
  if (p.shared_users) tambah(t('print.card.shared_users', { value: p.shared_users }));
  if (p.validity) tambah(t('print.card.validity', { value: p.validity }));
  if (p.expiry) tambah(t('print.card.expiry', { value: p.expiry }));
  return bits.join(' · ');
}

function kvProfilRingkas(namaProfil) {
  const detail = detailProfil(namaProfil);
  return h('div', { class: detail ? 'data-meta-wide' : '' },
    h('dt', { text: t('users.profile') }),
    h('dd', {},
      h('div', { text: namaProfil || t('common.not_available') }),
      detail ? h('small', { class: 'data-meta-sub', text: detail }) : null));
}

async function formUser(list, u) {
  const r = state.selected;
  let profiles = [];
  try { profiles = await GET(`/api/routers/${r.id}/hotspot/profiles`); } catch (e) { /* opsional */ }
  const opsi = [{ value: '', label: t('users.select_profile') }].concat(
    profiles
      .filter((p) => p.name && !/default/i.test(p.name))
      .map((p) => ({ value: p.name, label: p.name + (p.rate_limit ? ` (${p.rate_limit})` : '') })));
  // RouterOS melaporkan limit-uptime "00:00:00" ketika tanpa batas.
  const uptimeSaatIni = u && u.limit_uptime && u.limit_uptime !== '00:00:00' ? u.limit_uptime : '';
  const hintUbah = t('common.no_change_hint');
  const hintTambah = t('common.no_limit_hint');
  // Ringkasan nilai yang sedang berlaku — supaya operator tahu angka/durasi
  // yang tersimpan tanpa menebak dari hint.
  const kini = u ? [
    u.limit_bytes_total != null ? t('users.current_quota_total', { label: bytesHuman(u.limit_bytes_total) }) : null,
    u.limit_bytes_down != null ? t('users.current_download', { label: bytesHuman(u.limit_bytes_down) }) : null,
    u.limit_bytes_up != null ? t('users.current_upload', { label: bytesHuman(u.limit_bytes_up) }) : null,
    uptimeSaatIni ? t('users.current_active_limit', { label: uptimeSaatIni }) : null,
  ].filter(Boolean).join(' - ') : '';
  await openForm({
    title: u ? t('users.form_edit_title') : t('users.form_add_title'),
    submitText: u ? t('common.save') : t('common.add'),
    note: kini ? t('users.current_note', { label: kini }) : '',
    fields: [
      { name: 'name', label: t('common.username'), required: true, value: u ? u.name : '' },
      { name: 'password', label: t('common.password'), value: u ? u.password : '', hint: u ? hintUbah : '' },
      { name: 'profile', label: t('users.profile'), type: 'select', options: opsi, value: u ? u.profile : '', wide: true, hint: t('users.profile_hint') },
      {
        name: 'quota', label: t('users.quota_total_mb'), type: 'number', min: '0', wide: true,
        value: u && u.limit_bytes_total != null ? mbOf(u.limit_bytes_total) : '', hint: u ? hintUbah : hintTambah,
        note: t('users.quota_note'),
      },
      { name: 'quota_down', label: t('users.quota_down_mb'), type: 'number', min: '0', value: u && u.limit_bytes_down != null ? mbOf(u.limit_bytes_down) : '', hint: u ? hintUbah : hintTambah },
      { name: 'quota_up', label: t('users.quota_up_mb'), type: 'number', min: '0', value: u && u.limit_bytes_up != null ? mbOf(u.limit_bytes_up) : '', hint: u ? hintUbah : hintTambah },
      {
        name: 'limit_uptime', label: t('users.active_limit'), type: 'duration', defaultUnit: 'h',
        value: uptimeSaatIni, hint: t('users.uptime_hint') + (u ? hintUbah : hintTambah),
      },
      { name: 'comment', label: t('common.comment'), wide: true, value: u ? u.comment : '', hint: u ? t('users.comment_hint_edit') : t('users.comment_hint_add') },
      { name: 'disabled', label: t('common.disable'), type: 'checkbox', wide: true, value: u ? isOff(u.disabled) : false, hint: t('users.disable_hint') },
    ],
    onSubmit: async (v) => {
      if (/^default(-trial)?$/i.test((v.name || '').trim())) {
        toast('err', t('users.reserved_name_error'));
        return;
      }
      let comment = (v.comment || '').trim();
      const mengaktifkanUlang = !!(u && isOff(u.disabled) && !v.disabled);
      // Saat mengaktifkan ulang user expired/terpakai, hapus ZHAAEXP lama agar
      // skrip on-login dapat menulis masa aktif baru saat login berikutnya.
      if (u && mengaktifkanUlang && hasZhaaExp(comment)) {
        comment = '';
      }
      const body = {
        name: (v.name || '').trim(), password: v.password, profile: v.profile,
        comment, limit_bytes_total: toBytes(v.quota),
        limit_bytes_down: toBytes(v.quota_down), limit_bytes_up: toBytes(v.quota_up),
        limit_uptime: (v.limit_uptime || '').trim(),
      };
      if (u) {
        body.disabled = v.disabled ? 'yes' : 'no';
        await POST(`/api/routers/${r.id}/hotspot/users/${encodeURIComponent(u.id)}`, body);
      } else {
        if (v.disabled) body.disabled = 'yes';
        await POST(`/api/routers/${r.id}/hotspot/users`, body);
      }
      toast('ok', u ? (mengaktifkanUlang ? t('users.toast.reactivated') : t('users.toast.updated')) : t('users.toast.added'));
      list.reload();
    },
  });
}

async function resetPemakaian(list, u) {
  if (!(await confirmDialog({ title: t('users.reset_usage'), body: t('users.confirm_reset', { label: u.name }) }))) return;
  if (await act(() => POST(`/api/routers/${state.selected.id}/hotspot/users/${encodeURIComponent(u.id)}/reset-counters`), t('users.toast.counters_reset'))) list.reload();
}

async function hapusUser(list, u) {
  if (await confirmDo({
    title: t('users.confirm_delete_title'), danger: true, confirmText: t('common.remove'), okMsg: t('users.toast.deleted'),
    body: t('users.confirm_delete_body', { label: u.name }),
  }, () => DEL(`/api/routers/${state.selected.id}/hotspot/users/${encodeURIComponent(u.id)}`))) list.reload();
}

/** Cetak satu pengguna saja. */
async function cetakSatu(u) {
  if (!state.selected) return;
  if (!bisaDicetak(u)) {
    toast('info', t('users.print_only_eligible'));
    return;
  }
  await siapkanCetak([{ name: u.name, password: u.password, profile: u.profile }]);
  toast('ok', tCount('users.print_queued', 1));
}

/** Cetak pengguna yang dicentang (hanya yang aktif & belum digunakan). */
async function cetakTerpilih(list) {
  if (!state.selected) return;
  const dipilih = list.items().filter((u) => selected.has(u.id));
  if (!dipilih.length) { toast('info', t('users.toast.no_selection')); return; }
  const layak = dipilih.filter(bisaDicetak);
  if (!layak.length) {
    toast('info', t('users.toast.selection_not_printable'));
    return;
  }
  await siapkanCetak(layak.map((u) => ({ name: u.name, password: u.password, profile: u.profile })));
  const dilewati = dipilih.length - layak.length;
  toast('ok', tCount('users.print_queued', layak.length) +
    (dilewati ? ' ' + t('users.print_skipped', { n: dilewati }) : ''));
}

/** Pilih semua pengguna yang sedang tampil (ikut filter profil). */
/** Hapus pengguna yang dipilih (checkbox). */
async function hapusTerpilih(list) {
  if (!selected.size) { toast('info', t('users.toast.no_selection')); return; }
  if (!await confirmDialog({ title: t('users.delete_selected_btn'), danger: true, confirmText: t('common.remove'),
    body: tCount('users.confirm_delete_selected', selected.size) })) return;
  const ids = [...selected];
  let ok = 0;
  for (const id of ids) {
    try { await DEL(`/api/routers/${state.selected.id}/hotspot/users/${encodeURIComponent(id)}`); ok++; selected.delete(id); }
    catch (e) { /* lanjut */ }
  }
  toast('ok', tCount('users.toast.deleted_count', ok));
  list.reload();
}

/** Hapus semua pengguna hotspot (kecuali bawaan). */
async function hapusSemua(list) {
  if (!await confirmDialog({ title: t('users.delete_all_btn'), danger: true, confirmText: t('users.delete_all_btn'),
    body: t('users.confirm_delete_all') })) return;
  try {
    const res = await DEL(`/api/routers/${state.selected.id}/hotspot/users`);
    toast('ok', tCount('users.toast.deleted_count', (res && res.deleted) || 0));
  } catch (e) { toast('err', errText(e), errHint(e)); }
  selected.clear();
  list.reload();
}

/** Masukkan pengguna yang sedang tampil (ikut filter profil/status/pencarian). */
async function cetakDariPengguna(list) {
  if (!state.selected) return;
  const tampil = list.items();
  if (!tampil.length) { toast('info', t('users.toast.no_user_in_filter')); return; }
  const layak = tampil.filter(bisaDicetak);
  if (!layak.length) {
    toast('info', t('users.toast.no_eligible_in_filter'));
    return;
  }
  await siapkanCetak(layak.map((u) => ({ name: u.name, password: u.password, profile: u.profile })));
  const dilewati = tampil.length - layak.length;
  toast('ok', tCount('users.print_queued', layak.length) +
    (dilewati ? ' ' + t('users.print_skipped', { n: dilewati }) : ''));
}
