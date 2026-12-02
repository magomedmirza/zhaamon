use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{mt_client, mt_with_client, ok, OkResponse},
    },
    mikrotik::Client,
    state::AppState,
    store,
};

use super::{
    expiry_template::{adapt_generated_expiry, on_login_with_template, template_for_row},
    profile::ProfileReq,
};

/// Balasan tambah profil (`{ok, id, name}`).
#[derive(Debug, Serialize)]
pub struct ProfileCreated {
    pub ok: bool,
    pub id: String,
    pub name: String,
}

/// Buat profil hotspot baru.
///
/// Catatan versi lite: tidak ada yang ditulis ke `/system/script` (hemat
/// storage & CPU router kelas kecil seperti hAP lite) - script ZHAAEXP hidup
/// sebagai properti `on-login` profil dan hanya dikirim bila diisi di form.
pub async fn create_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<ProfileReq>,
) -> AppResult<Json<ProfileCreated>> {
    if req.name.trim().is_empty() {
        return Err(AppError::validation("nama profil wajib diisi"));
    }
    let (script, template) = on_login_with_template(&req, store::ProfileMeta::default(), "")?;
    if crate::handlers::demo::is_demo(&id) {
        let name = req.name.trim().to_string();
        let new_id = demo::next_demo_id("p");
        demo::demo_profiles().push(demo::DemoProfileRow {
            id: new_id.clone(),
            name: name.clone(),
            comment: template.comment.unwrap_or_default(),
            rate_limit: req.rate_limit.trim().to_string(),
            shared_users: req.shared_users.trim().to_string(),
            validity: template.validity.unwrap_or_default(),
            expiry: template.expiry.unwrap_or_default(),
            idle_timeout: req.idle_timeout.trim().to_string(),
            session_timeout: req.session_timeout.trim().to_string(),
            on_login: script,
            address_pool: req.address_pool.trim().to_string(),
            parent_queue: req.parent_queue.trim().to_string(),
            price: String::new(),
            expired_mode: template.expired_mode,
            limit_bytes_total: template.limit_bytes_total,
            limit_bytes_down: template.limit_bytes_down,
            limit_bytes_up: template.limit_bytes_up,
        });
        return Ok(Json(ProfileCreated {
            ok: true,
            id: new_id,
            name,
        }));
    }
    let mut params = req.params();
    params.retain(|(key, _)| *key != "on-login");
    let mut client = mt_client(&state, &id).await?;
    let script = adapt_generated_expiry(&mut client, script).await?;
    params.push(("on-login", &script));
    let new_id = client.add("/ip/hotspot/user/profile/add", &params).await?;
    Ok(Json(ProfileCreated {
        ok: true,
        id: new_id,
        name: req.name.trim().to_string(),
    }))
}

/// Ubah profil hotspot (field kosong tidak diubah).
pub async fn update_profile(
    State(state): State<AppState>,
    Path((id, pid)): Path<(String, String)>,
    AppJson(req): AppJson<ProfileReq>,
) -> AppResult<Json<OkResponse>> {
    if req.params().is_empty() && !req.has_meta() {
        return Err(AppError::validation("tidak ada field yang diubah"));
    }
    if crate::handlers::demo::is_demo(&id) {
        let mut profiles = demo::demo_profiles();
        let Some(p) = profiles.iter_mut().find(|p| p.id == pid) else {
            return Err(AppError::not_found("profil demo tidak ditemukan"));
        };
        let (script, template) = on_login_with_template(
            &req,
            store::ProfileMeta {
                validity: Some(p.validity.clone()).filter(|value| !value.is_empty()),
                expiry: Some(p.expiry.clone()).filter(|value| !value.is_empty()),
                comment: Some(p.comment.clone()).filter(|value| !value.is_empty()),
                expired_mode: p.expired_mode.clone(),
                limit_bytes_total: p.limit_bytes_total,
                limit_bytes_down: p.limit_bytes_down,
                limit_bytes_up: p.limit_bytes_up,
            },
            &p.on_login,
        )?;
        let set = |dst: &mut String, src: &str| {
            let src = src.trim();
            if !src.is_empty() {
                *dst = src.to_string();
            }
        };
        set(&mut p.name, &req.name);
        set(&mut p.rate_limit, &req.rate_limit);
        set(&mut p.shared_users, &req.shared_users);
        set(&mut p.idle_timeout, &req.idle_timeout);
        set(&mut p.session_timeout, &req.session_timeout);
        set(&mut p.address_pool, &req.address_pool);
        set(&mut p.parent_queue, &req.parent_queue);
        p.on_login = script;
        p.validity = template.validity.unwrap_or_default();
        p.expiry = template.expiry.unwrap_or_default();
        p.comment = template.comment.unwrap_or_default();
        p.expired_mode = template.expired_mode;
        p.limit_bytes_total = template.limit_bytes_total;
        p.limit_bytes_down = template.limit_bytes_down;
        p.limit_bytes_up = template.limit_bytes_up;
        return Ok(ok());
    }
    let mut client = mt_client(&state, &id).await?;
    let rows = client
        .comm_read("/ip/hotspot/user/profile/print", &[])
        .await?;
    let row = rows
        .iter()
        .find(|row| row.id() == pid)
        .ok_or_else(|| AppError::not_found("Profil hotspot tidak ditemukan"))?;
    let (template, _) = template_for_row(&state, &id, row, &mut None)?;
    let (script, _) = on_login_with_template(&req, template, row.get_or("on-login", ""))?;
    let script = adapt_generated_expiry(&mut client, script).await?;
    let mut params = req.params();
    params.retain(|(key, _)| *key != "on-login");
    params.push(("on-login", &script));
    client
        .set("/ip/hotspot/user/profile/set", &pid, &params)
        .await?;
    Ok(ok())
}

/// Hapus profil hotspot.
pub async fn delete_profile(
    State(state): State<AppState>,
    Path((id, pid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_profiles().retain(|p| p.id != pid);
        return Ok(ok());
    }
    // Ambil nama dulu sebelum dihapus - untuk bersihkan meta lokal.
    let name = mt_with_client(&state, &id, |mut client| async move {
        let name = find_profile_name(&mut client, &pid).await?;
        client
            .remove("/ip/hotspot/user/profile/remove", &pid)
            .await?;
        Ok(name)
    })
    .await?;
    if !name.is_empty() {
        state
            .store
            .update_profile_meta(&id, |meta| meta.remove(&name).is_some())?;
    }
    Ok(ok())
}

/// Cari nama profil dari `.id` - filter `.id` di print tidak selalu diandalkan,
/// jadi print semua lalu cari di Rust.
pub async fn find_profile_name(client: &mut Client, pid: &str) -> AppResult<String> {
    let rows = client
        .comm_read("/ip/hotspot/user/profile/print", &[])
        .await?;
    Ok(rows
        .iter()
        .find(|r| r.id() == pid)
        .map(|r| r.get_or("name", "").to_string())
        .unwrap_or_default())
}
