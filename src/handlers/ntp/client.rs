use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use crate::{
    error::{AppJson, AppResult},
    handlers::helpers::{mt_client, mt_read_session, ok, OkResponse},
    mikrotik::RosBool,
    state::AppState,
};

use super::demo::demo_ntp;
pub use crate::services::ntp::NtpClientReq;
use crate::services::ntp::{read_client, update_client, NtpClient};

#[derive(Deserialize)]
pub struct NtpServerInput {
    pub(super) address: String,
}

#[derive(Deserialize)]
pub struct NtpServerPatch {
    pub(super) address: Option<String>,
    pub(super) disabled: Option<RosBool>,
}

pub async fn get_ntp_client(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<NtpClient>> {
    if crate::handlers::demo::is_demo(&id) {
        let ros6 = crate::handlers::demo::demo_kind(&id) == "ros6";
        let demo = demo_ntp(&id);
        return Ok(Json(NtpClient {
            status: demo.status(ros6),
            servers: if ros6 {
                Vec::new()
            } else {
                demo.servers.clone()
            },
            sntp: ros6.then(|| demo.sntp()),
        }));
    }
    let ntp = mt_read_session(&state, &id, |mut client| async move {
        read_client(&mut client).await
    })
    .await?;
    Ok(Json(ntp))
}

pub async fn update_ntp_client(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<NtpClientReq>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        let family = crate::handlers::demo::demo_kind(&id);
        req.params(family)?;
        let mut demo = demo_ntp(&id);
        if let Some(enabled) = req.enabled {
            demo.enabled = enabled.enabled();
        }
        if let Some(value) = &req.primary_ntp {
            demo.primary_ntp = value.trim().to_string();
        }
        if let Some(value) = &req.secondary_ntp {
            demo.secondary_ntp = value.trim().to_string();
        }
        if let Some(value) = &req.server_dns_names {
            demo.server_dns_names = value.trim().to_string();
        }
    } else {
        let mut client = mt_client(&state, &id).await?;
        update_client(&mut client, &req).await?;
    }
    Ok(ok())
}
