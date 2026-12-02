use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use super::super::{NAMA_SKRIP_CLEANUP, NAMA_SKRIP_REBOOT, NAMA_SKRIP_ZHAAMON};
use super::demo::demo_zhaamon_status;
use crate::{
    error::AppResult,
    handlers::{
        devices::NAMA_SYNC_LIMIT, helpers::mt_with_client, ntp::read_ntp_status,
        profiles::has_expiry_script,
    },
    mikrotik::Record,
    state::AppState,
};

/// Status skema ZhaaMon di router (untuk memutuskan perlu pasang atau tidak).
#[derive(Debug, Serialize, Default)]
pub struct ZhaaMonSetupStatus {
    /// Script `ZhaaMon-Voucher-Expiry` sudah ada.
    pub script_ada: bool,
    /// Jadwal `ZhaaMon-Voucher-Expiry` sudah ada.
    pub jadwal_ada: bool,
    /// Keduanya ada = skema berjalan.
    pub terpasang: bool,
    /// Script `ZhaaMon-Auto-Reboot` sudah ada.
    pub script_reboot_ada: bool,
    /// Jadwal `ZhaaMon-Auto-Reboot` sudah ada.
    pub jadwal_reboot_ada: bool,
    /// Script `ZhaaMon-Cleanup-Disabled` sudah ada.
    pub script_cleanup_ada: bool,
    /// Jadwal `ZhaaMon-Cleanup-Disabled` sudah ada.
    pub jadwal_cleanup_ada: bool,
    /// Script `ZhaaMon-Binding-Limit-Sync` sudah ada.
    pub script_sync_ada: bool,
    /// Jadwal `ZhaaMon-Binding-Limit-Sync` sudah ada.
    pub jadwal_sync_ada: bool,
    /// Keduanya ada = auto-sync limit binding berjalan.
    pub sync_terpasang: bool,
    /// `/system/ntp/client` aktif DAN statusnya "synchronized".
    pub ntp_siap: bool,
    /// Status NTP mentah (mis. "synchronized", "waiting").
    pub ntp_status: String,
    /// Jumlah profil hotspot yang punya skema `on-login` ZHAAEXP. Tanpa ini,
    /// voucher tidak pernah ditandai waktu kedaluwarsa.
    pub profil_onlogin: usize,
}

/// Ringkas status skema dari hasil pembacaan router (fungsi murni - bisa diuji
/// tanpa router).
pub(in crate::handlers::system) fn ringkas_status(
    scripts: &[Record],
    jadwal: &[Record],
    profiles: &[Record],
    ntp_enabled: bool,
    ntp_status: &str,
) -> ZhaaMonSetupStatus {
    let script_ada = scripts
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SKRIP_ZHAAMON);
    let jadwal_ada = jadwal
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SKRIP_ZHAAMON);
    let script_reboot_ada = scripts
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SKRIP_REBOOT);
    let jadwal_reboot_ada = jadwal
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SKRIP_REBOOT);
    let script_cleanup_ada = scripts
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SKRIP_CLEANUP);
    let jadwal_cleanup_ada = jadwal
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SKRIP_CLEANUP);
    let script_sync_ada = scripts
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SYNC_LIMIT);
    let jadwal_sync_ada = jadwal
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SYNC_LIMIT);
    let profil_onlogin = profiles
        .iter()
        .filter(|r| has_expiry_script(r.get_or("on-login", "")))
        .count();
    let ntp_siap = ntp_enabled && ntp_status == "synchronized";
    ZhaaMonSetupStatus {
        script_ada,
        jadwal_ada,
        terpasang: script_ada && jadwal_ada,
        script_reboot_ada,
        jadwal_reboot_ada,
        script_cleanup_ada,
        jadwal_cleanup_ada,
        script_sync_ada,
        jadwal_sync_ada,
        sync_terpasang: script_sync_ada && jadwal_sync_ada,
        ntp_siap,
        ntp_status: ntp_status.to_string(),
        profil_onlogin,
    }
}

/// Baca status skema ZhaaMon pada SATU koneksi. Pembacaan NTP & profil
/// dianggap opsional supaya halaman tetap berguna bila router menolaknya.
pub async fn status_zhaamon(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ZhaaMonSetupStatus>> {
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(demo_zhaamon_status(&id)));
    }
    let (scripts, jadwal, profiles, ntp) = mt_with_client(&state, &id, |mut client| async move {
        let scripts = client
            .comm_read("/system/script/print", &[])
            .await
            .unwrap_or_default();
        let jadwal = client
            .comm_read("/system/scheduler/print", &[])
            .await
            .unwrap_or_default();
        let profiles = client
            .comm_read("/ip/hotspot/user/profile/print", &[])
            .await
            .unwrap_or_default();
        let ntp = read_ntp_status(&mut client).await.ok();
        Ok((scripts, jadwal, profiles, ntp))
    })
    .await?;

    let ntp_enabled = ntp.as_ref().is_some_and(|ntp| ntp.enabled);
    let ntp_status = ntp.as_ref().map(|ntp| ntp.status.as_str()).unwrap_or("");

    Ok(Json(ringkas_status(
        &scripts,
        &jadwal,
        &profiles,
        ntp_enabled,
        ntp_status,
    )))
}
