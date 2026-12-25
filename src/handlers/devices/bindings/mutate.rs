use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{created, mt_client, mt_delete, ok, Created, OkResponse},
    },
    mikrotik::{Client, RosBool},
    state::AppState,
};

use super::handlers::{
    ada_limit, hapus_limit, hapus_limit_client, pasang_limit, pasang_limit_client,
};
use super::helpers::{
    cari_binding_client, max_limit, pastikan_mac_unik, pastikan_mac_unik_client,
    target_untuk_binding, target_untuk_binding_client,
};
use super::rules::{mac_normal, mac_untuk_queue, BINDING_WRITE};
use super::update::{update_ip_binding_client, update_ip_binding_demo};
use super::{BindingRow, IpBindingReq};

/// Rencana limit bandwidth dari permintaan tambah binding: (MAC queue, max).
fn limit_request(req: &IpBindingReq) -> AppResult<Option<(String, String)>> {
    if !ada_limit(&req.limit_down, &req.limit_up) {
        return Ok(None);
    }
    let mac = mac_untuk_queue(&req.mac)?;
    let max = max_limit(&req.limit_down, &req.limit_up)?;
    Ok(Some((mac, max)))
}

/// Tambah IP binding (bypassed = gratis, blocked = tolak).
pub async fn create_ip_binding(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<IpBindingReq>,
) -> AppResult<Json<Created>> {
    let _guard = BINDING_WRITE.lock().await;
    if crate::handlers::demo::is_demo(&id) {
        return create_demo(&state, &id, req).await;
    }
    let mut client = mt_client(&state, &id).await?;
    let new_id = create_client(&state, &id, &mut client, &req).await?;
    Ok(created(new_id))
}

async fn create_client(
    state: &AppState,
    rid: &str,
    client: &mut Client,
    req: &IpBindingReq,
) -> AppResult<String> {
    let mac = mac_normal(&req.mac);
    let limit = limit_request(req)?;
    if let Some(mac) = mac.as_deref() {
        pastikan_mac_unik_client(client, "", mac).await?;
    }
    // Siapkan target sebelum menulis supaya kegagalan baca host tidak
    // meninggalkan binding setengah jadi.
    let target = match &limit {
        Some((qmac, _)) => Some(target_untuk_binding_client(client, &req.address, qmac).await?),
        None => None,
    };
    let binding_mac = mac.as_deref().unwrap_or_else(|| req.mac.trim());
    let mut params: Vec<(&str, &str)> = vec![("type", req.binding_type.as_str())];
    if !binding_mac.is_empty() {
        params.push(("mac-address", binding_mac));
    }
    if !req.address.trim().is_empty() {
        params.push(("address", req.address.trim()));
    }
    if !req.comment.trim().is_empty() {
        params.push(("comment", req.comment.trim()));
    }
    let new_id = client.add("/ip/hotspot/ip-binding/add", &params).await?;
    if let (Some((qmac, max)), Some(target)) = (limit, target) {
        if let Err(e) =
            pasang_limit_client(client, &new_id, &qmac, &target, RosBool::NO, &max).await
        {
            // Queue ditolak router (mis. target MAC tidak didukung) -> jangan
            // tinggalkan binding setengah jadi. Pakai koneksi baru: kalau
            // kegagalannya `!fatal` atau IO, koneksi ini sudah mati sehingga
            // rollback di koneksi yang sama akan diam-diam gagal.
            let _ = mt_delete(state, rid, "/ip/hotspot/ip-binding/remove", &new_id).await;
            return Err(e);
        }
    }
    Ok(new_id)
}

async fn create_demo(state: &AppState, id: &str, req: IpBindingReq) -> AppResult<Json<Created>> {
    let mac = mac_normal(&req.mac);
    if let Some(mac) = mac.as_deref() {
        pastikan_mac_unik(state, id, "", mac).await?;
    }
    let binding_mac = mac.as_deref().unwrap_or_else(|| req.mac.trim());
    let limit = limit_request(&req)?;
    let target = match &limit {
        Some((qmac, _)) => Some(target_untuk_binding(state, id, &req.address, qmac).await?),
        None => None,
    };
    let new_id = demo::next_demo_id("b");
    let isi = |v: &str, fallback: &str| {
        let v = v.trim();
        if v.is_empty() {
            fallback.to_string()
        } else {
            v.to_string()
        }
    };
    demo::demo_bindings().push(BindingRow {
        id: new_id.clone(),
        mac: isi(binding_mac, "-"),
        address: isi(&req.address, "-"),
        binding_type: req.binding_type.clone(),
        server: "all".into(),
        comment: req.comment.trim().to_string(),
        disabled: RosBool::NO,
        limit_down: None,
        limit_up: None,
        ip_aktif: None,
    });
    if let (Some((qmac, max)), Some(target)) = (limit, target) {
        if let Err(e) = pasang_limit(state, id, &new_id, &qmac, &target, RosBool::NO, &max).await {
            demo::demo_bindings().retain(|row| row.id != new_id);
            return Err(e);
        }
    }
    Ok(created(new_id))
}

#[derive(Deserialize, Default)]
pub struct IpBindingUpdate {
    /// `"yes"`/`"no"` (atau `true`/`false`) - nilai lain ditolak 422.
    #[serde(default)]
    pub(super) disabled: Option<RosBool>,
    /// Field binding yang boleh diubah. `None` = biarkan nilai lama;
    /// `Some("")` = kosongkan (khusus `address` dan `comment`).
    #[serde(default)]
    pub(super) mac: Option<String>,
    #[serde(default)]
    pub(super) address: Option<String>,
    #[serde(default)]
    pub(super) binding_type: Option<String>,
    #[serde(default)]
    pub(super) comment: Option<String>,
}

pub(crate) fn binding_type_valid(v: &str) -> bool {
    matches!(v, "regular" | "bypassed" | "blocked")
}

/// Ubah IP binding (aktif/nonaktifkan, MAC, alamat, tipe, komentar).
pub async fn update_ip_binding(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
    AppJson(req): AppJson<IpBindingUpdate>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    if crate::handlers::demo::is_demo(&id) {
        update_ip_binding_demo(&state, &id, &bid, req).await?;
        return Ok(ok());
    }
    let mut client = mt_client(&state, &id).await?;
    update_ip_binding_client(&mut client, &bid, &req).await?;
    Ok(ok())
}

pub async fn delete_ip_binding(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    if crate::handlers::demo::is_demo(&id) {
        let binding = demo::demo_bindings()
            .iter()
            .find(|b| b.id == bid)
            .cloned()
            .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;
        hapus_limit(&state, &id, &binding).await?;
        demo::demo_bindings().retain(|b| b.id != bid);
        return Ok(ok());
    }
    // Bersihkan queue dulu - setelah binding hilang, tag-nya tidak bisa dicari
    // lagi dari daftar binding.
    let mut client = mt_client(&state, &id).await?;
    let binding = cari_binding_client(&mut client, &bid).await?;
    hapus_limit_client(&mut client, &binding).await?;
    client.remove("/ip/hotspot/ip-binding/remove", &bid).await?;
    Ok(ok())
}
