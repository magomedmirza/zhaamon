use super::super::templates::voucher_source;
use super::super::{
    default_policy, SchedulerRow, ScriptRow, INTERVAL_JADWAL_REBOOT, INTERVAL_JADWAL_ZHAAMON,
    NAMA_SKRIP_CLEANUP, NAMA_SKRIP_REBOOT, NAMA_SKRIP_ZHAAMON, SKEMA_CLEANUP, SKEMA_KADALUARSA,
    SKEMA_REBOOT, START_TIME_REBOOT,
};
use super::status::ZhaaMonSetupStatus;
use super::types::ZhaaMonSetupHasil;
use crate::{
    handlers::{
        demo,
        devices::{INTERVAL_SYNC_LIMIT, KOMENTAR_SYNC_LIMIT, NAMA_SYNC_LIMIT, SKEMA_SYNC_LIMIT},
        ntp::demo_ntp_status,
        profiles::has_expiry_script,
    },
    mikrotik::RosBool,
};

/// Status skema ZhaaMon versi demo (dihitung dari data in-memory).
pub(super) fn demo_zhaamon_status(id: &str) -> ZhaaMonSetupStatus {
    let ntp = demo_ntp_status(id);
    let profil_onlogin = demo::demo_profiles()
        .iter()
        .filter(|p| has_expiry_script(&p.on_login))
        .count();
    let (script_ada, script_reboot_ada, script_cleanup_ada, script_sync_ada) = {
        let scripts = demo::demo_scripts();
        (
            scripts.iter().any(|s| s.name == NAMA_SKRIP_ZHAAMON),
            scripts.iter().any(|s| s.name == NAMA_SKRIP_REBOOT),
            scripts.iter().any(|s| s.name == NAMA_SKRIP_CLEANUP),
            scripts.iter().any(|s| s.name == NAMA_SYNC_LIMIT),
        )
    };
    let (jadwal_ada, jadwal_reboot_ada, jadwal_cleanup_ada, jadwal_sync_ada) = {
        let jadwal = demo::demo_schedulers();
        (
            jadwal.iter().any(|s| s.name == NAMA_SKRIP_ZHAAMON),
            jadwal.iter().any(|s| s.name == NAMA_SKRIP_REBOOT),
            jadwal.iter().any(|s| s.name == NAMA_SKRIP_CLEANUP),
            jadwal.iter().any(|s| s.name == NAMA_SYNC_LIMIT),
        )
    };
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
        ntp_siap: ntp.enabled && ntp.status == "synchronized",
        ntp_status: ntp.status,
        profil_onlogin,
    }
}

/// Pemasangan skema ZhaaMon versi demo - hanya mengubah data in-memory,
/// tidak menyentuh router dan tidak menulis apa pun ke disk.
pub(in crate::handlers::system) fn demo_setup_zhaamon(id: &str, timpa: bool) -> ZhaaMonSetupHasil {
    let mut dibuat = Vec::new();
    let family = demo::demo_kind(id);
    let expiry_source = voucher_source(SKEMA_KADALUARSA, family);
    let cleanup_source = voucher_source(SKEMA_CLEANUP, family);

    {
        let mut scripts = demo::demo_scripts();
        for (nama, source, policy, label) in [
            (
                NAMA_SKRIP_ZHAAMON,
                expiry_source.as_ref(),
                default_policy(),
                "script",
            ),
            (
                NAMA_SKRIP_REBOOT,
                SKEMA_REBOOT,
                "reboot,read,write,policy,test",
                "script reboot",
            ),
            (
                NAMA_SKRIP_CLEANUP,
                cleanup_source.as_ref(),
                default_policy(),
                "script cleanup",
            ),
            (
                NAMA_SYNC_LIMIT,
                SKEMA_SYNC_LIMIT,
                default_policy(),
                "script sync limit",
            ),
        ] {
            if let Some(s) = scripts.iter_mut().find(|s| s.name == nama) {
                if timpa {
                    s.source = source.into();
                    dibuat.push(format!("{label} diperbarui"));
                }
            } else {
                let id = demo::next_demo_id("sc");
                scripts.push(ScriptRow {
                    id,
                    name: nama.into(),
                    source: source.into(),
                    policy: policy.into(),
                    owner: "admin".into(),
                    run_count: "0".into(),
                    last_started: "".into(),
                    disabled: RosBool::NO,
                });
                dibuat.push(label.into());
            }
        }
    }

    {
        let mut jadwal = demo::demo_schedulers();
        let on_event_expiry = format!("/system script run {NAMA_SKRIP_ZHAAMON}");
        let on_event_reboot = format!("/system script run {NAMA_SKRIP_REBOOT}");
        let on_event_cleanup = format!("/system script run {NAMA_SKRIP_CLEANUP}");
        let on_event_sync = format!("/system script run {NAMA_SYNC_LIMIT}");
        for (nama, on_event, start_time, interval, komentar, label) in [
            (
                NAMA_SKRIP_ZHAAMON,
                on_event_expiry.as_str(),
                "",
                INTERVAL_JADWAL_ZHAAMON,
                "Pemeriksaan kadaluarsa voucher ZhaaMon",
                "jadwal",
            ),
            (
                NAMA_SKRIP_REBOOT,
                on_event_reboot.as_str(),
                START_TIME_REBOOT,
                INTERVAL_JADWAL_REBOOT,
                "Auto-reboot harian jam 04:00 AM",
                "jadwal reboot",
            ),
            (
                NAMA_SKRIP_CLEANUP,
                on_event_cleanup.as_str(),
                "00:00:00",
                "7d",
                "Cleanup voucher kedaluwarsa setiap 7 hari pukul 00:00",
                "jadwal cleanup",
            ),
            (
                NAMA_SYNC_LIMIT,
                on_event_sync.as_str(),
                "",
                INTERVAL_SYNC_LIMIT,
                KOMENTAR_SYNC_LIMIT,
                "jadwal sync limit",
            ),
        ] {
            if let Some(s) = jadwal.iter_mut().find(|s| s.name == nama) {
                if timpa {
                    s.on_event = on_event.into();
                    s.interval = interval.into();
                    if !start_time.is_empty() {
                        s.start_time = start_time.into();
                    }
                    dibuat.push(format!("{label} diperbarui"));
                }
            } else {
                let id = demo::next_demo_id("s");
                jadwal.push(SchedulerRow {
                    id,
                    name: nama.into(),
                    start_date: "".into(),
                    start_time: start_time.into(),
                    interval: interval.into(),
                    on_event: on_event.into(),
                    run_count: "0".into(),
                    next_run: "".into(),
                    comment: komentar.into(),
                    disabled: RosBool::NO,
                });
                dibuat.push(label.into());
            }
        }
    }

    crate::services::setup::result(demo_zhaamon_status(id), dibuat)
}
