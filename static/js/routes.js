/* ═══════════════════════════════════════════════════════════════════════════
   routes.js — daftar isi aplikasi (satu-satunya tempat menu didefinisikan)

   Urutan di sini = urutan grup di sidebar dan bottom bar. Setiap halaman
   cukup mengekspor fungsi render, lalu didaftarkan di bawah.
   Menambah menu = satu entri di sini.
   ═══════════════════════════════════════════════════════════════════════════ */

import { pageDashboard } from './pages/dashboard.js';
import { pageUsers } from './pages/users.js';
import { pageProfiles } from './pages/profiles.js';
import { pageActive, pageHosts } from './pages/active.js';
import { pageBinding, pageCookies } from './pages/binding.js';
import { pageQueues } from './pages/queues.js';
import { pageVouchers, pageVouchersSingle, pageVouchersBulk } from './pages/vouchers.js';
import { pagePrint } from './pages/print.js';
import { pageLog } from './pages/log.js';
import { pageNtpClient } from './pages/ntp-client.js';
import { pageScheduler } from './pages/scheduler.js';
import { pageScripts } from './pages/scripts.js';
import { pageRouters } from './pages/routers.js';
import { pageAbout } from './pages/about.js';

export const ROUTES = [
  { id: 'dashboard', labelKey: 'nav.dashboard', icon: 'dashboard', group: null, mobile: true, shortKey: 'nav.short.dashboard', render: pageDashboard },
  { id: 'vouchers-single', labelKey: 'nav.vouchers-single', icon: 'ticket', group: 'Voucher', groupKey: 'group.voucher', mobile: true, shortKey: 'nav.short.vouchers-single', render: pageVouchersSingle },
  { id: 'vouchers-bulk', labelKey: 'nav.vouchers-bulk', icon: 'ticket', group: 'Voucher', groupKey: 'group.voucher', mobile: false, render: pageVouchersBulk },
  { id: 'print', labelKey: 'nav.print', icon: 'printer', group: 'Voucher', groupKey: 'group.voucher', render: pagePrint },
  { id: 'active', labelKey: 'nav.active', icon: 'activity', group: 'Hotspot', groupKey: 'group.hotspot', mobile: true, shortKey: 'nav.short.active', render: pageActive },
  { id: 'users', labelKey: 'nav.users', icon: 'users', group: 'Hotspot', groupKey: 'group.hotspot', mobile: true, shortKey: 'nav.short.users', render: pageUsers },
  { id: 'profiles', labelKey: 'nav.profiles', icon: 'sliders', group: 'Hotspot', groupKey: 'group.hotspot', render: pageProfiles },
  { id: 'hosts', labelKey: 'nav.hosts', icon: 'device', group: 'Hotspot', groupKey: 'group.hotspot', render: pageHosts },
  { id: 'binding', labelKey: 'nav.binding', icon: 'link', group: 'Hotspot', groupKey: 'group.hotspot', render: pageBinding },
  { id: 'queues', labelKey: 'nav.queues', icon: 'network', group: 'Hotspot', groupKey: 'group.hotspot', render: pageQueues },
  { id: 'cookies', labelKey: 'nav.cookies', icon: 'cookie', group: 'Hotspot', groupKey: 'group.hotspot', render: pageCookies },
  { id: 'log', labelKey: 'nav.log', icon: 'log', group: 'Log', groupKey: 'group.log', render: pageLog },
  { id: 'ntp-client', labelKey: 'nav.ntp-client', icon: 'clock', group: 'Sistem', groupKey: 'group.system', render: pageNtpClient },
  { id: 'scheduler', labelKey: 'nav.scheduler', icon: 'clock', group: 'Sistem', groupKey: 'group.system', render: pageScheduler },
  { id: 'scripts', labelKey: 'nav.scripts', icon: 'list', group: 'Sistem', groupKey: 'group.system', render: pageScripts },
  { id: 'routers', labelKey: 'nav.routers', icon: 'server', group: 'Router', groupKey: 'group.router', render: pageRouters },
  { id: 'about', labelKey: 'nav.about', icon: 'info', group: 'Info', groupKey: 'group.info', render: pageAbout },
];
