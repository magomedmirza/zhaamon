use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo::next_demo_id,
        helpers::{created, mt_client, ok, Created, OkResponse},
    },
    state::AppState,
};

use super::{
    client::{NtpServerInput, NtpServerPatch},
    demo::demo_ntp,
};

use crate::services::ntp::{
    editable_server, read_servers, require_ntp_family, require_ntp_menu, validate_address,
    NtpServer,
};

pub async fn add_ntp_server(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<NtpServerInput>,
) -> AppResult<Json<Created>> {
    let address = validate_address(&req.address)?;
    let new_id = if crate::handlers::demo::is_demo(&id) {
        require_ntp_family(crate::handlers::demo::demo_kind(&id))?;
        let mut demo = demo_ntp(&id);
        let new_id = next_demo_id("ntp");
        demo.servers.push(NtpServer {
            id: new_id.clone(),
            address: address.into(),
            resolved_address: String::new(),
            dynamic: false,
            disabled: false,
        });
        new_id
    } else {
        let mut client = mt_client(&state, &id).await?;
        require_ntp_menu(&mut client).await?;
        client
            .add("/system/ntp/client/servers/add", &[("address", address)])
            .await?
    };
    Ok(created(new_id))
}

pub async fn update_ntp_server(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
    AppJson(req): AppJson<NtpServerPatch>,
) -> AppResult<Json<OkResponse>> {
    let address = req.address.as_deref().map(validate_address).transpose()?;
    let mut params = Vec::new();
    if let Some(address) = address {
        params.push(("address", address));
    }
    if let Some(disabled) = req.disabled {
        params.push(("disabled", disabled.as_str()));
    }
    if params.is_empty() {
        return Err(AppError::validation(
            "Tidak ada pengaturan server NTP yang diubah",
        ));
    }
    if crate::handlers::demo::is_demo(&id) {
        require_ntp_family(crate::handlers::demo::demo_kind(&id))?;
        let mut demo = demo_ntp(&id);
        let index = editable_server(&demo.servers, &sid)?;
        let server = &mut demo.servers[index];
        if let Some(address) = address {
            server.address = address.into();
            server.resolved_address.clear();
        }
        if let Some(disabled) = req.disabled {
            server.disabled = disabled.enabled();
        }
    } else {
        let mut client = mt_client(&state, &id).await?;
        require_ntp_menu(&mut client).await?;
        editable_server(&read_servers(&mut client).await?, &sid)?;
        client
            .set("/system/ntp/client/servers/set", &sid, &params)
            .await?;
    }
    Ok(ok())
}

pub async fn delete_ntp_server(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        require_ntp_family(crate::handlers::demo::demo_kind(&id))?;
        let mut demo = demo_ntp(&id);
        let index = editable_server(&demo.servers, &sid)?;
        demo.servers.remove(index);
    } else {
        let mut client = mt_client(&state, &id).await?;
        require_ntp_menu(&mut client).await?;
        editable_server(&read_servers(&mut client).await?, &sid)?;
        client
            .remove("/system/ntp/client/servers/remove", &sid)
            .await?;
    }
    Ok(ok())
}
