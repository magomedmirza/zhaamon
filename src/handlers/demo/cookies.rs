use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::handlers::devices::CookieRow;

fn demo_cookies_list() -> Vec<CookieRow> {
    vec![
        CookieRow {
            id: "*c1".into(),
            host: "10.10.10.21".into(),
            mac: "AA:BB:CC:00:01:21".into(),
            user: "user001".into(),
            server: "hotspot1".into(),
            ttl: "2h59m".into(),
        },
        CookieRow {
            id: "*c2".into(),
            host: "10.10.10.22".into(),
            mac: "AA:BB:CC:00:01:22".into(),
            user: "vip_keluarga".into(),
            server: "hotspot1".into(),
            ttl: "6d23h".into(),
        },
        CookieRow {
            id: "*c3".into(),
            host: "10.10.10.24".into(),
            mac: "AA:BB:CC:00:01:24".into(),
            user: "wifi_tamu".into(),
            server: "hotspot1".into(),
            ttl: "1h12m".into(),
        },
    ]
}

fn demo_cookies_cell() -> &'static Mutex<Vec<CookieRow>> {
    static CELL: OnceLock<Mutex<Vec<CookieRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_cookies_list()))
}

/// Cookie hotspot demo yang bisa dihapus selama server berjalan.
pub fn demo_cookies() -> MutexGuard<'static, Vec<CookieRow>> {
    demo_cookies_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
