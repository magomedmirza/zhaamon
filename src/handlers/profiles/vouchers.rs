use crate::{
    config::RequestDeadline,
    error::{AppError, AppJson, AppResult},
    handlers::helpers::mt_client,
    services::vouchers,
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Extension, Json,
};
use tokio::time::timeout_at;
pub use vouchers::{
    default_code_len, default_code_type, default_prefix, default_same_password, random_code,
    Voucher, VoucherBatch, VoucherFailure, VoucherReq,
};

pub async fn create_vouchers(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Extension(RequestDeadline(deadline)): Extension<RequestDeadline>,
    AppJson(req): AppJson<VoucherReq>,
) -> AppResult<Json<VoucherBatch>> {
    vouchers::validate_count(&req)?;
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(vouchers::demo(req)?));
    }
    let mut client = timeout_at(deadline, mt_client(&state, &id))
        .await
        .map_err(|_| AppError::router_timeout("Batas waktu pembuatan batch voucher tercapai"))??;
    Ok(Json(
        vouchers::batch(&state, &id, req, &mut client, deadline).await?,
    ))
}
