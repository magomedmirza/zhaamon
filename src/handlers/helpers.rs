//! Helper bersama untuk handler: buka koneksi, baca daftar (dengan retry),
//! operasi tulis standar, dan balasan seragam.
//!
//! Sebelum Langkah 4 setiap handler mengulang pola
//! `with_retry(|| async { connect_by_id(...); comm_read(...) })` + `json!` +
//! `.unwrap_or("-")` — 47 pemanggilan `connect_by_id`, 9 blok hapus kembar, dan
//! kata kunci mentah `"yes"`/`"no"`. Semua pola itu kini hanya ada di sini.

use std::future::Future;

use axum::Json;
use serde::Serialize;

use crate::{
    error::AppResult,
    mikrotik::{Client, FromRecord, Record},
    retry::{connect_by_id, with_retry},
    state::AppState,
};

// ── Balasan seragam ──────────────────────────────────────────────────────────

/// `{"ok": true}` — balasan umum untuk ubah/hapus.
#[derive(Debug, Serialize)]
pub struct OkResponse {
    pub ok: bool,
}

impl OkResponse {
    pub fn new() -> Self {
        OkResponse { ok: true }
    }
}

impl Default for OkResponse {
    fn default() -> Self {
        Self::new()
    }
}

/// Balasan `{"ok": true}`.
pub fn ok() -> Json<OkResponse> {
    Json(OkResponse::new())
}

/// `{"ok": true, "id": "…"}` — balasan tambah objek.
#[derive(Debug, Serialize)]
pub struct Created {
    pub ok: bool,
    pub id: String,
}

impl Created {
    pub fn new(id: String) -> Self {
        Created { ok: true, id }
    }
}

/// Balasan `{"ok": true, "id": …}`.
pub fn created(id: String) -> Json<Created> {
    Json(Created::new(id))
}

/// `{"ok": true, "count": n}` — balasan hapus massal.
#[derive(Debug, Serialize)]
pub struct Deleted {
    pub ok: bool,
    pub count: usize,
}

impl Deleted {
    pub fn new(count: usize) -> Self {
        Deleted { ok: true, count }
    }
}

/// Balasan `{"ok": true, "count": n}`.
pub fn deleted(count: usize) -> Json<Deleted> {
    Json(Deleted::new(count))
}

// ── Baca (dengan retry — jangan dipakai untuk operasi tulis) ─────────────────

/// Baca daftar dengan parameter opsional (mis. `("?comment", "ZhaaMon")`;
/// aturan penulisan kata ada di `Client::words_for`).
pub async fn mt_rows_with(
    state: &AppState,
    id: &str,
    path: &str,
    params: &[(&str, &str)],
) -> AppResult<Vec<Record>> {
    mt_read_session(state, id, |mut client| async move {
        Ok(client.comm_read(path, params).await?)
    })
    .await
}

/// Baca daftar tanpa parameter.
pub async fn mt_rows(state: &AppState, id: &str, path: &str) -> AppResult<Vec<Record>> {
    mt_rows_with(state, id, path, &[]).await
}

/// Baca daftar lalu petakan ke DTO bertipe (`T: FromRecord`).
pub async fn mt_list<T: FromRecord>(
    state: &AppState,
    id: &str,
    path: &str,
) -> AppResult<Json<Vec<T>>> {
    let rows = mt_rows(state, id, path).await?;
    Ok(Json(rows.iter().map(T::from_record).collect()))
}

// ── Tulis (sengaja TANPA retry: tidak boleh tercatat dua kali) ───────────────

/// Koneksi baru untuk operasi tulis.
pub async fn mt_client(state: &AppState, id: &str) -> AppResult<Client> {
    connect_by_id(state, id).await
}

/// Tambah objek → `.id` hasil.
pub async fn mt_add(
    state: &AppState,
    id: &str,
    path: &str,
    params: &[(&str, &str)],
) -> AppResult<String> {
    let mut client = mt_client(state, id).await?;
    Ok(client.add(path, params).await?)
}

/// Ubah objek berdasar `.id`.
pub async fn mt_set(
    state: &AppState,
    id: &str,
    path: &str,
    target: &str,
    params: &[(&str, &str)],
) -> AppResult<()> {
    let mut client = mt_client(state, id).await?;
    client.set(path, target, params).await?;
    Ok(())
}

/// Hapus satu objek berdasar `.id`.
pub async fn mt_delete(state: &AppState, id: &str, path: &str, target: &str) -> AppResult<()> {
    let mut client = mt_client(state, id).await?;
    client.remove(path, target).await?;
    Ok(())
}

/// Hapus SEMUA objek di `base` (mis. `/ip/hotspot/cookie`): print `.id` lalu
/// hapus satu-satu pada **satu** koneksi. RouterOS tidak punya perintah hapus
/// massal yang andal di semua versi. Mengembalikan jumlah yang terhapus.
pub async fn mt_delete_all(state: &AppState, id: &str, base: &str) -> AppResult<usize> {
    let mut client = mt_client(state, id).await?;
    let rows = client.comm_read(&format!("{base}/print"), &[]).await?;
    let ids: Vec<String> = rows
        .iter()
        .map(|r| r.id().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let hapus = format!("{base}/remove");
    for obj_id in &ids {
        client.remove(&hapus, obj_id).await?;
    }
    Ok(ids.len())
}

/// Jalankan beberapa operasi pada **satu** koneksi — hemat untuk operasi
/// beruntun (mis. membuat banyak voucher) supaya tidak connect berulang.
pub async fn mt_with_client<T, F, Fut>(state: &AppState, id: &str, f: F) -> AppResult<T>
where
    F: FnOnce(Client) -> Fut,
    Fut: Future<Output = AppResult<T>>,
{
    f(mt_client(state, id).await?).await
}

/// Beberapa operasi BACA pada satu koneksi, **dengan** percobaan ulang.
pub async fn mt_read_session<T, F, Fut>(state: &AppState, id: &str, f: F) -> AppResult<T>
where
    F: Fn(Client) -> Fut,
    Fut: Future<Output = AppResult<T>>,
{
    with_retry(|| mt_with_client(state, id, &f)).await
}

/// Perintah aksi pada satu koneksi baru (bukan add/set/remove), mis.
/// `/ip/hotspot/user/reset-counters` dengan `(".id", id)` → `=.id=*1`.
pub async fn mt_comm(
    state: &AppState,
    id: &str,
    cmd: &str,
    params: &[(&str, &str)],
) -> AppResult<()> {
    let mut client = mt_client(state, id).await?;
    client.comm(cmd, params).await?;
    Ok(())
}

pub use crate::services::routers::mt_status;
