use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::{
        demo,
        helpers::{deleted, mt_delete, mt_delete_all, mt_list, ok, Deleted, OkResponse},
    },
    mikrotik::{FromRecord, Record},
    state::AppState,
};

/// Satu cookie hotspot (mac-cookie pelanggan).
#[derive(Debug, Serialize, Clone)]
pub struct CookieRow {
    pub id: String,
    pub host: String,
    pub mac: String,
    pub user: String,
    pub server: String,
    pub ttl: String,
}

impl FromRecord for CookieRow {
    fn from_record(r: &Record) -> Self {
        CookieRow {
            id: r.id().to_string(),
            host: r.get_or("host", "-").to_string(),
            mac: r.get_or("mac-address", "-").to_string(),
            user: r.get_or("user", "-").to_string(),
            server: r.get_or("server", "-").to_string(),
            ttl: r.get_or("ttl", "-").to_string(),
        }
    }
}

/// Cookie hotspot (mac-cookie pelanggan).
pub async fn hotspot_cookies(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<CookieRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(demo::demo_cookies().clone()));
    }
    mt_list(&state, &id, "/ip/hotspot/cookie/print").await
}

pub async fn delete_cookie(
    State(state): State<AppState>,
    Path((id, cid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_cookies().retain(|c| c.id != cid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/ip/hotspot/cookie/remove", &cid).await?;
    Ok(ok())
}

/// Hapus semua cookie sekaligus (biar pelanggan harus login ulang).
pub async fn delete_all_cookies(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Deleted>> {
    if crate::handlers::demo::is_demo(&id) {
        let mut list = demo::demo_cookies();
        let count = list.len();
        list.clear();
        return Ok(deleted(count));
    }
    let count = mt_delete_all(&state, &id, "/ip/hotspot/cookie").await?;
    Ok(deleted(count))
}
