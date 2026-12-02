use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;
use serde_json::json;

use crate::{
    error::{AppError, AppResult},
    handlers::{
        demo,
        helpers::{mt_client, ok, OkResponse},
        system::{default_policy, SchedulerRow, ScriptRow},
    },
    mikrotik::RosBool,
    state::AppState,
};

use super::super::bindings::rules::BINDING_WRITE;
use super::super::bindings::{
    INTERVAL_SYNC_LIMIT, KOMENTAR_SYNC_LIMIT, NAMA_SYNC_LIMIT, SKEMA_SYNC_LIMIT,
};
use super::status::{
    demo_status_limit_sync, demo_terapkan_sync_limit, script_limit_sync_lama,
    script_limit_sync_rusak, script_limit_sync_tanpa_cleanup, source_script_sama, LimitSyncStatus,
};

/// Terapkan versi standar terbaru pada sumber standar yang dikenali.
pub async fn upgrade_limit_sync(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    let periksa = |source: &str| {
        if script_limit_sync_lama(source)
            || script_limit_sync_rusak(source)
            || script_limit_sync_tanpa_cleanup(source)
        {
            Ok(true)
        } else if source_script_sama(source, SKEMA_SYNC_LIMIT) {
            Ok(false)
        } else {
            Err(AppError::conflict("Script auto-sync sudah disesuaikan. Tambahkan dukungan tag MAC pada script kustom secara manual."))
        }
    };
    if crate::handlers::demo::is_demo(&id) {
        let mut scripts = demo::demo_scripts();
        let script = scripts
            .iter_mut()
            .find(|s| s.name == NAMA_SYNC_LIMIT)
            .ok_or_else(|| AppError::not_found("Script auto-sync belum terpasang"))?;
        if periksa(&script.source)? {
            script.source = SKEMA_SYNC_LIMIT.into();
        }
    } else {
        let mut client = mt_client(&state, &id).await?;
        let scripts = client.comm_read("/system/script/print", &[]).await?;
        let script = scripts
            .iter()
            .find(|r| r.get("name") == Some(NAMA_SYNC_LIMIT) && !r.id().is_empty())
            .ok_or_else(|| AppError::not_found("Script auto-sync belum terpasang"))?;
        if periksa(script.get_or("source", ""))? {
            client
                .set(
                    "/system/script/set",
                    script.id(),
                    &[("source", SKEMA_SYNC_LIMIT)],
                )
                .await?;
        }
    }
    Ok(ok())
}

fn demo_pasang_limit_sync() -> LimitSyncHasil {
    let mut dibuat: Vec<&str> = Vec::new();
    let mut cleanup = false;

    {
        let mut scripts = demo::demo_scripts();
        if !scripts.iter().any(|s| s.name == NAMA_SYNC_LIMIT) {
            scripts.push(ScriptRow {
                id: demo::next_demo_id("sc"),
                name: NAMA_SYNC_LIMIT.into(),
                source: SKEMA_SYNC_LIMIT.into(),
                policy: default_policy().into(),
                owner: "admin".into(),
                run_count: "0".into(),
                last_started: "".into(),
                disabled: RosBool::NO,
            });
            dibuat.push("script");
        }
        if let Some(script) = scripts.iter_mut().find(|s| s.name == NAMA_SYNC_LIMIT) {
            let count = script.run_count.parse::<u64>().unwrap_or(0);
            script.run_count = count.saturating_add(1).to_string();
            cleanup = source_script_sama(&script.source, SKEMA_SYNC_LIMIT);
        }
    }
    {
        let mut jadwal = demo::demo_schedulers();
        let on_event = format!("/system script run {NAMA_SYNC_LIMIT}");
        if !jadwal.iter().any(|s| s.name == NAMA_SYNC_LIMIT) {
            jadwal.push(SchedulerRow {
                id: demo::next_demo_id("s"),
                name: NAMA_SYNC_LIMIT.into(),
                start_date: "".into(),
                start_time: "".into(),
                interval: INTERVAL_SYNC_LIMIT.into(),
                on_event,
                run_count: "0".into(),
                next_run: "".into(),
                comment: KOMENTAR_SYNC_LIMIT.into(),
                disabled: RosBool::NO,
            });
            dibuat.push("jadwal");
        }
    }

    demo_terapkan_sync_limit(cleanup);
    hasil_pasang_limit_sync(dibuat, demo_status_limit_sync())
}

/// Hasil pemasangan auto-sync.
#[derive(Debug, Serialize)]
pub struct LimitSyncHasil {
    pub ok: bool,
    pub dibuat: String,
    pub status: LimitSyncStatus,
    pub catatan: Vec<String>,
    /// Metadata `catatan` untuk klien i18n, sejajar indeksnya.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub catatan_i18n: Vec<serde_json::Value>,
}

fn hasil_pasang_limit_sync(dibuat: Vec<&str>, status: LimitSyncStatus) -> LimitSyncHasil {
    let mut catatan = Vec::new();
    let mut catatan_i18n = Vec::new();
    if status.queue_bertag == 0 {
        catatan.push(
            "Belum ada limit binding yang terpasang. Auto-sync akan bekerja setelah Anda mengatur limit pada minimal satu binding."
                .to_string(),
        );
        catatan_i18n.push(json!({
            "key": "binding.note.no_limits",
            "params": {}
        }));
    }
    if dibuat.is_empty() {
        catatan.push("Script auto-sync dijalankan dengan pengaturan router saat ini.".to_string());
        catatan_i18n.push(json!({
            "key": "binding.note.sync_ran",
            "params": {}
        }));
    }
    LimitSyncHasil {
        ok: true,
        dibuat: if dibuat.is_empty() {
            "tidak ada".to_string()
        } else {
            dibuat.join(" + ")
        },
        status,
        catatan,
        catatan_i18n,
    }
}

/// Buat komponen yang belum ada, lalu jalankan script sekali.
pub async fn pasang_limit_sync(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<LimitSyncHasil>> {
    let _guard = BINDING_WRITE.lock().await;
    if crate::handlers::demo::is_demo(&id) {
        if demo_status_limit_sync().script_perlu_perbaikan {
            return Err(AppError::conflict("Pilih Perbaiki script auto-sync di halaman IP Binding sebelum menjalankan auto-sync."));
        }
        return Ok(Json(demo_pasang_limit_sync()));
    }

    let mut client = mt_client(&state, &id).await?;
    let (dibuat, status) = crate::services::limit_sync::install(&mut client).await?;
    Ok(Json(hasil_pasang_limit_sync(dibuat, status)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catatan_i18n_hasil_pasang_limit_sync_berurutan() {
        let status = LimitSyncStatus {
            script_ada: false,
            jadwal_ada: false,
            terpasang: false,
            script_standar: false,
            script_lama: false,
            script_perlu_perbaikan: false,
            script_tanpa_cleanup: false,
            interval: String::new(),
            queue_bertag: 0,
        };
        let hasil = hasil_pasang_limit_sync(vec![], status);
        assert_eq!(hasil.catatan_i18n.len(), 2);
        assert_eq!(hasil.catatan_i18n[0]["key"], "binding.note.no_limits");
        assert_eq!(hasil.catatan_i18n[1]["key"], "binding.note.sync_ran");
    }
}
