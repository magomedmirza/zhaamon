use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    error::AppResult,
    handlers::{demo, helpers::mt_read_session},
    mikrotik::FromRecord,
    state::AppState,
};

use super::super::bindings::helpers::target_ip;
use super::super::bindings::rules::mac_normal;
use super::super::HostRow;
use super::super::{
    BindingQueueRow, BindingRow, AWAL_TAG_BINDING, INTERVAL_SYNC_LIMIT, NAMA_SYNC_LIMIT,
    SKEMA_SYNC_LIMIT, TARGET_PLACEHOLDER,
};

// -- Auto-sync target limit dari MAC (script + scheduler) ---------------------

pub use crate::services::limit_sync::LimitSyncStatus;
pub(crate) use crate::services::limit_sync::{
    ringkas_status_limit_sync, script_limit_sync_lama, script_limit_sync_rusak,
    script_limit_sync_tanpa_cleanup, source_script_sama,
};
pub(crate) fn demo_status_limit_sync() -> LimitSyncStatus {
    let script = {
        let scripts = demo::demo_scripts();
        scripts.iter().find(|s| s.name == NAMA_SYNC_LIMIT).cloned()
    };
    let jadwal = {
        let jadwal = demo::demo_schedulers();
        jadwal.iter().find(|s| s.name == NAMA_SYNC_LIMIT).cloned()
    };
    let queue_bertag = demo::demo_binding_queues()
        .iter()
        .filter(|q| q.comment.starts_with(AWAL_TAG_BINDING))
        .count();
    let script_ada = script.is_some();
    let jadwal_ada = jadwal.is_some();
    LimitSyncStatus {
        script_ada,
        jadwal_ada,
        terpasang: script_ada && jadwal_ada,
        script_standar: script
            .as_ref()
            .map(|s| source_script_sama(&s.source, SKEMA_SYNC_LIMIT))
            .unwrap_or(false),
        script_lama: script
            .as_ref()
            .is_some_and(|s| script_limit_sync_lama(&s.source)),
        script_perlu_perbaikan: script
            .as_ref()
            .is_some_and(|s| script_limit_sync_rusak(&s.source)),
        script_tanpa_cleanup: script
            .as_ref()
            .is_some_and(|s| script_limit_sync_tanpa_cleanup(&s.source)),
        interval: jadwal
            .map(|s| s.interval)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| INTERVAL_SYNC_LIMIT.to_string()),
        queue_bertag,
    }
}

async fn status_limit_sync_data(state: &AppState, rid: &str) -> AppResult<LimitSyncStatus> {
    if crate::handlers::demo::is_demo(rid) {
        return Ok(demo_status_limit_sync());
    }
    let (scripts, jadwal, queues) = mt_read_session(state, rid, |mut client| async move {
        let scripts = client.comm_read("/system/script/print", &[]).await?;
        let jadwal = client.comm_read("/system/scheduler/print", &[]).await?;
        let queues = client
            .comm_read("/queue/simple/print", &[])
            .await
            .unwrap_or_default();
        Ok((scripts, jadwal, queues))
    })
    .await?;
    let queues: Vec<BindingQueueRow> = queues.iter().map(BindingQueueRow::from_record).collect();
    Ok(ringkas_status_limit_sync(&scripts, &jadwal, &queues))
}

/// GET status auto-sync limit binding.
pub async fn status_limit_sync(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<LimitSyncStatus>> {
    Ok(Json(status_limit_sync_data(&state, &id).await?))
}

/// Terapkan logika script ke data demo supaya perilakunya bisa dicoba tanpa
/// router (termasuk perubahan IP host).
pub(crate) fn demo_terapkan_sync_limit(cleanup: bool) {
    let bindings = demo::demo_bindings().clone();
    let hosts = demo::demo_hosts().clone();
    let sessions = demo::demo_active().clone();
    let mut queues = demo::demo_binding_queues();
    demo_sinkronkan_queue(&mut queues, &bindings, &hosts, &sessions, cleanup);
}

pub(crate) fn demo_sinkronkan_queue(
    queues: &mut Vec<BindingQueueRow>,
    bindings: &[BindingRow],
    hosts: &[HostRow],
    sessions: &[crate::handlers::users::ActiveRow],
    cleanup: bool,
) {
    queues.retain_mut(|q| {
        let Some(key) = q.comment.strip_prefix(AWAL_TAG_BINDING) else {
            return true;
        };
        let mut cocok = bindings.iter().filter(|b| {
            b.id == key
                || mac_normal(&b.mac)
                    .as_deref()
                    .is_some_and(|mac| mac.eq_ignore_ascii_case(key))
        });
        let Some(b) = cocok.next() else {
            return !cleanup || mac_normal(key).as_deref() != Some(key);
        };
        if cocok.next().is_some() {
            q.target = TARGET_PLACEHOLDER.into();
            return true;
        }
        q.target = match target_ip(&b.address) {
            Ok(t) => t,
            Err(_) => crate::services::binding_limits::ip_perangkat(hosts, sessions, &b.mac)
                .and_then(|ip| target_ip(&ip).ok())
                .unwrap_or_else(|| TARGET_PLACEHOLDER.to_string()),
        };
        true
    });
}
