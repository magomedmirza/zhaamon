//! Kontrak API: field lama tidak berubah dan `i18n` hadir sebagai tambahan.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zhaamon_server::error::AppError;
use zhaamon_server::mikrotik::{MtError, RouterStatus};

async fn invalid() -> Result<Json<Value>, AppError> {
    Err(AppError::validation("jumlah voucher harus 1-40")
        .with_i18n("voucher.partial", json!({ "ok": 2, "fail": 1 })))
}

async fn missing() -> Result<Json<Value>, AppError> {
    Err(AppError::not_found("router tidak ditemukan"))
}

async fn timeout() -> Result<Json<Value>, AppError> {
    Err(AppError::from(MtError::Timeout).with_i18n("error.router_timeout", json!({})))
}

fn status_payload() -> RouterStatus {
    RouterStatus {
        uptime: "1d2h".into(),
        version: "7.15".into(),
        family: "ros7".into(),
        major: Some(7),
        cpu_load: "5%".into(),
        cpu: "ARM64".into(),
        cpu_count: "4".into(),
        cpu_frequency: "1400".into(),
        architecture_name: "arm64".into(),
        platform: "MikroTik".into(),
        free_memory: "100MiB".into(),
        total_memory: "512MiB".into(),
        board_name: "RB5009".into(),
        model: "RB5009UG+S+IN".into(),
        date: "2026-11-30".into(),
        time: "03:00:00".into(),
        hotspot_active: 1,
        hotspot_users: 2,
        partial: true,
        warnings: vec!["jam router: timeout".into()],
        warnings_i18n: vec![json!({
            "key": "status.warning.clock",
            "params": { "detail": "timeout" }
        })],
    }
}

async fn status_partial() -> Result<Json<RouterStatus>, AppError> {
    Ok(Json(status_payload()))
}

async fn status_bersih() -> Result<Json<RouterStatus>, AppError> {
    let mut status = status_payload();
    status.partial = false;
    status.warnings.clear();
    status.warnings_i18n.clear();
    Ok(Json(status))
}

async fn body_of(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

async fn get_body(path: &str) -> (StatusCode, Value) {
    let app = Router::new()
        .route("/invalid", get(invalid))
        .route("/missing", get(missing))
        .route("/timeout", get(timeout))
        .route("/status-partial", get(status_partial))
        .route("/status-bersih", get(status_bersih));
    let response = app
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    (status, body_of(response).await)
}

#[tokio::test]
async fn validation_tag_menjaga_field_lama_dan_i18n() {
    let (status, body) = get_body("/invalid").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"].as_str(), Some("jumlah voucher harus 1-40"));
    assert_eq!(body["code"].as_str(), Some("validation"));
    assert!(body.get("hint").is_none());
    assert_eq!(body["i18n"]["key"].as_str(), Some("voucher.partial"));
    assert_eq!(body["i18n"]["params"]["ok"].as_u64(), Some(2));
    assert_eq!(body["i18n"]["params"]["fail"].as_u64(), Some(1));
}

#[tokio::test]
async fn error_tanpa_tag_memakai_kunci_default() {
    let (status, body) = get_body("/missing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"].as_str(), Some("router tidak ditemukan"));
    assert_eq!(body["code"].as_str(), Some("not_found"));
    assert_eq!(body["i18n"]["key"].as_str(), Some("error.not_found"));
    assert_eq!(body["i18n"]["params"], json!({}));
}

#[tokio::test]
async fn hint_lama_ikut_walaupun_sudah_ada_i18n() {
    let (status, body) = get_body("/timeout").await;
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(body["code"].as_str(), Some("router_timeout"));
    assert!(body["hint"].is_string());
    assert_eq!(body["i18n"]["key"].as_str(), Some("error.router_timeout"));
    assert_eq!(body["i18n"]["params"], json!({}));
}

#[tokio::test]
async fn payload_sukses_menjaga_field_lama_dan_metadata_paralel() {
    let (status, body) = get_body("/status-partial").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["uptime"].as_str(), Some("1d2h"));
    assert_eq!(body["partial"], true);
    assert_eq!(body["warnings"][0].as_str(), Some("jam router: timeout"));
    assert_eq!(
        body["warnings_i18n"][0]["key"].as_str(),
        Some("status.warning.clock")
    );
    assert_eq!(
        body["warnings_i18n"][0]["params"]["detail"].as_str(),
        Some("timeout")
    );
    assert_eq!(body["warnings"].as_array().unwrap().len(), 1);
    assert_eq!(body["warnings_i18n"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn metadata_paralel_tidak_dikirim_bila_kosong() {
    let (_, body) = get_body("/status-bersih").await;
    assert!(body.get("warnings").is_none());
    assert!(body.get("warnings_i18n").is_none());
}
