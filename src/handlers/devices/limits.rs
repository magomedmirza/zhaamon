use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{ok, OkResponse},
    },
    state::AppState,
};

use super::bindings::handlers::{hapus_limit, pasang_limit};
use super::bindings::helpers::{
    cari_binding, demo_queues_binding, max_limit, pastikan_mac_unik, pecah_limit, queue_binding,
    queues_binding, target_untuk_binding,
};
use super::bindings::mutate::binding_row;
use super::bindings::rules::{mac_untuk_queue, BINDING_WRITE};
use super::bindings::{BindingQueueRow, BindingRow};

// -- Limit bandwidth per IP binding (simple queue) ---------------------------

/// Limit yang sedang berlaku pada satu binding. `down`/`up` dalam Mbps tanpa
/// akhiran; `max_limit` nilai mentah RouterOS (urutan upload/download, mis.
/// `"2M/10M"` untuk download 10 Mbps dan upload 2 Mbps).
#[derive(Debug, Serialize)]
pub struct BindingLimit {
    pub binding_id: String,
    pub down: Option<String>,
    pub up: Option<String>,
    pub max_limit: Option<String>,
    pub queue_id: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct BindingLimitReq {
    #[serde(default)]
    limit_down: String,
    #[serde(default)]
    limit_up: String,
}

pub(crate) fn limit_dari(binding: &BindingRow, queues: &[BindingQueueRow]) -> BindingLimit {
    let kosong = || BindingLimit {
        binding_id: binding.id.clone(),
        down: None,
        up: None,
        max_limit: None,
        queue_id: None,
    };
    match queue_binding(queues, &binding.id, &binding.mac) {
        Some(q) => {
            let (down, up) = pecah_limit(&q.max_limit);
            BindingLimit {
                binding_id: binding.id.clone(),
                down,
                up,
                max_limit: Some(q.max_limit.clone()),
                queue_id: Some(q.id.clone()),
            }
        }
        None => kosong(),
    }
}

fn binding_demo(bid: &str) -> AppResult<BindingRow> {
    demo::demo_bindings()
        .iter()
        .find(|b| b.id == bid)
        .cloned()
        .ok_or_else(|| AppError::not_found(format!("IP binding {bid} tidak ditemukan")))
}

/// Baca limit bandwidth sebuah binding.
pub async fn get_binding_limit(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
) -> AppResult<Json<BindingLimit>> {
    if crate::handlers::demo::is_demo(&id) {
        let binding = binding_demo(&bid)?;
        return Ok(Json(limit_dari(&binding, &demo_queues_binding())));
    }
    let binding = cari_binding(&state, &id, &bid).await?;
    let queues = queues_binding(&state, &id).await?;
    Ok(Json(limit_dari(&binding, &queues)))
}

/// Pasang/perbarui limit bandwidth. Membuat simple queue baru bila belum ada.
pub async fn set_binding_limit(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
    AppJson(req): AppJson<BindingLimitReq>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    if req.limit_down.trim().is_empty() || req.limit_up.trim().is_empty() {
        return Err(AppError::validation(
            "Download dan upload wajib diisi (Mbps)",
        ));
    }
    let max = max_limit(&req.limit_down, &req.limit_up)?;
    let binding = binding_row(&state, &id, &bid)
        .await?
        .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;
    let mac = mac_untuk_queue(&binding.mac)?;
    pastikan_mac_unik(&state, &id, &bid, &mac).await?;
    let target = target_untuk_binding(&state, &id, &binding.address, &mac).await?;
    pasang_limit(&state, &id, &bid, &mac, &target, binding.disabled, &max).await?;
    Ok(ok())
}

/// Hapus limit bandwidth (queue-nya saja, binding tetap ada).
pub async fn delete_binding_limit(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    let binding = binding_row(&state, &id, &bid)
        .await?
        .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;
    hapus_limit(&state, &id, &binding).await?;
    Ok(ok())
}
