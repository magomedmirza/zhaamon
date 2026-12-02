//! Kelompok endpoint API — dipisah per domain supaya mudah dicari.
//!
//! Versi **lite** (branch `lite`): hanya hotspot + pembuatan voucher —
//! cukup untuk router kelas kecil (mis. hAP lite dengan RAM 32MB / storage 16MB).
//!
//! - `helpers` : helper bersama (koneksi, baca/tulis, balasan seragam)
//! - `basic`   : halaman statis + health/info
//! - `routers` : daftar/tambah/hapus router + status koneksi
//! - `profiles`: profil hotspot + voucher
//! - `users`   : user hotspot + sesi aktif
//! - `devices` : hosts, cookies, log, ip-binding
//! - `ntp`     : status klien dan server NTP RouterOS
//! - `system`  : jadwal (scheduler) & script router — pengelolaan skema
//!   kadaluarsa voucher ZhaaMon (ZHAAEXP)

pub mod basic;
pub mod demo;
pub mod devices;
pub mod helpers;
pub mod ntp;
pub mod profiles;
pub mod routers;
pub mod system;
pub mod users;
