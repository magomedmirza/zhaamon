use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::{
    handlers::system::{SchedulerRow, ScriptRow},
    mikrotik::RosBool,
};

fn demo_schedulers_list() -> Vec<SchedulerRow> {
    vec![
        SchedulerRow {
            id: "*s1".into(),
            name: "Backup Harian".into(),
            start_date: "".into(),
            start_time: "02:00:00".into(),
            interval: "1d".into(),
            on_event: "/system backup save name=zhaamon".into(),
            run_count: "37".into(),
            next_run: "2026-11-11 02:00:00".into(),
            comment: "Cadangan konfigurasi harian".into(),
            disabled: RosBool::NO,
        },
        SchedulerRow {
            id: "*s2".into(),
            name: "Cek Koneksi".into(),
            start_date: "".into(),
            start_time: "00:00:00".into(),
            interval: "5m".into(),
            on_event: ":log info \"cek koneksi\"".into(),
            run_count: "412".into(),
            next_run: "2026-11-10 10:47:00".into(),
            comment: "".into(),
            disabled: RosBool::NO,
        },
    ]
}

fn demo_schedulers_cell() -> &'static Mutex<Vec<SchedulerRow>> {
    static CELL: OnceLock<Mutex<Vec<SchedulerRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_schedulers_list()))
}

/// Jadwal (scheduler) demo yang bisa dikelola selama server berjalan.
pub fn demo_schedulers() -> MutexGuard<'static, Vec<SchedulerRow>> {
    demo_schedulers_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn demo_scripts_list() -> Vec<ScriptRow> {
    vec![
        ScriptRow {
            id: "*sc1".into(),
            name: "backup-harian".into(),
            source: "/system backup save name=zhaamon".into(),
            policy: "read,write,policy,test".into(),
            owner: "admin".into(),
            run_count: "37".into(),
            last_started: "2026-11-10 02:00:01".into(),
            disabled: RosBool::NO,
        },
        ScriptRow {
            id: "*sc2".into(),
            name: "cek-koneksi".into(),
            source: ":log info \"cek koneksi\"".into(),
            policy: "read,write,policy,test".into(),
            owner: "admin".into(),
            run_count: "412".into(),
            last_started: "2026-11-10 10:45:00".into(),
            disabled: RosBool::NO,
        },
    ]
}

fn demo_scripts_cell() -> &'static Mutex<Vec<ScriptRow>> {
    static CELL: OnceLock<Mutex<Vec<ScriptRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_scripts_list()))
}

/// Script demo yang bisa dikelola/dijalankan selama server berjalan.
pub fn demo_scripts() -> MutexGuard<'static, Vec<ScriptRow>> {
    demo_scripts_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
