use axum::extract::{Path, State};
use axum::Json;

use crate::{
    error::{AppJson, AppResult},
    handlers::{
        helpers::mt_client,
        system::{status_zhaamon, ZhaaMonSetupReq, SKEMA_CLEANUP, SKEMA_KADALUARSA},
    },
    services::routers::detect_router_family,
    state::AppState,
};

use super::super::templates::voucher_source;

use super::{demo::demo_setup_zhaamon, types::ZhaaMonSetupHasil};

pub async fn setup_zhaamon(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<ZhaaMonSetupReq>,
) -> AppResult<Json<ZhaaMonSetupHasil>> {
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(demo_setup_zhaamon(&id, req.timpa)));
    }
    let awal = status_zhaamon(State(state.clone()), Path(id.clone()))
        .await?
        .0;

    let mut client = mt_client(&state, &id).await?;

    let family = detect_router_family(&mut client).await?;
    let expiry_source = voucher_source(SKEMA_KADALUARSA, &family);
    let cleanup_source = voucher_source(SKEMA_CLEANUP, &family);

    let dibuat = crate::services::setup::install(
        &mut client,
        &awal,
        req.timpa,
        &expiry_source,
        &cleanup_source,
    )
    .await?;
    drop(client);
    let akhir = status_zhaamon(State(state), Path(id)).await?.0;
    Ok(Json(crate::services::setup::result(akhir, dibuat)))
}
