//! Penyimpanan konfigurasi lokal (daftar router + meta profil hotspot).
//!
//! - Lokasi folder: env `ZHAAMON_DATA_DIR` (di-set MainActivity ke `filesDir`
//!   Android). Bila tidak di-set, dipakai folder data pengguna
//!   (`$XDG_DATA_HOME/zhaamon` atau `~/.local/share/zhaamon`).
//! - Isi file JSON ditulis **atomik** (lihat [`atomic::write_atomic`]) dan
//!   hanya bisa dibaca pemilik (`0600`), karena berisi kredensial router.
//! - File yang rusak **tidak pernah ditimpa**: dipindahkan ke
//!   `<nama>.corrupt-<timestamp>` lalu dilaporkan sebagai error.
//! - Daftar router di-cache di memori (`RwLock`) supaya baca berulang murah dan
//!   read-modify-write tetap konsisten saat ada request bersamaan.

pub mod atomic;

mod error;
mod files;
mod model;
mod profile_meta_repo;
mod router_repo;
mod validation;

#[cfg(test)]
mod tests_common;
#[cfg(test)]
mod tests_meta;
#[cfg(test)]
mod tests_router;

/// Nama file daftar router di dalam folder data.
pub const ROUTERS_FILE: &str = "routers.json";
/// Nama file meta profil hotspot (harga/kuota/validity - bukan data router).
pub const META_FILE: &str = "profile-meta.json";

/// Versi skema file `routers.json` (agar migrasi ke depan tidak menebak).
pub const SCHEMA_VERSION: u32 = 1;

pub use error::StoreError;
pub use files::default_data_dir;
pub use model::{default_port, ProfileMeta, Router, RouterInput, RouterPatch, RouterPublic};
pub use router_repo::Store;
