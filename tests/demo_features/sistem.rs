use axum::{http::Method, Router};
use serde_json::json;

use crate::common::{call, id_of, item, ok, Ctx};

/// NTP: ROS6 memakai SNTP Client, ROS7 memakai daftar server.
pub async fn ntp(app: &Router, ctx: &Ctx<'_>) {
    ok(
        app,
        Method::PUT,
        &format!("/api/routers/{}/system/ntp-client", ctx.id),
        Some(json!({ "enabled": true })),
    )
    .await;

    if ctx.family == "ros6" {
        ok(
            app,
            Method::PUT,
            &format!("/api/routers/{}/system/ntp-client", ctx.id),
            Some(json!({ "primary_ntp": "192.0.2.10" })),
        )
        .await;
        let (status, body) = call(
            app,
            Method::POST,
            &format!("/api/routers/{}/system/ntp-client/servers", ctx.id),
            Some(json!({ "address": "time.example" })),
        )
        .await;
        assert!(
            status.is_client_error(),
            "ROS6 seharusnya menolak daftar server NTP, dapat {status} {body}"
        );
    } else {
        let (status, _) = call(
            app,
            Method::PUT,
            &format!("/api/routers/{}/system/ntp-client", ctx.id),
            Some(json!({ "primary_ntp": "192.0.2.10" })),
        )
        .await;
        assert!(
            status.is_client_error(),
            "ROS7 seharusnya menolak field SNTP, dapat {status}"
        );
        let server = ok(
            app,
            Method::POST,
            &format!("/api/routers/{}/system/ntp-client/servers", ctx.id),
            Some(json!({ "address": "time.example" })),
        )
        .await;
        let sid = id_of(&server).to_string();
        ok(
            app,
            Method::PUT,
            &format!("/api/routers/{}/system/ntp-client/servers/{sid}", ctx.id),
            Some(json!({ "address": "time2.example" })),
        )
        .await;
        ok(
            app,
            Method::DELETE,
            &format!("/api/routers/{}/system/ntp-client/servers/{sid}", ctx.id),
            None,
        )
        .await;
    }
}

/// Jadwal: format tanggal berbeda antara ROS6 dan ROS7.
pub async fn jadwal(app: &Router, ctx: &Ctx<'_>) {
    let nama = format!("jadwal-{}", ctx.family);
    let dibuat = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/system/scheduler", ctx.id),
        Some(json!({
            "name": nama,
            "on_event": ":log info \"uji\"",
            "interval": "1d",
            "start_date": "2026-12-31",
            "start_time": "01:02:03",
            "comment": "uji"
        })),
    )
    .await;
    let sid = id_of(&dibuat).to_string();

    let daftar = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/system/scheduler", ctx.id),
        None,
    )
    .await;
    let tanggal = if ctx.family == "ros6" {
        "dec/31/2026"
    } else {
        "2026-12-31"
    };
    assert_eq!(item(&daftar, &nama)["start_date"], tanggal);

    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/system/scheduler/{sid}", ctx.id),
        Some(json!({ "interval": "2d", "start_date": "2027-01-01" })),
    )
    .await;
    let daftar = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/system/scheduler", ctx.id),
        None,
    )
    .await;
    let tanggal = if ctx.family == "ros6" {
        "jan/01/2027"
    } else {
        "2027-01-01"
    };
    assert_eq!(item(&daftar, &nama)["start_date"], tanggal);

    ok(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/system/scheduler/{sid}", ctx.id),
        None,
    )
    .await;
}

/// Script: tambah, jalankan, ubah, hapus.
pub async fn skrip(app: &Router, ctx: &Ctx<'_>) {
    let nama = format!("skrip-{}", ctx.family);
    let dibuat = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/system/scripts", ctx.id),
        Some(json!({
            "name": nama,
            "source": ":log info \"uji\"",
            "policy": "read,write,policy,test"
        })),
    )
    .await;
    let sid = id_of(&dibuat).to_string();
    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/system/scripts/{sid}/run", ctx.id),
        Some(json!({})),
    )
    .await;
    ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/system/scripts/{sid}", ctx.id),
        Some(json!({ "source": ":log info \"uji 2\"" })),
    )
    .await;
    ok(
        app,
        Method::DELETE,
        &format!("/api/routers/{}/system/scripts/{sid}", ctx.id),
        None,
    )
    .await;
}

fn cek_sumber(source: &str, family: &str) {
    assert_eq!(
        source.contains(":timestamp"),
        family == "ros7",
        "sumber script {family} salah soal :timestamp"
    );
    assert_eq!(
        source.contains("last-update-from"),
        family == "ros6",
        "sumber script {family} salah soal last-update-from"
    );
}

/// Setup ZhaaMon memasang script dan jadwal sesuai keluarga.
pub async fn setup(app: &Router, ctx: &Ctx<'_>) {
    let hasil = ok(
        app,
        Method::POST,
        &format!("/api/routers/{}/system/setup-zhaamon", ctx.id),
        Some(json!({ "timpa": true })),
    )
    .await;
    assert_eq!(hasil["ok"], true);

    let scripts = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/system/scripts", ctx.id),
        None,
    )
    .await;
    for nama in ["ZhaaMon-Voucher-Expiry", "ZhaaMon-Cleanup-Disabled"] {
        let source = item(&scripts, nama)["source"].as_str().unwrap();
        cek_sumber(source, ctx.family);
    }

    let jadwal = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/system/scheduler", ctx.id),
        None,
    )
    .await;
    for nama in [
        "ZhaaMon-Voucher-Expiry",
        "ZhaaMon-Cleanup-Disabled",
        "ZhaaMon-Auto-Reboot",
        "ZhaaMon-Binding-Limit-Sync",
    ] {
        item(&jadwal, nama);
    }

    let status = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/system/setup-zhaamon", ctx.id),
        None,
    )
    .await;
    assert!(status.is_object(), "status setup bukan objek: {status}");
}

/// Endpoint template memakai aturan keluarga yang sama.
pub async fn template(app: &Router, ctx: &Ctx<'_>) {
    let hasil = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/system/voucher-expiry-template", ctx.id),
        None,
    )
    .await;
    let source = hasil["source"].as_str().unwrap();
    cek_sumber(source, ctx.family);
}
