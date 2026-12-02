use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{
            created, mt_add, mt_client, mt_delete, mt_list, mt_set, ok, Created, OkResponse,
        },
    },
    mikrotik::{FromRecord, Record, RosBool},
    state::AppState,
};

// -- Script -------------------------------------------------------------------

/// Satu script RouterOS (`/system/script`).
#[derive(Debug, Serialize, Clone)]
pub struct ScriptRow {
    pub id: String,
    pub name: String,
    pub source: String,
    pub policy: String,
    pub owner: String,
    pub run_count: String,
    pub last_started: String,
    pub disabled: RosBool,
}

impl FromRecord for ScriptRow {
    fn from_record(r: &Record) -> Self {
        ScriptRow {
            id: r.id().to_string(),
            name: r.get_or("name", "-").to_string(),
            source: r.get_or("source", "").to_string(),
            policy: r.get_or("policy", "").to_string(),
            owner: r.get_or("owner", "").to_string(),
            run_count: r.get_or("run-count", "0").to_string(),
            last_started: r.get_or("last-started", "").to_string(),
            disabled: r.get_ros_bool_or("disabled", RosBool::NO),
        }
    }
}

pub async fn list_scripts(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<ScriptRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(demo::demo_scripts().clone()));
    }
    mt_list(&state, &id, "/system/script/print").await
}

/// Policy bila tidak dikirim - sama dengan script ZhaaMon-Voucher-Expiry.
pub fn default_policy() -> &'static str {
    "read,write,policy,test"
}

/// Isi permintaan tambah/ubah script. Field kosong tidak dikirim.
#[derive(Debug, Default, Deserialize)]
pub struct ScriptReq {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default)]
    pub disabled: Option<RosBool>,
}

pub(super) fn script_params(req: &ScriptReq) -> Vec<(String, String)> {
    let mut p = Vec::new();
    for (k, v) in [
        ("name", &req.name),
        ("source", &req.source),
        ("policy", &req.policy),
    ] {
        if let Some(v) = v {
            // `source` boleh berisi baris kosong di tengah - jangan trim isi,
            // cukup pastikan tidak kosong sama sekali.
            if !v.trim().is_empty() {
                p.push((k.to_string(), v.clone()));
            }
        }
    }
    if let Some(d) = req.disabled {
        p.push(("disabled".to_string(), d.as_str().to_string()));
    }
    p
}

pub async fn create_script(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<ScriptReq>,
) -> AppResult<Json<Created>> {
    let name = req.name.as_deref().unwrap_or("").trim().to_string();
    let source_ok = req
        .source
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if name.is_empty() || !source_ok {
        return Err(AppError::validation(
            "Nama script dan isi (source) wajib diisi.",
        ));
    }
    let mut req = req;
    if req
        .policy
        .as_deref()
        .map(|p| p.trim().is_empty())
        .unwrap_or(true)
    {
        req.policy = Some(default_policy().to_string());
    }
    if crate::handlers::demo::is_demo(&id) {
        let new_id = demo::next_demo_id("sc");
        demo::demo_scripts().push(ScriptRow {
            id: new_id.clone(),
            name: name.to_string(),
            source: req.source.clone().unwrap_or_default(),
            policy: req
                .policy
                .clone()
                .unwrap_or_else(|| default_policy().to_string()),
            owner: "admin".into(),
            run_count: "0".into(),
            last_started: "".into(),
            disabled: req.disabled.unwrap_or(RosBool::NO),
        });
        return Ok(created(new_id));
    }
    let params = script_params(&req);
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let new_id = mt_add(&state, &id, "/system/script/add", &refs).await?;
    Ok(created(new_id))
}

pub async fn update_script(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
    AppJson(req): AppJson<ScriptReq>,
) -> AppResult<Json<OkResponse>> {
    let params = script_params(&req);
    if params.is_empty() {
        return Err(AppError::validation("Tidak ada perubahan untuk disimpan."));
    }
    if crate::handlers::demo::is_demo(&id) {
        let mut list = demo::demo_scripts();
        let Some(row) = list.iter_mut().find(|r| r.id == sid) else {
            return Err(AppError::not_found("script demo tidak ditemukan"));
        };
        if let Some(v) = &req.name {
            let v = v.trim();
            if !v.is_empty() {
                row.name = v.to_string();
            }
        }
        if let Some(v) = &req.source {
            if !v.trim().is_empty() {
                row.source = v.clone();
            }
        }
        if let Some(v) = &req.policy {
            let v = v.trim();
            if !v.is_empty() {
                row.policy = v.to_string();
            }
        }
        if let Some(d) = req.disabled {
            row.disabled = d;
        }
        return Ok(ok());
    }
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    mt_set(&state, &id, "/system/script/set", &sid, &refs).await?;
    Ok(ok())
}

pub async fn delete_script(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_scripts().retain(|r| r.id != sid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/system/script/remove", &sid).await?;
    Ok(ok())
}

/// Jalankan script sekarang juga (`/system/script/run` dengan `.id` -
/// diverifikasi ke RouterOS 7.24: `number` juga diterima).
pub async fn run_script(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        if let Some(row) = demo::demo_scripts().iter_mut().find(|r| r.id == sid) {
            let n = row.run_count.parse::<u64>().unwrap_or(0) + 1;
            row.run_count = n.to_string();
            row.last_started = "2026-11-10 10:48:00".into();
        }
        return Ok(ok());
    }
    let mut client = mt_client(&state, &id).await?;
    // RouterOS /system/script/run dengan .id parameter (akan jadi =.id=*A format)
    client
        .comm("/system/script/run", &[(".id", &sid)])
        .await
        .map_err(|e| AppError::from(e).with_context(format!("script run {} gagal", sid)))?;
    Ok(ok())
}
