use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::AppResult,
    handlers::{demo, helpers::mt_rows},
    mikrotik::Record,
    state::AppState,
    store,
};

use super::expiry_template::{has_expiry_script, template_for_row};

// -- Profil hotspot (tambah/ubah/hapus + info) -------------------------------

/// Satu profil hotspot beserta template voucher ZhaaMon.
#[derive(Debug, Serialize)]
pub struct ProfileRow {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub rate_limit: String,
    pub shared_users: String,
    pub validity: String,
    pub expiry: String,
    pub idle_timeout: String,
    pub session_timeout: String,
    pub on_login: String,
    pub address_pool: String,
    pub parent_queue: String,
    pub price: String,
    pub expired_mode: Option<String>,
    pub limit_bytes_total: Option<u64>,
    pub limit_bytes_down: Option<u64>,
    pub limit_bytes_up: Option<u64>,
    pub template_pending: bool,
    pub has_expiry_script: bool,
}

impl ProfileRow {
    /// Gabungkan konfigurasi native dengan template voucher.
    fn from_parts(r: &Record, meta: &store::ProfileMeta, template_pending: bool) -> Self {
        ProfileRow {
            id: r.id().to_string(),
            name: r.get_or("name", "-").to_string(),
            comment: meta
                .comment
                .clone()
                .unwrap_or_else(|| r.get_or("comment", "").to_string()),
            rate_limit: r.get_or("rate-limit", "").to_string(),
            shared_users: r.get_or("shared-users", "").to_string(),
            validity: meta.validity.clone().unwrap_or_default(),
            expiry: meta.expiry.clone().unwrap_or_default(),
            idle_timeout: r.get_or("idle-timeout", "").to_string(),
            session_timeout: r.get_or("session-timeout", "").to_string(),
            // Script on-login profil (skema ZHAAEXP) - properti asli router.
            on_login: r.get_or("on-login", "").to_string(),
            address_pool: r.get_or("address-pool", "").to_string(),
            parent_queue: r.get_or("parent-queue", "").to_string(),
            price: r
                .get("ZhaaMon-price")
                .or_else(|| r.get("price"))
                .unwrap_or("")
                .to_string(),
            expired_mode: meta.expired_mode.clone(),
            limit_bytes_total: meta.limit_bytes_total,
            limit_bytes_down: meta.limit_bytes_down,
            limit_bytes_up: meta.limit_bytes_up,
            template_pending,
            has_expiry_script: has_expiry_script(r.get_or("on-login", "")),
        }
    }
}

pub async fn hotspot_profiles(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<ProfileRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        let Json(demo_rows) = demo::demo_hotspot_profiles(Path(id.clone())).await?;
        let rows = demo_rows
            .into_iter()
            .map(|d| ProfileRow {
                id: d.id,
                name: d.name,
                comment: d.comment,
                rate_limit: d.rate_limit,
                shared_users: d.shared_users,
                validity: d.validity,
                expiry: d.expiry,
                idle_timeout: d.idle_timeout,
                session_timeout: d.session_timeout,
                has_expiry_script: has_expiry_script(&d.on_login),
                on_login: d.on_login,
                address_pool: d.address_pool,
                parent_queue: d.parent_queue,
                price: d.price,
                expired_mode: d.expired_mode,
                limit_bytes_total: d.limit_bytes_total,
                limit_bytes_down: d.limit_bytes_down,
                limit_bytes_up: d.limit_bytes_up,
                template_pending: false,
            })
            .collect();
        return Ok(Json(rows));
    }
    let rows = mt_rows(&state, &id, "/ip/hotspot/user/profile/print").await?;
    let mut legacy = None;
    let profiles = rows
        .iter()
        .map(|row| {
            let (template, pending) = template_for_row(&state, &id, row, &mut legacy)?;
            Ok(ProfileRow::from_parts(row, &template, pending))
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok(Json(profiles))
}

/// Field bersama untuk tambah/ubah profil hotspot.
#[derive(Deserialize, Default)]
pub struct ProfileReq {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub rate_limit: String,
    #[serde(default)]
    pub shared_users: String,
    #[serde(default)]
    pub validity: String,
    /// Masa berlaku voucher wall-clock (ZHAAEXP) - terpisah dari limit-uptime.
    #[serde(default)]
    pub expiry: String,
    #[serde(default)]
    pub idle_timeout: String,
    #[serde(default)]
    pub comment: String,
    /// Durasi sesi (mis. "1d", "12h") - `session-timeout` di RouterOS.
    #[serde(default)]
    pub session_timeout: String,
    /// Script on-login profil (skema ZHAAEXP): `None` = tidak diubah,
    /// `Some("")` = hapus script, `Some(isi)` = ganti script.
    #[serde(default)]
    pub on_login: Option<String>,
    #[serde(default)]
    pub address_pool: String,
    #[serde(default)]
    pub parent_queue: String,
    #[serde(default)]
    pub expired_mode: Option<String>,
    /// Kuota tiap voucher (byte) - dikirim ke user saat voucher dibuat.
    #[serde(default)]
    pub limit_bytes_total: Option<u64>,
    #[serde(default)]
    pub limit_bytes_down: Option<u64>,
    #[serde(default)]
    pub limit_bytes_up: Option<u64>,
    #[serde(default)]
    pub(crate) replace_template: bool,
}

impl ProfileReq {
    /// Kumpulkan `(key, value)` hanya untuk field yang terisi -> param RouterOS.
    pub(super) fn params(&self) -> Vec<(&str, &str)> {
        let mut p = Vec::new();
        if !self.name.trim().is_empty() {
            p.push(("name", self.name.trim()));
        }
        if !self.rate_limit.trim().is_empty() {
            p.push(("rate-limit", self.rate_limit.trim()));
        }
        if !self.shared_users.trim().is_empty() {
            p.push(("shared-users", self.shared_users.trim()));
        }
        // Template voucher disimpan di on-login, di luar atribut native profil.
        if !self.idle_timeout.trim().is_empty() {
            p.push(("idle-timeout", self.idle_timeout.trim()));
        }
        if !self.session_timeout.trim().is_empty() {
            p.push(("session-timeout", self.session_timeout.trim()));
        }
        if !self.address_pool.trim().is_empty() {
            p.push(("address-pool", self.address_pool.trim()));
        }
        if !self.parent_queue.trim().is_empty() {
            p.push(("parent-queue", self.parent_queue.trim()));
        }
        // `on-login` SAH di profil RouterOS 7 (berbeda dari `comment` yang
        // ditolak 422). Nilai kosong tetap dikirim = perintah hapus script.
        if let Some(s) = &self.on_login {
            p.push(("on-login", s.trim()));
        }
        p
    }

    pub(super) fn has_meta(&self) -> bool {
        self.replace_template
            || self.expired_mode.is_some()
            || !self.validity.trim().is_empty()
            || !self.expiry.trim().is_empty()
            || !self.comment.trim().is_empty()
            || self.limit_bytes_total.is_some()
            || self.limit_bytes_down.is_some()
            || self.limit_bytes_up.is_some()
    }
}
