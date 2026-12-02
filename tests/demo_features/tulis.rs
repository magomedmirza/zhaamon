use axum::{http::Method, Router};
use serde_json::json;

use crate::common::{call, hapus_pertama, id_of, item, ok, Ctx};

/// Profil: tambah, baca ulang (termasuk adaptasi on-login), ubah, hapus.
pub async fn profil(app: &Router, ctx: &Ctx<'_>) {
    let nama = format!("uji-{}", ctx.family);
    let dibuat = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/profiles", ctx.id),
        Some(json!({
            "name": nama,
            "rate_limit": "1M/1M",
            "shared_users": "1",
            "validity": "1h",
            "expiry": "1h",
            "comment": "uji"
        })),
    )
    .await;
    let pid = id_of(&dibuat).to_string();

    let daftar = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/hotspot/profiles", ctx.id),
        None,
    )
    .await;
    let baru = item(&daftar, &nama);
    assert_eq!(baru["has_expiry_script"], true);
    let skrip = baru["on_login"].as_str().unwrap();
    assert_eq!(
        skrip.contains(":timestamp"),
        ctx.family == "ros7",
        "on-login profil baru tidak sesuai keluarga {}",
        ctx.family
    );

    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/profiles/{pid}", ctx.id),
        Some(json!({ "rate_limit": "2M/2M" })),
    )
    .await;
    ok(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/hotspot/profiles/{pid}", ctx.id),
        None,
    )
    .await;
}

/// User hotspot: tambah, ubah, reset counter, hapus.
pub async fn pengguna(app: &Router, ctx: &Ctx<'_>) {
    let nama = format!("probe-{}", ctx.family);
    let dibuat = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/users", ctx.id),
        Some(json!({
            "name": nama,
            "password": "rahasia",
            "profile": "3jam",
            "limit_uptime": "1h",
            "limit_bytes_total": 1048576
        })),
    )
    .await;
    let uid = id_of(&dibuat).to_string();

    let daftar = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/hotspot/users", ctx.id),
        None,
    )
    .await;
    assert_eq!(item(&daftar, &nama)["limit_uptime"], "1h");

    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/users/{uid}", ctx.id),
        Some(json!({ "password": "baru", "comment": "" })),
    )
    .await;
    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/users/{uid}/reset-counters", ctx.id),
        Some(json!({})),
    )
    .await;
    ok(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/hotspot/users/{uid}", ctx.id),
        None,
    )
    .await;
}

/// Batch voucher demo.
pub async fn voucher(app: &Router, ctx: &Ctx<'_>) {
    let hasil = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/vouchers", ctx.id),
        Some(json!({
            "count": 2,
            "profile": "3jam",
            "prefix": "PR",
            "code_len": 5,
            "code_type": "kapital",
            "same_password": true
        })),
    )
    .await;
    assert_eq!(hasil["ok"], true);
    assert_eq!(hasil["count"], 2);
    assert_eq!(hasil["vouchers"].as_array().unwrap().len(), 2);
}

/// IP binding, limit bandwidth, dan pemasangan sync-limit.
pub async fn binding(app: &Router, ctx: &Ctx<'_>) {
    let (mac, address) = if ctx.family == "ros6" {
        ("AA:BB:CC:00:02:06", "10.10.20.6")
    } else {
        ("AA:BB:CC:00:02:07", "10.10.20.7")
    };
    let dibuat = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/ip-bindings", ctx.id),
        Some(json!({
            "mac": mac,
            "address": address,
            "binding_type": "regular",
            "comment": "uji",
            "limit_down": "1",
            "limit_up": "1"
        })),
    )
    .await;
    let bid = id_of(&dibuat).to_string();

    let limit = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/hotspot/ip-bindings/{bid}/limit", ctx.id),
        None,
    )
    .await;
    assert_eq!(limit["down"], "1");
    assert_eq!(limit["up"], "1");

    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/ip-bindings/{bid}/limit", ctx.id),
        Some(json!({ "limit_down": "2", "limit_up": "1" })),
    )
    .await;
    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/ip-bindings/{bid}", ctx.id),
        Some(json!({
            "mac": mac,
            "address": address,
            "binding_type": "regular",
            "comment": "uji 2"
        })),
    )
    .await;
    ok(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/hotspot/ip-bindings/{bid}/limit", ctx.id),
        None,
    )
    .await;
    ok(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/hotspot/ip-bindings/{bid}", ctx.id),
        None,
    )
    .await;

    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/hotspot/ip-bindings/limit-sync", ctx.id),
        Some(json!({})),
    )
    .await;
    let sync = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/hotspot/ip-bindings/limit-sync", ctx.id),
        None,
    )
    .await;
    assert_eq!(sync["terpasang"], true);
    ok(
        app,
        Method::POST,
        &format!(
            "/api/routers/{}/hotspot/ip-bindings/limit-sync/upgrade",
            ctx.id
        ),
        Some(json!({})),
    )
    .await;
}

/// Hapus satu host, cookie, dan sesi aktif dari data demo bersama.
pub async fn hapus_data_bersama(app: &Router, ctx: &Ctx<'_>) {
    hapus_pertama(app, ctx, "hotspot/hosts").await;
    hapus_pertama(app, ctx, "hotspot/cookies").await;
    hapus_pertama(app, ctx, "hotspot/active").await;

    let (status, _) = call(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/hotspot/cookies", ctx.id),
        None,
    )
    .await;
    assert!(status.is_success(), "hapus semua cookie: {status}");
}
