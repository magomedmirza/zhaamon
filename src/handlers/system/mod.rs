//! Endpoint sistem: jadwal (`/system/scheduler`) & script RouterOS.
//!
//! Halaman ini dikembalikan pada versi lite atas permintaan pemilik: skema
//! kadaluarsa voucher ZhaaMon (snippet `on-login` di profil hotspot + jadwal
//! `ZhaaMon-Voucher-Expiry`) perlu bisa dipantau & dikelola dari aplikasi.
//! Skripnya sendiri sudah tahan mati lampu: setelah listrik hidup lagi ia
//! menunggu NTP tersinkron lalu menonaktifkan voucher yang lewat masa aktif.
//!
//! Catatan RouterOS: `/system/scheduler` TIDAK punya perintah `run` (ditolak
//! "no such command"); yang bisa dijalankan manual hanya script
//! (`/system/script/run` dengan `.id` - sudah diuji ke router hAP lite).

mod scheduler;
mod scripts;
mod setup;
mod templates;

#[cfg(test)]
mod tests;

pub use scheduler::{
    create_scheduler, delete_scheduler, list_scheduler, update_scheduler, SchedulerReq,
    SchedulerRow,
};
pub use scripts::{
    create_script, default_policy, delete_script, list_scripts, run_script, update_script,
    ScriptReq, ScriptRow,
};
/// Pasang skema kadaluarsa ZhaaMon: buat script `ZhaaMon-Voucher-Expiry`
/// (kalau belum ada) lalu jadwal yang menjalankannya tiap menit (kalau belum
/// ada).
///
/// **Tidak menimpa** objek yang sudah ada kecuali `timpa = true` - supaya
/// script yang sudah disesuaikan pemilik tidak hilang tanpa sengaja.
pub use setup::setup_zhaamon;
pub use setup::{status_zhaamon, ZhaaMonSetupHasil, ZhaaMonSetupReq, ZhaaMonSetupStatus};
pub use templates::{
    router_voucher_expiry_template, voucher_expiry_template, INTERVAL_JADWAL_REBOOT,
    INTERVAL_JADWAL_ZHAAMON, NAMA_SKRIP_CLEANUP, NAMA_SKRIP_REBOOT, NAMA_SKRIP_ZHAAMON,
    SKEMA_CLEANUP, SKEMA_KADALUARSA, SKEMA_REBOOT, START_TIME_REBOOT,
};
