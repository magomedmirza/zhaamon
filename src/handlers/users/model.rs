use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::{
        demo,
        helpers::{mt_delete, mt_list, mt_rows, ok, OkResponse},
    },
    mikrotik::{FromRecord, Record, RosBool},
    state::AppState,
};

// -- Daftar user & sesi aktif --------------------------------------------------

/// User bawaan RouterOS yang tidak bisa dihapus - disembunyikan dari daftar,
/// antrean cetak, "hapus semua", dan hitungan jumlah user supaya tidak
/// membingungkan operator.
pub fn tersembunyi(name: &str) -> bool {
    crate::mikrotik::user_tersembunyi(name)
}

/// Satu user hotspot.
#[derive(Debug, Serialize, Clone)]
pub struct UserRow {
    pub id: String,
    pub name: String,
    pub password: String,
    pub profile: String,
    pub server: String,
    pub uptime: String,
    pub disabled: RosBool,
    pub comment: String,
    pub limit_uptime: String,
    pub limit_bytes_total: Option<u64>,
    pub limit_bytes_down: Option<u64>,
    pub limit_bytes_up: Option<u64>,
    pub bytes_in: Option<u64>,
    pub bytes_out: Option<u64>,
}

impl FromRecord for UserRow {
    fn from_record(r: &Record) -> Self {
        UserRow {
            id: r.id().to_string(),
            name: r.get_or("name", "-").to_string(),
            password: r.get_or("password", "").to_string(),
            profile: r.get_or("profile", "-").to_string(),
            server: r.get_or("server", "-").to_string(),
            uptime: r.get_or("uptime", "-").to_string(),
            disabled: r.get_ros_bool_or("disabled", RosBool::NO),
            comment: r.get_or("comment", "").to_string(),
            limit_uptime: r.get_or("limit-uptime", "").to_string(),
            limit_bytes_total: r.get_num("limit-bytes-total"),
            limit_bytes_down: r.get_num("limit-bytes-in"),
            limit_bytes_up: r.get_num("limit-bytes-out"),
            bytes_in: r.get_num("bytes-in"),
            bytes_out: r.get_num("bytes-out"),
        }
    }
}

pub async fn hotspot_users(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<UserRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        return demo::demo_hotspot_users(Path(id)).await;
    }
    let rows = mt_rows(&state, &id, "/ip/hotspot/user/print").await?;
    Ok(Json(
        rows.iter()
            .filter(|r| !tersembunyi(r.get_or("name", "")))
            .map(UserRow::from_record)
            .collect(),
    ))
}

/// Satu sesi hotspot yang sedang aktif.
#[derive(Debug, Serialize, Clone)]
pub struct ActiveRow {
    pub id: String,
    pub user: String,
    pub ip: String,
    pub mac: String,
    pub uptime: String,
    pub uptime_out: String,
    pub mac_active: String,
}

impl FromRecord for ActiveRow {
    fn from_record(r: &Record) -> Self {
        ActiveRow {
            id: r.id().to_string(),
            user: r.get_or("user", "-").to_string(),
            ip: r.get_or("address", "-").to_string(),
            mac: r.get_or("mac-address", "-").to_string(),
            uptime: r.get_or("uptime", "-").to_string(),
            uptime_out: r.get_or("uptime-out", "").to_string(),
            mac_active: r.get_or("mac-active", "").to_string(),
        }
    }
}

pub async fn hotspot_active(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<ActiveRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        let list = demo::demo_active();
        return Ok(Json(list.clone()));
    }
    mt_list(&state, &id, "/ip/hotspot/active/print").await
}

pub async fn delete_hotspot_user(
    State(state): State<AppState>,
    Path((id, uid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_users().retain(|u| u.id != uid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/ip/hotspot/user/remove", &uid).await?;
    Ok(ok())
}
