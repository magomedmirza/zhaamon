use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::{
    handlers::users::{ActiveRow, UserRow},
    mikrotik::RosBool,
};

fn demo_users_list() -> Vec<UserRow> {
    vec![
        UserRow {
            id: "*1".into(),
            name: "user001".into(),
            password: "abc123".into(),
            profile: "3jam".into(),
            server: "hotspot1".to_string(),
            uptime: "0s".into(),
            disabled: RosBool::NO,
            comment: "ZHAAEXP=2968w1d10:00:00".into(),
            limit_uptime: "3h".into(),
            limit_bytes_total: Some(1073741824),
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(123456789),
            bytes_out: Some(45678912),
        },
        UserRow {
            id: "*2".into(),
            name: "user002".into(),
            password: "pass456".into(),
            profile: "1hari".into(),
            server: "hotspot1".to_string(),
            uptime: "2h15m".into(),
            disabled: RosBool::NO,
            comment: "".into(),
            limit_uptime: "1d".into(),
            limit_bytes_total: Some(2147483648),
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(524288000),
            bytes_out: Some(134217728),
        },
        UserRow {
            id: "*3".into(),
            name: "vip_keluarga".into(),
            password: "vip888".into(),
            profile: "vip".into(),
            server: "hotspot1".to_string(),
            uptime: "0s".into(),
            disabled: RosBool::NO,
            comment: "ZHAAEXP=2974w0d23:59:59".into(),
            limit_uptime: "7d".into(),
            limit_bytes_total: Some(5368709120),
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(0),
            bytes_out: Some(0),
        },
        UserRow {
            id: "*4".into(),
            name: "wifi_tamu".into(),
            password: "tamu123".into(),
            profile: "3jam".into(),
            server: "hotspot1".to_string(),
            uptime: "0s".into(),
            disabled: RosBool::YES,
            comment: "".into(),
            limit_uptime: "3h".into(),
            limit_bytes_total: Some(524288000),
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(0),
            bytes_out: Some(0),
        },
        UserRow {
            id: "*5".into(),
            name: "siswi_rahma".into(),
            password: "rahma456".into(),
            profile: "6jam".into(),
            server: "hotspot1".to_string(),
            uptime: "1h02m".into(),
            disabled: RosBool::NO,
            comment: "ZHAAEXP=2965w3d00:00:00".into(),
            limit_uptime: "6h".into(),
            limit_bytes_total: Some(1610612736),
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(256000000),
            bytes_out: Some(89000000),
        },
        UserRow {
            id: "*6".into(),
            name: "pelanggan_baru".into(),
            password: "baru789".into(),
            profile: "1hari".into(),
            server: "hotspot1".to_string(),
            uptime: "0s".into(),
            disabled: RosBool::NO,
            comment: "".into(),
            limit_uptime: "1d".into(),
            limit_bytes_total: Some(2147483648),
            limit_bytes_down: Some(1073741824),
            limit_bytes_up: Some(536870912),
            bytes_in: Some(0),
            bytes_out: Some(0),
        },
        UserRow {
            id: "*7".into(),
            name: "user_lama".into(),
            password: "lama321".into(),
            profile: "6jam".into(),
            server: "hotspot1".to_string(),
            uptime: "0s".into(),
            disabled: RosBool::YES,
            comment: "".into(),
            limit_uptime: "6h".into(),
            limit_bytes_total: None,
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(0),
            bytes_out: Some(0),
        },
        UserRow {
            id: "*8".into(),
            name: "kios_warung".into(),
            password: "warung111".into(),
            profile: "vip".into(),
            server: "hotspot1".to_string(),
            uptime: "5h23m".into(),
            disabled: RosBool::NO,
            comment: "ZHAAEXP=2974w0d23:59:59".into(),
            limit_uptime: "30d".into(),
            limit_bytes_total: Some(10737418240),
            limit_bytes_down: None,
            limit_bytes_up: None,
            bytes_in: Some(2147483648),
            bytes_out: Some(536870912),
        },
    ]
}

fn demo_users_cell() -> &'static Mutex<Vec<UserRow>> {
    static CELL: OnceLock<Mutex<Vec<UserRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_users_list()))
}

/// User demo yang bisa diubah selama server berjalan. Perubahan tidak
/// disimpan ke disk dan kembali ke data awal saat server dimulai ulang.
pub fn demo_users() -> MutexGuard<'static, Vec<UserRow>> {
    demo_users_cell().lock().unwrap_or_else(|e| e.into_inner())
}

fn demo_active_list() -> Vec<ActiveRow> {
    vec![
        ActiveRow {
            id: "*a1".into(),
            user: "user001".into(),
            ip: "10.10.10.21".into(),
            mac: "AA:BB:CC:00:01:21".into(),
            uptime: "1h12m".into(),
            uptime_out: "".into(),
            mac_active: "yes".into(),
        },
        ActiveRow {
            id: "*a2".into(),
            user: "vip_keluarga".into(),
            ip: "10.10.10.22".into(),
            mac: "AA:BB:CC:00:01:22".into(),
            uptime: "3h05m".into(),
            uptime_out: "".into(),
            mac_active: "yes".into(),
        },
        ActiveRow {
            id: "*a3".into(),
            user: "kios_warung".into(),
            ip: "10.10.10.23".into(),
            mac: "AA:BB:CC:00:01:23".into(),
            uptime: "12m".into(),
            uptime_out: "".into(),
            mac_active: "yes".into(),
        },
    ]
}

fn demo_active_cell() -> &'static Mutex<Vec<ActiveRow>> {
    static CELL: OnceLock<Mutex<Vec<ActiveRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_active_list()))
}

/// Sesi hotspot demo yang bisa diputus selama server berjalan.
pub fn demo_active() -> MutexGuard<'static, Vec<ActiveRow>> {
    demo_active_cell().lock().unwrap_or_else(|e| e.into_inner())
}
