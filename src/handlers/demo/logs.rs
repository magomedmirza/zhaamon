use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::handlers::devices::LogRow;

fn demo_logs_list() -> Vec<LogRow> {
    vec![
        LogRow {
            date: String::new(),
            time: "10:42:18".into(),
            topics: "hotspot,info,debug".into(),
            message: "user001 logged in from 10.10.10.21".into(),
        },
        LogRow {
            date: String::new(),
            time: "10:38:02".into(),
            topics: "hotspot,info,debug".into(),
            message: "vip_keluarga logged in from 10.10.10.22".into(),
        },
        LogRow {
            date: String::new(),
            time: "10:30:44".into(),
            topics: "hotspot,info,debug".into(),
            message: "kios_warung logged in from 10.10.10.23".into(),
        },
        LogRow {
            date: String::new(),
            time: "10:12:09".into(),
            topics: "hotspot,warning".into(),
            message: "ZhaaMon voucher expired: user_lama".into(),
        },
        LogRow {
            date: String::new(),
            time: "09:58:31".into(),
            topics: "hotspot,info".into(),
            message: "DHCP address 10.10.10.24 leased to AA:BB:CC:00:01:24".into(),
        },
    ]
}

fn demo_logs_cell() -> &'static Mutex<Vec<LogRow>> {
    static CELL: OnceLock<Mutex<Vec<LogRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_logs_list()))
}

/// Log hotspot demo (statis, hanya untuk tampilan).
pub fn demo_logs() -> MutexGuard<'static, Vec<LogRow>> {
    demo_logs_cell().lock().unwrap_or_else(|e| e.into_inner())
}
