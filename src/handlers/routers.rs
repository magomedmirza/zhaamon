use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use crate::{
    config::CONNECT_TIMEOUT,
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{mt_status, ok, OkResponse},
    },
    mikrotik::{fetch_status, parse_tls_fingerprint, Client, RouterStatus},
    retry::with_retry,
    services::routers,
    state::AppState,
    store::{RouterInput, RouterPatch, RouterPublic},
};

// ── Endpoint: manajemen router ────────────────────────────────────────────────

pub async fn list_routers(State(state): State<AppState>) -> AppResult<Json<Vec<RouterPublic>>> {
    let mut routers: Vec<RouterPublic> = state.store.list()?.into_iter().map(Into::into).collect();
    // Tambahin router demo biar muncul di daftar tanpa perlu tambah manual
    for (id, name, host) in [
        ("demo-ros7", "RouterOS 7 Demo", "demo-ros7"),
        ("demo-ros6", "RouterOS 6 Demo", "demo-ros6"),
    ] {
        if !routers.iter().any(|r| r.id == id) {
            routers.push(RouterPublic {
                id: id.into(),
                name: name.into(),
                host: host.into(),
                port: 8728,
                username: "demo".into(),
                use_tls: false,
                tls_fingerprint: String::new(),
            });
        }
    }
    routers.retain(|r| r.id != "demo");
    Ok(Json(routers))
}

pub fn default_port() -> u16 {
    8728
}

pub fn default_false() -> bool {
    false
}

/// Tambah router baru. Validasi (nama/host wajib, host unik) ada di `Store`.
pub async fn create_router(
    State(state): State<AppState>,
    AppJson(input): AppJson<RouterInput>,
) -> AppResult<Json<RouterPublic>> {
    let router = state.store.create(input)?;
    Ok(Json(router.into()))
}

/// Ubah sebagian field router. Field yang tidak dikirim dibiarkan seperti
/// semula; password kosong juga berarti "jangan diubah".
pub async fn update_router(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(patch): AppJson<RouterPatch>,
) -> AppResult<Json<RouterPublic>> {
    Ok(Json(routers::update(&state, &id, patch)?))
}

pub async fn delete_router(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<OkResponse>> {
    routers::delete(&state, &id)?;
    Ok(ok())
}

#[derive(Deserialize)]
pub struct LinkRouterProfiles {
    source_id: String,
}

pub async fn link_router_profiles(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<LinkRouterProfiles>,
) -> AppResult<Json<OkResponse>> {
    state.store.link_profile_meta(&id, &req.source_id)?;
    Ok(ok())
}

// ── Endpoint: koneksi ke router ───────────────────────────────────────────────

#[derive(Deserialize)]
pub struct TestRouter {
    host: String,
    #[serde(default = "default_port")]
    port: u16,
    username: String,
    password: String,
    #[serde(default = "default_false")]
    use_tls: bool,
    #[serde(default)]
    tls_fingerprint: String,
}

/// Test koneksi tanpa menyimpan (langsung dari input form).
pub async fn test_router(AppJson(req): AppJson<TestRouter>) -> AppResult<Json<RouterStatus>> {
    let fingerprint = req.use_tls.then_some(req.tls_fingerprint.as_str());
    if let Some(value) = fingerprint {
        parse_tls_fingerprint(value).map_err(AppError::validation)?;
    }
    let status = with_retry(|| async {
        let mut client = Client::connect(
            &req.host,
            req.port,
            &req.username,
            &req.password,
            CONNECT_TIMEOUT,
            fingerprint,
        )
        .await?;
        Ok(fetch_status(&mut client).await?)
    })
    .await?;
    Ok(Json(status))
}

/// Status router tersimpan (by id).
pub async fn router_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<RouterStatus>> {
    if crate::handlers::demo::is_demo(&id) {
        let Json(d) = demo::demo_router_status(Path(id)).await?;
        return Ok(Json(RouterStatus {
            uptime: d.uptime,
            version: d.version,
            family: d.family,
            major: d.major,
            cpu_load: d.cpu_load,
            cpu: d.cpu,
            cpu_count: d.cpu_count,
            cpu_frequency: d.cpu_frequency,
            architecture_name: d.architecture_name,
            platform: d.platform,
            free_memory: d.free_memory,
            total_memory: d.total_memory,
            board_name: d.board_name,
            model: d.model,
            date: d.date,
            time: d.time,
            hotspot_active: d.hotspot_active,
            hotspot_users: d.hotspot_users,
            partial: d.partial,
            warnings: d.warnings,
            warnings_i18n: d.warnings_i18n,
        }));
    }
    Ok(Json(mt_status(&state, &id).await?))
}
