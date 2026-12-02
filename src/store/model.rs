//! Model data penyimpanan: router, input/patch, dan meta profil hotspot.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::validation::{port_valid, wajib_isi};
use super::{StoreError, SCHEMA_VERSION};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Router {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub use_tls: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tls_fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) profile_meta_id: Option<String>,
}

impl Router {
    pub(super) fn profile_meta_key(&self) -> &str {
        self.profile_meta_id.as_deref().unwrap_or(&self.id)
    }
}

/// Router tanpa password (untuk respons API).
#[derive(Debug, Serialize)]
pub struct RouterPublic {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub use_tls: bool,
    pub tls_fingerprint: String,
}

impl From<Router> for RouterPublic {
    fn from(r: Router) -> Self {
        RouterPublic {
            id: r.id,
            name: r.name,
            host: r.host,
            port: r.port,
            username: r.username,
            use_tls: r.use_tls,
            tls_fingerprint: r.tls_fingerprint,
        }
    }
}

/// Isi `routers.json` versi baru: dibungkus supaya ada nomor versi.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct RoutersFile {
    #[serde(default = "default_version")]
    pub(super) version: u32,
    #[serde(default)]
    pub(super) routers: Vec<Router>,
}

fn default_version() -> u32 {
    SCHEMA_VERSION
}

/// Isi `profile-meta.json`: peta ID metadata -> (nama profil -> metadata).
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct MetaFile {
    #[serde(default = "default_version")]
    pub(super) version: u32,
    #[serde(default)]
    pub(super) meta: HashMap<String, HashMap<String, ProfileMeta>>,
}

pub fn default_port() -> u16 {
    8728
}

/// Input pembuatan router (dari body JSON).
#[derive(Debug, Deserialize)]
pub struct RouterInput {
    pub name: String,
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub use_tls: bool,
    #[serde(default)]
    pub tls_fingerprint: String,
    #[serde(default)]
    pub profile_source_id: Option<String>,
}

/// Perubahan sebagian untuk router yang sudah ada.
///
/// Aturan: field yang tidak dikirim (`None`) atau string kosong **tidak**
/// mengubah nilai lama - kecuali `name`/`host`/`username` yang tidak boleh
/// kosong bila memang dikirim.
#[derive(Debug, Default, Deserialize)]
pub struct RouterPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub use_tls: Option<bool>,
    #[serde(default)]
    pub tls_fingerprint: Option<String>,
}

impl RouterPatch {
    pub(super) fn apply_to(&self, r: &mut Router) -> Result<(), StoreError> {
        if let Some(v) = &self.name {
            r.name = wajib_isi(v, "nama router")?;
        }
        if let Some(v) = &self.host {
            r.host = wajib_isi(v, "host/IP router")?;
        }
        if let Some(v) = self.port {
            r.port = port_valid(v)?;
        }
        if let Some(v) = &self.username {
            r.username = wajib_isi(v, "username router")?;
        }
        // Password kosong = "biarkan seperti sebelumnya" (form edit tidak
        // menampilkan password lama, jadi kosong itu wajar).
        if let Some(v) = &self.password {
            if !v.is_empty() {
                r.password = v.clone();
            }
        }
        if let Some(v) = self.use_tls {
            r.use_tls = v;
        }
        if let Some(v) = &self.tls_fingerprint {
            r.tls_fingerprint = v.trim().to_string();
        }
        validasi_sidik_jari(r.use_tls, &r.tls_fingerprint)?;
        Ok(())
    }
}

pub(super) fn validasi_sidik_jari(use_tls: bool, value: &str) -> Result<(), StoreError> {
    if use_tls || !value.is_empty() {
        crate::mikrotik::parse_tls_fingerprint(value)
            .map_err(|message| StoreError::Validation(message.into()))?;
    }
    Ok(())
}

/// Data tambahan profil hotspot yang disimpan lokal (bukan di router).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileMeta {
    /// Mode kedaluwarsa voucher ("disabled" = tak pernah).
    #[serde(default)]
    pub expired_mode: Option<String>,
    /// Masa berlaku kode voucher (mis. "1d") - konsep ZhaaMon, tidak ada di
    /// profil RouterOS, jadi disimpan lokal saja (limit-uptime online).
    #[serde(default)]
    pub validity: Option<String>,
    /// Masa berlaku wall-clock voucher (ZHAAEXP) - terpisah dari limit-uptime
    /// online, harus >= validity. Disimpan lokal.
    #[serde(default)]
    pub expiry: Option<String>,
    /// Kuota total (byte) yang diterapkan ke tiap voucher dari profil ini.
    #[serde(default)]
    pub limit_bytes_total: Option<u64>,
    /// Kuota unduh (byte).
    #[serde(default)]
    pub limit_bytes_down: Option<u64>,
    /// Kuota unggah (byte).
    #[serde(default)]
    pub limit_bytes_up: Option<u64>,
    /// Komentar profil - RouterOS 7 tidak punya properti `comment` di
    /// `/ip/hotspot/user/profile` (ditolak "unknown parameter comment"),
    /// jadi disimpan lokal seperti validity.
    #[serde(default)]
    pub comment: Option<String>,
}
