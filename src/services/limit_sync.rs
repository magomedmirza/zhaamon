use super::{bindings::*, RouterOps};
use crate::{
    error::{AppError, AppResult},
    handlers::system::default_policy,
    mikrotik::{FromRecord, Record},
};
use serde::Serialize;
/// Keadaan skrip/jadwal auto-sync di router.
#[derive(Debug, Serialize)]
pub struct LimitSyncStatus {
    pub script_ada: bool,
    pub jadwal_ada: bool,
    /// Keduanya ada = auto-sync berjalan.
    pub terpasang: bool,
    /// Source script masih sama dengan versi standar ZhaaMon.
    pub script_standar: bool,
    pub script_lama: bool,
    pub script_perlu_perbaikan: bool,
    pub script_tanpa_cleanup: bool,
    /// Interval scheduler yang terbaca (default `1m` bila belum ada).
    pub interval: String,
    /// Jumlah simple queue ber-tag `ZhaaMon-Binding:` yang ikut disinkronkan.
    pub queue_bertag: usize,
}

pub(crate) fn source_script_sama(source: &str, template: &str) -> bool {
    source.trim().lines().eq(template.trim().lines())
}

fn previous_target_lookup(source: &str) -> bool {
    // SHA-256 dari template standar sebelum perbaikan pencarian target MAC.
    const PREVIOUS: [u8; 32] = [
        228, 16, 179, 172, 201, 60, 88, 185, 18, 36, 80, 69, 220, 135, 211, 77, 68, 63, 192, 14,
        222, 0, 121, 27, 212, 131, 71, 210, 131, 242, 222, 215,
    ];
    let normalized = source.trim().lines().collect::<Vec<_>>().join("\n");
    ring::digest::digest(&ring::digest::SHA256, normalized.as_bytes()).as_ref() == PREVIOUS
}

pub(crate) fn script_limit_sync_lama(source: &str) -> bool {
    source_script_sama(source, SKEMA_SYNC_LIMIT_LAMA) || previous_target_lookup(source)
}

pub(crate) fn script_limit_sync_rusak(source: &str) -> bool {
    source_script_sama(source, SKEMA_SYNC_LIMIT_SINTAKS_LAMA)
}

pub(crate) fn script_limit_sync_tanpa_cleanup(source: &str) -> bool {
    source_script_sama(source, SKEMA_SYNC_LIMIT_TANPA_CLEANUP)
}

pub(crate) fn ringkas_status_limit_sync(
    scripts: &[Record],
    jadwal: &[Record],
    queues: &[BindingQueueRow],
) -> LimitSyncStatus {
    let script = scripts
        .iter()
        .find(|r| r.get_or("name", "") == NAMA_SYNC_LIMIT);
    let jadwal_ada = jadwal
        .iter()
        .any(|r| r.get_or("name", "") == NAMA_SYNC_LIMIT);
    let script_ada = script.is_some();
    LimitSyncStatus {
        script_ada,
        jadwal_ada,
        terpasang: script_ada && jadwal_ada,
        script_standar: script
            .map(|r| source_script_sama(r.get_or("source", ""), SKEMA_SYNC_LIMIT))
            .unwrap_or(false),
        script_lama: script.is_some_and(|r| script_limit_sync_lama(r.get_or("source", ""))),
        script_perlu_perbaikan: script
            .is_some_and(|r| script_limit_sync_rusak(r.get_or("source", ""))),
        script_tanpa_cleanup: script
            .is_some_and(|r| script_limit_sync_tanpa_cleanup(r.get_or("source", ""))),
        interval: jadwal
            .iter()
            .find(|r| r.get_or("name", "") == NAMA_SYNC_LIMIT)
            .map(|r| r.get_or("interval", INTERVAL_SYNC_LIMIT).to_string())
            .unwrap_or_else(|| INTERVAL_SYNC_LIMIT.to_string()),
        queue_bertag: queues
            .iter()
            .filter(|q| q.comment.starts_with(AWAL_TAG_BINDING))
            .count(),
    }
}

pub(crate) async fn install(
    client: &mut impl RouterOps,
) -> AppResult<(Vec<&'static str>, LimitSyncStatus)> {
    let mut scripts = client.read("/system/script/print", &[]).await?;
    if scripts.iter().any(|row| {
        row.get("name") == Some(NAMA_SYNC_LIMIT)
            && script_limit_sync_rusak(row.get_or("source", ""))
    }) {
        return Err(AppError::conflict(
            "Pilih Perbaiki script auto-sync di halaman IP Binding sebelum menjalankan auto-sync.",
        ));
    }
    if let Some(script) = scripts
        .iter_mut()
        .find(|r| r.get("name") == Some(NAMA_SYNC_LIMIT))
    {
        if previous_target_lookup(script.get_or("source", "")) {
            client
                .set(
                    "/system/script/set",
                    script.id(),
                    &[("source", SKEMA_SYNC_LIMIT)],
                )
                .await?;
            script.insert("source", SKEMA_SYNC_LIMIT.to_owned());
        }
    }
    let mut jadwal = client.read("/system/scheduler/print", &[]).await?;
    let mut dibuat = Vec::new();

    if !scripts
        .iter()
        .any(|r| r.get("name") == Some(NAMA_SYNC_LIMIT))
    {
        client
            .add(
                "/system/script/add",
                &[
                    ("name", NAMA_SYNC_LIMIT),
                    ("source", SKEMA_SYNC_LIMIT),
                    ("policy", default_policy()),
                    ("comment", KOMENTAR_SYNC_LIMIT),
                ],
            )
            .await?;
        dibuat.push("script");
        scripts = client.read("/system/script/print", &[]).await?;
    }

    let script_id = scripts
        .iter()
        .find(|r| r.get("name") == Some(NAMA_SYNC_LIMIT) && !r.id().is_empty())
        .map(Record::id)
        .ok_or_else(|| AppError::not_found("ID script auto-sync tidak ditemukan di router"))?;

    if !jadwal
        .iter()
        .any(|r| r.get("name") == Some(NAMA_SYNC_LIMIT))
    {
        let on_event = format!("/system script run {NAMA_SYNC_LIMIT}");
        client
            .add(
                "/system/scheduler/add",
                &[
                    ("name", NAMA_SYNC_LIMIT),
                    ("on-event", on_event.as_str()),
                    ("interval", INTERVAL_SYNC_LIMIT),
                    ("comment", KOMENTAR_SYNC_LIMIT),
                ],
            )
            .await?;
        dibuat.push("jadwal");
        jadwal = client.read("/system/scheduler/print", &[]).await?;
    }

    client
        .write("/system/script/run", &[(".id", script_id)])
        .await
        .map_err(|e| AppError::from(e).with_context("Gagal menjalankan script auto-sync"))?;
    let queues = client
        .read("/queue/simple/print", &[])
        .await
        .unwrap_or_default();
    let queues: Vec<_> = queues.iter().map(BindingQueueRow::from_record).collect();
    let status = ringkas_status_limit_sync(&scripts, &jadwal, &queues);
    Ok((dibuat, status))
}
