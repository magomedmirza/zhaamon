use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::{demo, helpers::mt_list},
    mikrotik::{FromRecord, Record},
    state::AppState,
};

// -- IP pool (sumber dropdown "Address pool" di form profil) ------------------

/// Nama IP pool di router.
///
/// Hanya `name` yang dikirim: kolom `ranges` RouterOS berupa beberapa atribut
/// berulang per baris, sedangkan parser kita menyimpannya dalam map sehingga
/// hanya range terakhir yang tersisa - menampilkan sebagian itu menyesatkan.
/// Dropdown Winbox pun hanya menampilkan nama.
#[derive(Debug, Serialize)]
pub struct PoolRow {
    pub name: String,
}

impl FromRecord for PoolRow {
    fn from_record(r: &Record) -> Self {
        PoolRow {
            name: r.get_or("name", "-").to_string(),
        }
    }
}

/// Daftar IP pool (`/ip/pool`) untuk dropdown address-pool form profil.
pub async fn ip_pools(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<PoolRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(demo::demo_ip_pools()));
    }
    mt_list(&state, &id, "/ip/pool/print").await
}
