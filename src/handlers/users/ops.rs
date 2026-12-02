use crate::services::users::user_params;
pub use crate::services::users::UserReq;
use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{
            created, deleted, mt_add, mt_comm, mt_read_session, mt_rows, mt_set, mt_with_client,
            ok, Created, Deleted, OkResponse,
        },
    },
    mikrotik::RosBool,
    state::AppState,
};

use super::model::{tersembunyi, UserRow};

// -- Endpoint: kelola user hotspot (tambah, ubah, reset counter, hapus semua) --

/// Pastikan nama user belum dipakai - TERMASUK user yang sedang nonaktif.
///
/// RouterOS bisa mengizinkan nama sama saat user lama berstatus disabled;
/// kalau dibiarkan, skrip on-login `find where name=$user` bisa mengenai user
/// lama (yang komentarnya sudah berisi ZHAAEXP) sehingga voucher baru tidak
/// pernah mendapat masa aktif. Lebih aman tolak di awal dengan pesan jelas.
pub(super) async fn ensure_nama_unik(
    state: &AppState,
    router_id: &str,
    name: &str,
    kecuali_id: Option<&str>,
) -> AppResult<()> {
    let bentrok = if crate::handlers::demo::is_demo(router_id) {
        let users = demo::demo_users();
        users
            .iter()
            .any(|u| u.name == name && kecuali_id != Some(u.id.as_str()))
    } else {
        mt_read_session(state, router_id, |mut router| async move {
            crate::services::users::name_taken(&mut router, name, kecuali_id).await
        })
        .await?
    };
    if bentrok {
        return Err(AppError::validation(format!(
            "nama pengguna \"{name}\" sudah ada (termasuk user nonaktif/expired). Buka user tersebut lalu aktifkan ulang \u{2014} komentar ZHAAEXP lama akan dibersihkan otomatis."
        )));
    }
    Ok(())
}

