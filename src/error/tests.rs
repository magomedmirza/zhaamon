use axum::http::StatusCode;

use super::AppError;
use crate::mikrotik::MtError;

#[test]
fn peta_status_paling_penting() {
    assert_eq!(AppError::not_found("x").status(), StatusCode::NOT_FOUND);
    assert_eq!(
        AppError::validation("x").status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(AppError::conflict("x").status(), StatusCode::CONFLICT);
    assert_eq!(
        AppError::from(MtError::Auth("x".into())).status(),
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(
        AppError::router_timeout("x").status(),
        StatusCode::GATEWAY_TIMEOUT
    );
    assert_eq!(
        AppError::internal("x").status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

#[test]
fn timeout_router_jadi_504_bukan_500() {
    let e = AppError::from(MtError::Timeout);
    assert_eq!(e.status(), StatusCode::GATEWAY_TIMEOUT);
    assert!(e.hint().is_some(), "hint timeout harus ikut");
}

#[test]
fn koneksi_gagal_jadi_502() {
    let e = AppError::from(MtError::Protocol("kode aneh".into()));
    assert_eq!(e.status(), StatusCode::BAD_GATEWAY);
}

#[test]
fn trap_router_jadi_422() {
    let e = AppError::from(MtError::Trap("no such item".into()));
    assert_eq!(e.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(e.message().contains("no such item"));
}

#[test]
fn trap_login_jadi_502() {
    let e = AppError::from(MtError::Trap("cannot log in".into()));
    assert_eq!(e.status(), StatusCode::BAD_GATEWAY);
    assert!(e.hint().is_some());
}

#[test]
fn io_lokal_jadi_500_bukan_502() {
    let e = AppError::from(std::io::Error::other("disk penuh"));
    assert_eq!(e.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn with_context_menjaga_status_dan_hint() {
    let e = AppError::from(MtError::Timeout).with_context("gagal baca status");
    assert_eq!(e.status(), StatusCode::GATEWAY_TIMEOUT);
    assert!(e.hint().is_some());
    assert!(e.message().starts_with("gagal baca status"));
}

#[test]
fn error_penyimpanan_dipetakan_ke_status_tepat() {
    use crate::store::StoreError as S;
    assert_eq!(
        AppError::from(S::Validation("nama wajib".into())).status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        AppError::from(S::Conflict("host kembar".into())).status(),
        StatusCode::CONFLICT
    );
    assert_eq!(
        AppError::from(S::NotFound("router x".into())).status(),
        StatusCode::NOT_FOUND
    );
    let rusak = S::Corrupt {
        path: "/data/routers.json".into(),
        moved_to: "/data/routers.json.corrupt-1".into(),
        reason: "expected value".into(),
    };
    let e = AppError::from(rusak);
    assert_eq!(e.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(e.message().contains("corrupt-1"), "pesan: {}", e.message());
}

#[test]
fn hanya_masalah_sesaat_yang_diulang() {
    assert!(AppError::from(MtError::Timeout).is_retryable());
    assert!(!AppError::from(MtError::Auth("salah".into())).is_retryable());
    assert!(!AppError::from(MtError::Trap("no such item".into())).is_retryable());
    assert!(!AppError::from(MtError::Protocol("x".into())).is_retryable());
    assert!(!AppError::validation("x").is_retryable());
}

#[test]
fn i18n_key_default_mengikuti_kode_lama() {
    assert_eq!(AppError::not_found("x").i18n_key(), "error.not_found");
    assert_eq!(AppError::validation("x").i18n_key(), "error.validation");
    assert_eq!(AppError::conflict("x").i18n_key(), "error.conflict");
    assert_eq!(
        AppError::from(MtError::Auth("x".into())).i18n_key(),
        "error.router_unavailable"
    );
    assert_eq!(
        AppError::router_timeout("x").i18n_key(),
        "error.router_timeout"
    );
    assert_eq!(AppError::internal("x").i18n_key(), "error.internal");
    assert_eq!(
        AppError::validation("x").i18n_params(),
        serde_json::json!({})
    );
}

#[test]
fn i18n_params_dari_tag_tanpa_mengubah_field_lama() {
    let e = AppError::validation("x")
        .with_i18n("binding.multiple_queues", serde_json::json!({ "count": 2 }));
    assert_eq!(e.i18n_key(), "binding.multiple_queues");
    assert_eq!(e.i18n_params()["count"].as_u64(), Some(2));
    assert_eq!(e.code(), "validation");
    assert_eq!(e.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e.message(), "x");
}

#[test]
fn with_context_tetap_menjaga_tag() {
    let e = AppError::router_timeout("x")
        .with_i18n("router.timeout_custom", serde_json::json!({ "id": 3 }))
        .with_context("gagal baca");
    assert_eq!(e.i18n_key(), "router.timeout_custom");
    assert_eq!(e.i18n_params()["id"].as_u64(), Some(3));
    assert_eq!(e.status(), StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(e.code(), "router_timeout");
    assert!(e.message().starts_with("gagal baca"));
    assert!(e.is_retryable());
    assert!(e.hint().is_none());
}

#[tokio::test]
async fn body_response_memiliki_i18n_dan_field_lama() {
    use axum::body::to_bytes;
    use axum::response::IntoResponse;

    let e = AppError::from(MtError::Timeout)
        .with_i18n("router.timeout_custom", serde_json::json!({ "id": 7 }));
    let pesan = e.message().to_string();
    let kode = e.code();
    let response = e.into_response();
    assert_eq!(response.status(), StatusCode::GATEWAY_TIMEOUT);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["error"].as_str(), Some(pesan.as_str()));
    assert_eq!(body["code"].as_str(), Some(kode));
    assert!(body["hint"].is_string());
    assert_eq!(body["i18n"]["key"].as_str(), Some("router.timeout_custom"));
    assert_eq!(body["i18n"]["params"]["id"].as_u64(), Some(7));
}
