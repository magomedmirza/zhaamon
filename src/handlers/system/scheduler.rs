use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{created, mt_client, mt_delete, mt_list, ok, Created, OkResponse},
    },
    mikrotik::{FromRecord, Record, RosBool},
    services::routers::detect_router_family,
    state::AppState,
};

// -- Jadwal (scheduler) -------------------------------------------------------

/// Satu entri jadwal (`/system/scheduler`).
#[derive(Debug, Serialize, Clone)]
pub struct SchedulerRow {
    pub id: String,
    pub name: String,
    pub start_date: String,
    pub start_time: String,
    pub interval: String,
    pub on_event: String,
    pub run_count: String,
    pub next_run: String,
    pub comment: String,
    pub disabled: RosBool,
}

impl FromRecord for SchedulerRow {
    fn from_record(r: &Record) -> Self {
        SchedulerRow {
            id: r.id().to_string(),
            name: r.get_or("name", "-").to_string(),
            start_date: r.get_or("start-date", "").to_string(),
            start_time: r.get_or("start-time", "").to_string(),
            interval: r.get_or("interval", "").to_string(),
            on_event: r.get_or("on-event", "").to_string(),
            run_count: r.get_or("run-count", "0").to_string(),
            next_run: r.get_or("next-run", "").to_string(),
            comment: r.get_or("comment", "").to_string(),
            disabled: r.get_ros_bool_or("disabled", RosBool::NO),
        }
    }
}

pub async fn list_scheduler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<SchedulerRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        return Ok(Json(demo::demo_schedulers().clone()));
    }
    mt_list(&state, &id, "/system/scheduler/print").await
}

/// Isi permintaan tambah/ubah jadwal. Field kosong tidak dikirim - saat ubah
/// berarti dipertahankan, saat tambah memakai default router.
#[derive(Debug, Default, Deserialize)]
pub struct SchedulerReq {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub on_event: Option<String>,
    #[serde(default)]
    pub interval: Option<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub disabled: Option<RosBool>,
}

fn normalize_start_date(value: &str, family: &str) -> AppResult<String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    let iso = if let Some((y, rest)) = value.split_once('-') {
        let (m, d) = rest
            .split_once('-')
            .ok_or_else(|| AppError::validation("Format tanggal mulai tidak valid"))?;
        Some((y, m, d))
    } else {
        None
    };
    let (y, m, d) = if let Some(parts) = iso {
        parts
    } else {
        let mut parts = value.split('/');
        let m = parts
            .next()
            .ok_or_else(|| AppError::validation("Format tanggal mulai tidak valid"))?;
        let d = parts
            .next()
            .ok_or_else(|| AppError::validation("Format tanggal mulai tidak valid"))?;
        let y = parts
            .next()
            .ok_or_else(|| AppError::validation("Format tanggal mulai tidak valid"))?;
        if parts.next().is_some() {
            return Err(AppError::validation("Format tanggal mulai tidak valid"));
        }
        (y, m, d)
    };
    let year: u32 = y
        .parse()
        .map_err(|_| AppError::validation("Tahun mulai tidak valid"))?;
    let month: u32 = m
        .parse()
        .map_err(|_| AppError::validation("Bulan mulai tidak valid"))?;
    let day: u32 = d
        .parse()
        .map_err(|_| AppError::validation("Hari mulai tidak valid"))?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || !(2000..=2100).contains(&year) {
        return Err(AppError::validation("Tanggal mulai tidak valid"));
    }
    let months = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let mon = months[(month - 1) as usize];
    Ok(if family == "ros6" {
        format!("{mon}/{day:02}/{year}")
    } else {
        format!("{year}-{month:02}-{day:02}")
    })
}

