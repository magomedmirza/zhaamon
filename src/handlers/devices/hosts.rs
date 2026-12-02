use std::{collections::HashMap, net::IpAddr, time::Duration};

use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::{
        demo,
        helpers::{mt_delete, mt_read_session, ok, OkResponse},
    },
    mikrotik::{FromRecord, Record, RosBool},
    state::AppState,
};

use super::bindings::rules::mac_normal;

// -- Endpoint: hosts, cookies, log, ip-binding, sesi aktif ---------------------

/// Putus sesi aktif pengguna hotspot (disconnect, user tidak dihapus).
pub async fn kick_active(
    State(state): State<AppState>,
    Path((id, aid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_active().retain(|a| a.id != aid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/ip/hotspot/active/remove", &aid).await?;
    Ok(ok())
}

/// Satu perangkat hotspot (MAC/IP yang login).
#[derive(Debug, Serialize, Clone)]
pub struct HostRow {
    pub id: String,
    pub mac: String,
    pub hostname: Option<String>,
    pub hostname_source: Option<&'static str>,
    /// Field warisan RouterOS 6; di ROS 7 tidak ada, dipertahankan untuk
    /// kompatibilitas data lama. Pakai [`status`] untuk UI.
    pub mac_active: String,
    pub address: String,
    pub server: String,
    pub comment: String,
    /// Status dari flag host RouterOS 7: `Authorized`, `Bypassed`, `Dynamic`,
    /// atau `Static`.
    pub status: String,
}

/// Status host dari flag yang dikirim `/ip/hotspot/host/print` (RouterOS 7).
///
/// RouterOS 7 tidak mengirim `mac-active`; yang ada adalah boolean
/// `authorized`, `bypassed`, dan `dynamic` (flag WinBox `A`, `P`, `D`). Jadi
/// kolom lama "Aktif" selalu kosong di router tersebut.
pub(crate) fn status_host(r: &Record) -> &'static str {
    let authorized = r.get_ros_bool_or("authorized", RosBool::NO).enabled()
        || r.get_ros_bool_or("mac-active", RosBool::NO).enabled();
    if authorized {
        "Authorized"
    } else if r.get_ros_bool_or("bypassed", RosBool::NO).enabled() {
        "Bypassed"
    } else if r.get_ros_bool_or("dynamic", RosBool::NO).enabled() {
        "Dynamic"
    } else {
        "Static"
    }
}

impl FromRecord for HostRow {
    fn from_record(r: &Record) -> Self {
        HostRow {
            id: r.id().to_string(),
            mac: r.get_or("mac-address", "-").to_string(),
            hostname: None,
            hostname_source: None,
            mac_active: r.get_or("mac-active", "").to_string(),
            address: r.get_or("address", "-").to_string(),
            server: r.get_or("server", "-").to_string(),
            comment: r.get_or("comment", "").to_string(),
            status: status_host(r).to_string(),
        }
    }
}

/// Perangkat hotspot (MAC/IP yang login).
pub async fn hotspot_hosts(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<HostRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        let list = demo::demo_hosts();
        return Ok(Json(list.clone()));
    }
    let (mut client, mut hosts) = mt_read_session(&state, &id, |mut client| async move {
        let records = client.comm_read("/ip/hotspot/host/print", &[]).await?;
        let hosts: Vec<_> = records.iter().map(HostRow::from_record).collect();
        Ok((client, hosts))
    })
    .await?;
    if !hosts.is_empty() {
        // Pembacaan nama bersifat opsional. Batasi waktu agar daftar Hosts tetap terbuka.
        let mut arp = Vec::new();
        let mut leases = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(5), async {
            arp = client
                .comm_read(
                    "/ip/arp/print",
                    &[(".proplist", "address,mac-address,host-name,hostname,comment")],
                )
                .await
                .unwrap_or_default();
            leases = client
                .comm_read(
                    "/ip/dhcp-server/lease/print",
                    &[
                        (".proplist", "address,mac-address,active-address,active-mac-address,host-name,status"),
                        ("?status", "bound"),
                    ],
                )
                .await
                .unwrap_or_default();
        }).await;
        isi_nama_hosts(&mut hosts, &arp, &leases);
    }
    Ok(Json(hosts))
}

fn identitas_host(address: &str, mac: &str) -> Option<(IpAddr, String)> {
    let ip = address.trim().parse::<IpAddr>().ok()?;
    if ip.is_unspecified() {
        return None;
    }
    Some((ip, mac_normal(mac)?))
}

fn nama_dari_record<'a>(record: &'a Record, fields: &[&str]) -> Option<&'a str> {
    fields
        .iter()
        .filter_map(|field| record.get(field))
        .map(str::trim)
        .find(|name| !name.is_empty() && *name != "-")
}

pub(crate) fn isi_nama_hosts(hosts: &mut [HostRow], arp: &[Record], leases: &[Record]) {
    let mut names = HashMap::new();
    for row in arp {
        let Some(key) = identitas_host(row.get_or("address", ""), row.get_or("mac-address", ""))
        else {
            continue;
        };
        if let Some(name) = nama_dari_record(row, &["host-name", "hostname"]) {
            names.insert(key, (name, "arp"));
        } else if let Some(comment) = nama_dari_record(row, &["comment"]) {
            names.entry(key).or_insert((comment, "arp-comment"));
        }
    }

    for row in leases
        .iter()
        .filter(|row| row.get_or("status", "bound") == "bound")
    {
        let active = identitas_host(
            row.get_or("active-address", ""),
            row.get_or("active-mac-address", ""),
        );
        let key = active
            .or_else(|| identitas_host(row.get_or("address", ""), row.get_or("mac-address", "")));
        if let (Some(key), Some(name)) = (key, nama_dari_record(row, &["host-name"])) {
            let entry = names.entry(key).or_insert((name, "dhcp"));
            if entry.1 == "arp-comment" {
                *entry = (name, "dhcp");
            }
        }
    }

    for host in hosts {
        if let Some((name, source)) =
            identitas_host(&host.address, &host.mac).and_then(|key| names.get(&key))
        {
            host.hostname = Some((*name).to_string());
            host.hostname_source = Some(*source);
        }
    }
}

pub async fn delete_host(
    State(state): State<AppState>,
    Path((id, hid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_hosts().retain(|h| h.id != hid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/ip/hotspot/host/remove", &hid).await?;
    Ok(ok())
}
