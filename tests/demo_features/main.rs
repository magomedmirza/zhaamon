use std::time::Duration;

use axum::http::Method;
use zhaamon_server::{routes::build_router, state::AppState};

mod baca;
mod common;
mod sistem;
mod tulis;

use common::Ctx;

#[tokio::test]
async fn semua_fitur_demo_ros6_dan_ros7() {
    let app = build_router(AppState::new(), 8788, Duration::from_secs(5));
    let daftar = common::ok(&app, Method::GET, "/api/routers", None).await;
    for id in ["demo-ros6", "demo-ros7"] {
        let ada = daftar.as_array().unwrap().iter().any(|row| row["id"] == id);
        assert!(ada, "router demo {id} tidak terdaftar");
    }

    let info = common::ok(&app, Method::GET, "/api/info", None).await;
    assert!(info["version"].is_string(), "info tanpa versi: {info}");
    let health = common::ok(&app, Method::GET, "/api/health", None).await;
    assert_eq!(health["status"], "ok", "health tidak ok: {health}");
    let template = common::ok(
        &app,
        Method::GET,
        "/api/system/voucher-expiry-template",
        None,
    )
    .await;
    assert!(
        template["source"].as_str().unwrap().contains(":timestamp"),
        "template global harus memakai sintaks ROS7"
    );

    for ctx in [
        Ctx {
            id: "demo-ros6",
            family: "ros6",
            major: "6.",
        },
        Ctx {
            id: "demo-ros7",
            family: "ros7",
            major: "7.",
        },
    ] {
        baca::dasar(&app, &ctx).await;
        tulis::profil(&app, &ctx).await;
        tulis::pengguna(&app, &ctx).await;
        tulis::voucher(&app, &ctx).await;
        tulis::binding(&app, &ctx).await;
        tulis::hapus_data_bersama(&app, &ctx).await;
        sistem::ntp(&app, &ctx).await;
        sistem::jadwal(&app, &ctx).await;
        sistem::skrip(&app, &ctx).await;
        sistem::setup(&app, &ctx).await;
        sistem::template(&app, &ctx).await;
    }
}