/// Kumpulkan parameter terisi menjadi pasangan `key`/`value` untuk add/set.
fn scheduler_params(req: &SchedulerReq, family: &str) -> AppResult<Vec<(String, String)>> {
    let mut p = Vec::new();
    for (k, v) in [
        ("name", &req.name),
        ("on-event", &req.on_event),
        ("interval", &req.interval),
        ("start-time", &req.start_time),
        ("comment", &req.comment),
    ] {
        if let Some(v) = v {
            let v = v.trim();
            if !v.is_empty() {
                p.push((k.to_string(), v.to_string()));
            }
        }
    }
    if let Some(value) = &req.start_date {
        let date = normalize_start_date(value, family)?;
        if !date.is_empty() {
            p.push(("start-date".to_string(), date));
        }
    }
    if let Some(d) = req.disabled {
        p.push(("disabled".to_string(), d.as_str().to_string()));
    }
    Ok(p)
}

pub async fn create_scheduler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<SchedulerReq>,
) -> AppResult<Json<Created>> {
    let name = req.name.as_deref().unwrap_or("").trim();
    let on_event = req.on_event.as_deref().unwrap_or("").trim();
    if name.is_empty() || on_event.is_empty() {
        return Err(AppError::validation(
            "Nama jadwal dan peristiwa (on-event) wajib diisi.",
        ));
    }
    if crate::handlers::demo::is_demo(&id) {
        let family = crate::handlers::demo::demo_kind(&id);
        let start_date = req
            .start_date
            .as_deref()
            .map(|value| normalize_start_date(value, family))
            .transpose()?
            .unwrap_or_default();
        let new_id = demo::next_demo_id("s");
        demo::demo_schedulers().push(SchedulerRow {
            id: new_id.clone(),
            name: name.to_string(),
            start_date,
            start_time: req.start_time.as_deref().unwrap_or("").trim().to_string(),
            interval: req.interval.as_deref().unwrap_or("").trim().to_string(),
            on_event: on_event.to_string(),
            run_count: "0".into(),
            next_run: "".into(),
            comment: req.comment.as_deref().unwrap_or("").trim().to_string(),
            disabled: req.disabled.unwrap_or(RosBool::NO),
        });
        return Ok(created(new_id));
    }
    let mut client = mt_client(&state, &id).await?;
    let family = detect_router_family(&mut client).await?;
    let params = scheduler_params(&req, &family)?;
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let new_id = client.add("/system/scheduler/add", &refs).await?;
    Ok(created(new_id))
}

pub async fn update_scheduler(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
    AppJson(req): AppJson<SchedulerReq>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        let family = crate::handlers::demo::demo_kind(&id);
        let params = scheduler_params(&req, family)?;
        if params.is_empty() {
            return Err(AppError::validation("Tidak ada perubahan untuk disimpan."));
        }
        let mut list = demo::demo_schedulers();
        let Some(row) = list.iter_mut().find(|r| r.id == sid) else {
            return Err(AppError::not_found("jadwal demo tidak ditemukan"));
        };
        let set = |dst: &mut String, src: &Option<String>| {
            if let Some(v) = src {
                let v = v.trim();
                if !v.is_empty() {
                    *dst = v.to_string();
                }
            }
        };
        set(&mut row.name, &req.name);
        set(&mut row.on_event, &req.on_event);
        set(&mut row.interval, &req.interval);
        if let Some(value) = &req.start_date {
            let value = normalize_start_date(value, family)?;
            if !value.is_empty() {
                row.start_date = value;
            }
        }
        set(&mut row.start_time, &req.start_time);
        set(&mut row.comment, &req.comment);
        if let Some(d) = req.disabled {
            row.disabled = d;
        }
        return Ok(ok());
    }
    let mut client = mt_client(&state, &id).await?;
    let family = detect_router_family(&mut client).await?;
    let params = scheduler_params(&req, &family)?;
    if params.is_empty() {
        return Err(AppError::validation("Tidak ada perubahan untuk disimpan."));
    }
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    client.set("/system/scheduler/set", &sid, &refs).await?;
    Ok(ok())
}

pub async fn delete_scheduler(
    State(state): State<AppState>,
    Path((id, sid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_schedulers().retain(|r| r.id != sid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/system/scheduler/remove", &sid).await?;
    Ok(ok())
}
