/* ═══════════════════════════════════════════════════════════════════════════
   state.js — keadaan bersama aplikasi

   Satu objek yang di-import semua modul; tidak ada variabel global
   (`window.zhaamonState` dsb). Halaman mengisinya, komponen membacanya.
   ═══════════════════════════════════════════════════════════════════════════ */

export const state = {
  info: null,         // jawaban /api/info
  routers: [],        // daftar RouterPublic dari store
  selected: null,     // RouterPublic yang aktif
  route: 'dashboard', // id rute yang sedang tampil
  profiles: [],       // cache profil hotspot (untuk meta voucher)
  printQueue: [],     // daftar voucher siap cetak
};
