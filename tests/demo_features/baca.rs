use axum::{http::Method, Router};
use serde_json::json;

use crate::common::{item, ok, Ctx};

/// Status router dan semua daftar baca harus jalan untuk kedua keluarga.
pub async fn dasar(app: &Router, ctx: &Ctx<'_>) {
    let status = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/status", ctx.id),
        Some(json!({})),
    )
    .await;
    assert_eq!(status["family"], ctx.family);
    assert!(status["version"].as_str().unwrap().starts_with(ctx.major));

    let profiles = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/hotspot/profiles", ctx.id),
        None,
    )
    .await;
    let contoh = item(&profiles, "3jam");
    let on_login = contoh["on_login"].as_str().unwrap();
    if ctx.family == "ros6" {
        assert!(
            !on_login.contains(":timestamp"),
            "on-login ROS6 masih memakai :timestamp"
        );
        assert!(
            on_login.contains("zClock"),
            "on-login ROS6 tanpa jam fallback"
        );
    } else {
        assert!(
            on_login.contains(":timestamp"),
            "on-login ROS7 tanpa :timestamp"
        );
    }

    for path in [
        "hotspot/users",
        "hotspot/active",
        "hotspot/hosts",
        "ip-pool",
        "hotspot/cookies",
        "hotspot/log",
        "hotspot/ip-bindings",
        "queues",
        "system/ntp-client",
        "system/scheduler",
        "system/scripts",
        "system/setup-zhaamon",
        "hotspot/ip-bindings/limit-sync",
        "system/voucher-expiry-template",
    ] {
        ok(
            app,
            Method::GET,
            &format!("/api/routers/{}/{}", ctx.id, path),
            None,
        )
        .await;
    }
}