/// Tambah user hotspot baru (tombol "Tambah" di halaman Pengguna).
///
/// RouterOS: `/ip/hotspot/user/add` -> `.id` hasil. Kuota dikirim dalam byte,
/// batas uptime dalam durasi gaya RouterOS.
pub async fn create_hotspot_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<UserReq>,
) -> AppResult<Json<Created>> {
    if req.name.trim().is_empty() {
        return Err(AppError::validation("nama pengguna wajib diisi"));
    }
    let mut params = user_params(&req)?;
    // Saat menambah user, komentar kosong cukup dihilangkan (sama seperti
    // perilaku lama); pada update, komentar kosong justru dipakai untuk
    // membersihkan ZHAAEXP lama.
    params.retain(|(k, v)| k != "comment" || !v.is_empty());
    ensure_nama_unik(&state, &id, req.name.trim(), None).await?;
    if crate::handlers::demo::is_demo(&id) {
        let mut users = demo::demo_users();
        let next = users
            .iter()
            .filter_map(|u| u.id.strip_prefix("*demo"))
            .filter_map(|s| s.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let new_id = format!("*demo{next}");
        users.push(UserRow {
            id: new_id.clone(),
            name: req.name.trim().to_string(),
            password: req.password.clone(),
            profile: if req.profile.trim().is_empty() {
                "default".to_string()
            } else {
                req.profile.trim().to_string()
            },
            server: "hotspot1".to_string(),
            uptime: "0s".to_string(),
            disabled: req.disabled.unwrap_or(RosBool::NO),
            comment: req.comment.as_deref().unwrap_or("").trim().to_string(),
            limit_uptime: req.limit_uptime.as_deref().unwrap_or("").trim().to_string(),
            limit_bytes_total: req.limit_bytes_total,
            limit_bytes_down: req.limit_bytes_down,
            limit_bytes_up: req.limit_bytes_up,
            bytes_in: Some(0),
            bytes_out: Some(0),
        });
        return Ok(created(new_id));
    }
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let new_id = mt_add(&state, &id, "/ip/hotspot/user/add", &refs).await?;
    Ok(created(new_id))
}

/// Ubah user hotspot (field kosong = tidak diubah). Kuota dikirim dalam byte,
/// batas uptime dalam durasi gaya RouterOS.
pub async fn update_hotspot_user(
    State(state): State<AppState>,
    Path((id, uid)): Path<(String, String)>,
    AppJson(req): AppJson<UserReq>,
) -> AppResult<Json<OkResponse>> {
    let params = user_params(&req)?;
    if params.is_empty() {
        return Err(AppError::validation("tidak ada field yang diubah"));
    }
    if !req.name.trim().is_empty() {
        ensure_nama_unik(&state, &id, req.name.trim(), Some(&uid)).await?;
    }
    if crate::handlers::demo::is_demo(&id) {
        let mut users = demo::demo_users();
        let Some(u) = users.iter_mut().find(|u| u.id == uid) else {
            return Err(AppError::not_found("pengguna demo tidak ditemukan"));
        };
        if !req.name.trim().is_empty() {
            u.name = req.name.trim().to_string();
        }
        if !req.password.is_empty() {
            u.password = req.password.clone();
        }
        if !req.profile.trim().is_empty() {
            u.profile = req.profile.trim().to_string();
        }
        if let Some(c) = &req.comment {
            u.comment = c.trim().to_string();
        }
        if let Some(d) = req.disabled {
            u.disabled = d;
        }
        if let Some(v) = req.limit_uptime.as_deref().map(str::trim) {
            if !v.is_empty() {
                u.limit_uptime = v.to_string();
            }
        }
        if let Some(v) = req.limit_bytes_total {
            u.limit_bytes_total = Some(v);
        }
        if let Some(v) = req.limit_bytes_down {
            u.limit_bytes_down = Some(v);
        }
        if let Some(v) = req.limit_bytes_up {
            u.limit_bytes_up = Some(v);
        }
        return Ok(ok());
    }
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    mt_set(&state, &id, "/ip/hotspot/user/set", &uid, &refs).await?;
    Ok(ok())
}

/// Reset penghitung pemakaian (counter) user hotspot.
pub async fn reset_user_counters(
    State(state): State<AppState>,
    Path((id, uid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        let mut users = demo::demo_users();
        let Some(u) = users.iter_mut().find(|u| u.id == uid) else {
            return Err(AppError::not_found("pengguna demo tidak ditemukan"));
        };
        u.bytes_in = Some(0);
        u.bytes_out = Some(0);
        return Ok(ok());
    }
    mt_comm(
        &state,
        &id,
        "/ip/hotspot/user/reset-counters",
        &[(".id", uid.as_str())],
    )
    .await?;
    Ok(ok())
}

/// Hapus SEMUA user hotspot - kecuali yang disembunyikan (`default-trial`
/// tidak bisa dihapus di router). Satu-satu pada satu koneksi (lihat
/// `mt_delete_all` - RouterOS tak punya perintah hapus massal yang andal).
pub async fn delete_all_hotspot_users(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Deleted>> {
    if crate::handlers::demo::is_demo(&id) {
        let mut users = demo::demo_users();
        let before = users.len();
        // Pertahankan user bawaan, sama seperti perilaku di router asli.
        users.retain(|u| tersembunyi(&u.name));
        return Ok(deleted(before - users.len()));
    }
    let rows = mt_rows(&state, &id, "/ip/hotspot/user/print").await?;
    let ids: Vec<String> = rows
        .iter()
        .filter(|r| !tersembunyi(r.get_or("name", "")))
        .map(|r| r.id().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let n = ids.len();
    mt_with_client(&state, &id, |mut client| async move {
        for obj_id in &ids {
            client.remove("/ip/hotspot/user/remove", obj_id).await?;
        }
        Ok(())
    })
    .await?;
    Ok(deleted(n))
}
