use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    error::AppResult,
    handlers::{
        demo,
        helpers::mt_rows,
        users::{ActiveRow, UserRow},
    },
    mikrotik::FromRecord,
    state::AppState,
};

use super::super::bindings::helpers::{demo_queues_binding, queues_binding};
use super::super::{bindings::BindingRow, HostRow};
use super::report::{fasttrack_dari_record, profil_dari_record, susun_laporan_queue, QueueReport};

/// Monitor simple queue + detector penyebab limit tidak berlaku.
/// Hanya membaca router; perbaikan memakai endpoint yang sudah ada
/// (`limit-sync` dan `hotspot/active`).
pub async fn queues_monitor(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<QueueReport>> {
    if crate::handlers::demo::is_demo(&id) {
        let profil = demo::demo_profiles()
            .iter()
            .filter(|p| !p.rate_limit.trim().is_empty())
            .map(|p| (p.name.clone(), p.rate_limit.clone()))
            .collect();
        let bindings = demo::demo_bindings().clone();
        let hosts = demo::demo_hosts().clone();
        let laporan = susun_laporan_queue(
            demo_queues_binding(),
            &bindings,
            Some(&hosts),
            &demo::demo_users(),
            &demo::demo_active(),
            profil,
            vec!["fasttrack-connection (demo)".into()],
        );
        return Ok(Json(laporan));
    }

    let queues = queues_binding(&state, &id).await?;
    let bindings: Vec<BindingRow> = mt_rows(&state, &id, "/ip/hotspot/ip-binding/print")
        .await
        .unwrap_or_default()
        .iter()
        .map(BindingRow::from_record)
        .collect();
    let hosts = if queues
        .iter()
        .any(|q| super::report::queue_bertag(q) && super::report::target_bermasalah(&q.target))
    {
        mt_rows(&state, &id, "/ip/hotspot/host/print")
            .await
            .ok()
            .map(|rows| rows.iter().map(HostRow::from_record).collect::<Vec<_>>())
    } else {
        None
    };
    let users: Vec<UserRow> = mt_rows(&state, &id, "/ip/hotspot/user/print")
        .await
        .unwrap_or_default()
        .iter()
        .map(UserRow::from_record)
        .collect();
    let aktif: Vec<ActiveRow> = mt_rows(&state, &id, "/ip/hotspot/active/print")
        .await
        .unwrap_or_default()
        .iter()
        .map(ActiveRow::from_record)
        .collect();
    let profil = profil_dari_record(
        &mt_rows(&state, &id, "/ip/hotspot/user/profile/print")
            .await
            .unwrap_or_default(),
    );
    let fasttrack = fasttrack_dari_record(
        &mt_rows(&state, &id, "/ip/firewall/filter/print")
            .await
            .unwrap_or_default(),
    );

    Ok(Json(susun_laporan_queue(
        queues,
        &bindings,
        hosts.as_deref(),
        &users,
        &aktif,
        profil,
        fasttrack,
    )))
}
