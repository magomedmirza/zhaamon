use axum::{extract::Path, Json};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::demo::{demo_active, demo_kind, demo_users},
};

#[derive(Serialize)]
pub struct DemoStatus {
    pub uptime: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub family: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major: Option<u32>,
    pub cpu_load: String,
    #[serde(default)]
    pub cpu: String,
    #[serde(default)]
    pub cpu_count: String,
    #[serde(default)]
    pub cpu_frequency: String,
    #[serde(default)]
    pub architecture_name: String,
    #[serde(default)]
    pub platform: String,
    pub free_memory: String,
    pub total_memory: String,
    pub board_name: String,
    pub model: String,
    pub date: String,
    pub time: String,
    pub hotspot_active: u64,
    pub hotspot_users: u64,
    pub partial: bool,
    pub warnings: Vec<String>,
    /// Metadata `warnings` untuk klien i18n, sejajar indeksnya.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings_i18n: Vec<serde_json::Value>,
}

pub async fn demo_router_status(Path(id): Path<String>) -> AppResult<Json<DemoStatus>> {
    // Hitung terpisah supaya kedua lock tidak dipegang bersamaan.
    let hotspot_active = demo_active().len() as u64;
    let hotspot_users = demo_users().len() as u64;
    let ros6 = demo_kind(&id) == "ros6";
    let version = if ros6 {
        "6.49.18".to_string()
    } else {
        "7.18.2".to_string()
    };
    let major = crate::services::routers::major_version(&version);
    let family = crate::services::routers::family_for_major(major)
        .unwrap_or_default()
        .to_string();
    Ok(Json(DemoStatus {
        uptime: "5d12h34m".into(),
        version,
        family,
        major,
        cpu_load: "12%".into(),
        cpu: if ros6 { "QCA9533".into() } else { "ARM".into() },
        cpu_count: "1".into(),
        cpu_frequency: if ros6 { "650".into() } else { "800".into() },
        architecture_name: if ros6 { "mipsbe".into() } else { "arm".into() },
        platform: "MikroTik".into(),
        free_memory: "256.0MiB".into(),
        total_memory: "512.0MiB".into(),
        board_name: if ros6 {
            "hAP lite".into()
        } else {
            "hAP ac lite".into()
        },
        model: if ros6 {
            "RB941-2nD".into()
        } else {
            "RB952Ui-5ac2nD".into()
        },
        date: "oct/27/2026".into(),
        time: "10:42:18".into(),
        hotspot_active,
        hotspot_users,
        partial: false,
        warnings: vec![],
        warnings_i18n: vec![],
    }))
}
