use std::time::Duration;

use axum::{
    body::{to_bytes, Body},
    http::{Method, Request},
    Router,
};
use serde_json::{json, Value};
use tower::ServiceExt;
use zhaamon_server::{routes::build_router, state::AppState};

async fn request(app: &Router, method: Method, path: &str, body: Option<Value>) -> Value {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "localhost:8788")
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |v| Body::from(v.to_string())))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert!(res.status().is_success(), "{path}: {}", res.status());
    serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap()
}

#[tokio::test]
async fn setup_memakai_status_ntp_router_demo_yang_dipilih() {
    let app = build_router(AppState::new(), 8788, Duration::from_secs(5));
    let ntp6 = "/api/routers/demo-ros6/system/ntp-client";
    let ntp7 = "/api/routers/demo-ros7/system/ntp-client";
    let setup6 = "/api/routers/demo-ros6/system/setup-zhaamon";
    let awal7 = request(&app, Method::GET, ntp7, None).await;
    request(&app, Method::PUT, ntp6, Some(json!({"enabled": false}))).await;
    assert_eq!(
        request(&app, Method::GET, ntp6, None).await["status"],
        "stopped"
    );
    assert_eq!(request(&app, Method::GET, ntp7, None).await, awal7);

    let kosong =
        json!({"enabled": true, "primary_ntp": "", "secondary_ntp": "", "server_dns_names": ""});
    request(&app, Method::PUT, ntp6, Some(kosong)).await;
    assert_eq!(
        request(&app, Method::GET, ntp6, None).await["status"],
        "waiting"
    );
    let setup = request(&app, Method::GET, setup6, None).await;
    assert_eq!(setup["ntp_status"], "waiting");
    assert_eq!(setup["ntp_siap"], false);
    let hasil = request(&app, Method::POST, setup6, Some(json!({}))).await;
    assert_eq!(hasil["status"]["ntp_siap"], false);
    assert_eq!(hasil["status"]["ntp_status"], "waiting");
    assert!(hasil["catatan_i18n"]
        .as_array()
        .unwrap()
        .iter()
        .any(|note| note["key"] == "setup.note.ntp_unsynced"));

    request(
        &app,
        Method::PUT,
        ntp6,
        Some(json!({"primary_ntp": "192.0.2.1"})),
    )
    .await;
    let siap = request(&app, Method::GET, setup6, None).await;
    assert_eq!(siap["ntp_status"], "synchronized");
    assert_eq!(siap["ntp_siap"], true);
}

#[tokio::test]
async fn template_voucher_sesuai_versi_router_demo() {
    let app = build_router(AppState::new(), 8788, Duration::from_secs(5));
    let template = "/system/voucher-expiry-template";
    let legacy = request(&app, Method::GET, &format!("/api{template}"), None).await;
    let ros7 = request(
        &app,
        Method::GET,
        &format!("/api/routers/demo-ros7{template}"),
        None,
    )
    .await;
    let ros6 = request(
        &app,
        Method::GET,
        &format!("/api/routers/demo-ros6{template}"),
        None,
    )
    .await;
    assert_eq!(ros7, legacy);
    assert!(ros7["source"].as_str().unwrap().contains(":timestamp"));
    let source = ros6["source"].as_str().unwrap();
    assert!(source.contains("get last-update-from"));
    assert!(!source.contains(":timestamp"));
}
