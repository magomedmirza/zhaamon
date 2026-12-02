use std::sync::{Mutex, MutexGuard, OnceLock};

use axum::{extract::Path, Json};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::{demo::demo_users, users::UserRow},
    services::profiles::adapt_on_login,
};

pub async fn demo_hotspot_users(Path(_id): Path<String>) -> AppResult<Json<Vec<UserRow>>> {
    let list = demo_users();
    Ok(Json(list.clone()))
}

#[derive(Serialize, Clone)]
pub struct DemoProfileRow {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub rate_limit: String,
    pub shared_users: String,
    pub validity: String,
    pub expiry: String,
    pub idle_timeout: String,
    pub session_timeout: String,
    pub on_login: String,
    pub address_pool: String,
    pub parent_queue: String,
    pub price: String,
    pub expired_mode: Option<String>,
    pub limit_bytes_total: Option<u64>,
    pub limit_bytes_down: Option<u64>,
    pub limit_bytes_up: Option<u64>,
}

fn demo_profiles_list() -> Vec<DemoProfileRow> {
    vec![
        DemoProfileRow {
            id: "*1".into(),
            name: "3jam".into(),
            comment: "".into(),
            rate_limit: "1M/1M".into(),
            shared_users: "1".into(),
            validity: "3h".into(),
            expiry: "".into(),
            idle_timeout: "none".into(),
            session_timeout: "3h".into(),
            on_login: ":local now [:timestamp]; :local u [/ip hotspot user find where name=$user]; :if ([:len $u] > 0) do={ :if ([/ip hotspot user get $u comment] = \"\") do={ /ip hotspot user set $u comment=(\"ZHAAEXP=\" . [:tostr ($now + 10800)]) } }".into(),
            address_pool: "hs-pool".into(),
            parent_queue: "".into(),
            price: "5000".into(),
            expired_mode: None,
            limit_bytes_total: None,
            limit_bytes_down: None,
            limit_bytes_up: None,
        },
        DemoProfileRow {
            id: "*2".into(),
            name: "6jam".into(),
            comment: "".into(),
            rate_limit: "2M/2M".into(),
            shared_users: "1".into(),
            validity: "6h".into(),
            expiry: "".into(),
            idle_timeout: "none".into(),
            session_timeout: "6h".into(),
            on_login: "".into(),
            address_pool: "hs-pool".into(),
            parent_queue: "".into(),
            price: "8000".into(),
            expired_mode: None,
            limit_bytes_total: None,
            limit_bytes_down: None,
            limit_bytes_up: None,
        },
        DemoProfileRow {
            id: "*3".into(),
            name: "1hari".into(),
            comment: "".into(),
            rate_limit: "3M/3M".into(),
            shared_users: "1".into(),
            validity: "1d".into(),
            expiry: "".into(),
            idle_timeout: "none".into(),
            session_timeout: "1d".into(),
            on_login: "".into(),
            address_pool: "hs-pool".into(),
            parent_queue: "".into(),
            price: "15000".into(),
            expired_mode: None,
            limit_bytes_total: None,
            limit_bytes_down: None,
            limit_bytes_up: None,
        },
        DemoProfileRow {
            id: "*4".into(),
            name: "vip".into(),
            comment: "VIP".into(),
            rate_limit: "5M/5M".into(),
            shared_users: "2".into(),
            validity: "30d".into(),
            expiry: "".into(),
            idle_timeout: "none".into(),
            session_timeout: "30d".into(),
            on_login: "".into(),
            address_pool: "hs-pool".into(),
            parent_queue: "".into(),
            price: "100000".into(),
            expired_mode: None,
            limit_bytes_total: None,
            limit_bytes_down: None,
            limit_bytes_up: None,
        },
    ]
}

fn demo_profiles_cell() -> &'static Mutex<Vec<DemoProfileRow>> {
    static CELL: OnceLock<Mutex<Vec<DemoProfileRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_profiles_list()))
}

/// Profil hotspot demo yang bisa ditambah/diubah/dihapus selama server
/// berjalan. Perubahan tidak disimpan ke disk.
pub fn demo_profiles() -> MutexGuard<'static, Vec<DemoProfileRow>> {
    demo_profiles_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

pub async fn demo_hotspot_profiles(Path(id): Path<String>) -> AppResult<Json<Vec<DemoProfileRow>>> {
    let family = crate::handlers::demo::demo_kind(&id);
    let mut rows = demo_profiles().clone();
    for row in &mut rows {
        row.on_login = adapt_on_login(&row.on_login, family);
    }
    Ok(Json(rows))
}
