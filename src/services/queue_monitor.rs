use serde::Serialize;

use crate::{
    handlers::users::{ActiveRow, UserRow},
    mikrotik::{Record, RosBool},
};

use super::binding_limits::{alamat_ip_berarti, alamat_ip_valid, ip_perangkat};
use super::bindings::mac_normal;
use super::bindings::{BindingQueueRow, BindingRow, AWAL_TAG_BINDING, NAMA_SYNC_LIMIT};
use crate::handlers::devices::HostRow;

// -- Monitor queue: mendeteksi empat penyebab limit "jebol" -------------------

/// Satu baris simple queue di halaman monitor. `issues` berisi kode gejala:
/// `target_placeholder`, `fasttrack`, `profile_rate_limit`, `quota`.
#[derive(Debug, Serialize, Clone)]
pub struct QueueRow {
    pub id: String,
    pub name: String,
    pub target: String,
    pub waiting_for_ip: bool,
    pub max_limit: String,
    pub comment: String,
    pub disabled: RosBool,
    pub tagged: bool,
    pub binding_id: String,
    pub mac: String,
    pub address: String,
    pub issues: Vec<String>,
}

/// Satu temuan pada halaman monitor. `repair` dipakai UI untuk memilih aksi:
/// `sync`, `kick`, `buka_profil`, atau `none` (cukup panduan).
#[derive(Debug, Serialize, Clone)]
pub struct QueueIssue {
    pub code: String,
    pub severity: String,
    pub title: String,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n: Option<serde_json::Value>,
    pub queue_id: String,
    pub binding_id: String,
    pub active_id: String,
    pub repair: String,
    pub command: String,
}

#[derive(Debug, Serialize, Clone, Default)]
pub struct QueueSummary {
    pub total: usize,
    pub tagged: usize,
    pub placeholder: usize,
    pub fasttrack: usize,
    pub conflict: usize,
    pub quota: usize,
}

#[derive(Debug, Serialize)]
pub struct QueueReport {
    pub queues: Vec<QueueRow>,
    pub issues: Vec<QueueIssue>,
    pub summary: QueueSummary,
}

pub(crate) fn queue_bertag(q: &BindingQueueRow) -> bool {
    q.comment
        .trim()
        .to_ascii_lowercase()
        .starts_with(&AWAL_TAG_BINDING.to_ascii_lowercase())
}

/// MAC diambil dari tag `ZhaaMon-Binding:<MAC>`, bukan dari `name` queue.
pub(crate) fn mac_dari_tag(comment: &str) -> Option<String> {
    let awalan = AWAL_TAG_BINDING.to_ascii_lowercase();
    comment
        .trim()
        .to_ascii_lowercase()
        .strip_prefix(&awalan)
        .and_then(mac_normal)
}

pub(crate) fn target_bermasalah(target: &str) -> bool {
    let t = target.trim();
    t.is_empty()
        || matches!(t, "192.0.2.1" | "192.0.2.1/32")
        || t.eq_ignore_ascii_case("0.0.0.0/0")
        || t.eq_ignore_ascii_case("::/0")
}

/// Parser sederhana untuk durasi RouterOS (`1w2d3h4m5s`, `1:30:00`, `90`).
/// Tidak perlu regex: formatnya sudah cukup teratur untuk dipindai per karakter.
pub(crate) fn durasi_detik(teks: &str) -> Option<u64> {
    let s = teks.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("none") {
        return None;
    }
    let bagian: Vec<_> = s.split(':').collect();
    if bagian.len() == 2 || bagian.len() == 3 {
        let angka: Option<Vec<u64>> = bagian
            .iter()
            .map(|b| b.trim().parse::<u64>().ok())
            .collect();
        let angka = angka?;
        return Some(if angka.len() == 2 {
            angka[0].saturating_mul(60).saturating_add(angka[1])
        } else {
            angka[0]
                .saturating_mul(3600)
                .saturating_add(angka[1].saturating_mul(60))
                .saturating_add(angka[2])
        });
    }
    let mut total = 0u64;
    let mut angka = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            angka.push(c);
            continue;
        }
        let n: u64 = angka.parse().ok()?;
        angka.clear();
        let pengali = match c {
            'w' => 604_800,
            'd' => 86_400,
            'h' => 3_600,
            'm' => 60,
            's' => 1,
            _ => return None,
        };
        total = total.saturating_add(n.saturating_mul(pengali));
    }
    if !angka.is_empty() {
        total = total.saturating_add(angka.parse().ok()?);
    }
    Some(total)
}

fn kuota_terlampaui(user: &UserRow, sesi: &ActiveRow) -> bool {
    let bytes = user
        .limit_bytes_total
        .filter(|v| *v > 0)
        .is_some_and(|batas| {
            user.bytes_in
                .unwrap_or(0)
                .saturating_add(user.bytes_out.unwrap_or(0))
                >= batas
        });
    let uptime = durasi_detik(&user.limit_uptime)
        .zip(durasi_detik(&sesi.uptime))
        .is_some_and(|(batas, berjalan)| batas > 0 && berjalan >= batas);
    bytes || uptime
}

pub(crate) fn profil_dari_record(baris: &[Record]) -> Vec<(String, String)> {
    baris
        .iter()
        .filter_map(|r| {
            let rate = r.get_or("rate-limit", "").trim().to_string();
            if rate.is_empty() {
                None
            } else {
                Some((r.get_or("name", "").to_string(), rate))
            }
        })
        .collect()
}

pub(crate) fn fasttrack_dari_record(baris: &[Record]) -> Vec<String> {
    baris
        .iter()
        .filter(|r| {
            r.get_or("action", "")
                .eq_ignore_ascii_case("fasttrack-connection")
                && r.get_ros_bool_or("disabled", RosBool::NO) == RosBool::NO
        })
        .map(|r| {
            let komentar = r.get_or("comment", "").trim();
            if komentar.is_empty() {
                r.id().to_string()
            } else {
                komentar.to_string()
            }
        })
        .collect()
}

fn alamat_binding(b: &BindingRow) -> String {
    if alamat_ip_berarti(&b.address) {
        b.address.trim().to_string()
    } else {
        b.ip_aktif.clone().unwrap_or_default()
    }
}

pub(crate) fn susun_laporan_queue(
    queues: Vec<BindingQueueRow>,
    bindings: &[BindingRow],
    hosts: Option<&[HostRow]>,
    users: &[UserRow],
    aktif: &[ActiveRow],
    profil: Vec<(String, String)>,
    fasttrack: Vec<String>,
) -> QueueReport {
    let mut ringkasan = QueueSummary {
        total: queues.len(),
        tagged: queues.iter().filter(|q| queue_bertag(q)).count(),
        fasttrack: fasttrack.len(),
        ..Default::default()
    };
    let mut isu: Vec<QueueIssue> = Vec::new();
    let mut baris: Vec<QueueRow> = Vec::with_capacity(queues.len());

    if !fasttrack.is_empty() {
        isu.push(QueueIssue {
            code: "fasttrack".into(),
            severity: "warn".into(),
            title: "FastTrack aktif di firewall".into(),
            detail: format!(
                "{} aturan fasttrack-connection aktif. Paket yang ter-FastTrack tidak melewati simple queue, jadi limit bisa terasa jebol. Kecualikan jaringan hotspot sebelum rule fasttrack.",
                fasttrack.len()
            ),
            i18n: Some(serde_json::json!({
                "key": "queue.fasttrack",
                "params": { "count": fasttrack.len() }
            })),
            queue_id: String::new(),
            binding_id: String::new(),
            active_id: String::new(),
            repair: "none".into(),
            command: "/ip firewall filter print where action=fasttrack-connection".into(),
        });
    }

    for q in &queues {
        let tagged = queue_bertag(q);
        let mac = mac_dari_tag(&q.comment);
        let tag = q.comment.trim().strip_prefix(AWAL_TAG_BINDING);
        let mut matches = bindings.iter().filter(|b| {
            tag == Some(b.id.as_str())
                || mac
                    .as_ref()
                    .is_some_and(|m| mac_normal(&b.mac).as_ref() == Some(m))
        });
        let binding = matches.next().filter(|_| matches.next().is_none());
        let address = binding
            .map(|b| {
                if alamat_ip_berarti(&b.address) {
                    return alamat_binding(b);
                }
                ip_perangkat(hosts.unwrap_or_default(), aktif, &b.mac)
                    .unwrap_or_else(|| alamat_binding(b))
            })
            .unwrap_or_default();
        let waiting_for_ip = matches!(q.target.trim(), "192.0.2.1" | "192.0.2.1/32")
            && binding
                .is_some_and(|b| mac_normal(&b.mac).is_some() && !alamat_ip_berarti(&b.address))
            && hosts.is_some()
            && address.is_empty();
        let mut kode: Vec<String> = Vec::new();

        if tagged && target_bermasalah(&q.target) && !waiting_for_ip {
            ringkasan.placeholder += 1;
            kode.push("target_placeholder".into());
            isu.push(QueueIssue {
                code: "target_placeholder".into(),
                severity: "danger".into(),
                title: "Target queue belum valid".into(),
                detail: if alamat_ip_valid(&address) {
                    format!("Queue {} masih memakai target {}. Jalankan auto-sync untuk memakai alamat {}.", q.name, q.target, address)
                } else {
                    format!("Target queue {} adalah '{}'. Periksa IP binding dan tabel host untuk MAC perangkat sebelum sinkronisasi.", q.name, q.target)
                },
                i18n: Some(serde_json::json!({
                    "key": "queue.placeholder_target",
                    "params": {}
                })),
                queue_id: q.id.clone(),
                binding_id: binding.map(|b| b.id.clone()).unwrap_or_default(),
                active_id: String::new(),
                repair: "sync".into(),
                command: format!("/system script run {NAMA_SYNC_LIMIT}"),
            });
        }
        if tagged && !fasttrack.is_empty() {
            kode.push("fasttrack".into());
        }

        if let Some(sesi) = aktif.iter().find(|a| {
            mac.as_deref()
                .and_then(|m| mac_normal(&a.mac).map(|am| am == m))
                .unwrap_or(false)
        }) {
            let pengguna = users
                .iter()
                .find(|u| u.name.eq_ignore_ascii_case(&sesi.user));
            if let Some((nama_profil, rate)) = pengguna.and_then(|u| {
                profil
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(&u.profile))
            }) {
                ringkasan.conflict += 1;
                kode.push("profile_rate_limit".into());
                isu.push(QueueIssue {
                    code: "profile_rate_limit".into(),
                    severity: "warn".into(),
                    title: "Rate-limit profil ikut aktif".into(),
                    detail: format!(
                        "Sesi {} memakai profil {} dengan rate-limit {}. Limit profil dan queue binding keduanya membatasi koneksi yang sama \u{2014} pilih salah satu.",
                        sesi.user, nama_profil, rate
                    ),
                    i18n: Some(serde_json::json!({
                        "key": "queue.profile_conflict",
                        "params": {}
                    })),
                    queue_id: q.id.clone(),
                    binding_id: binding.map(|b| b.id.clone()).unwrap_or_default(),
                    active_id: sesi.id.clone(),
                    repair: "buka_profil".into(),
                    command: format!("/ip hotspot user profile set \"{nama_profil}\" rate-limit=\"\""),
                });
            }
            if pengguna.is_some_and(|u| kuota_terlampaui(u, sesi)) {
                ringkasan.quota += 1;
                kode.push("quota".into());
                isu.push(QueueIssue {
                    code: "quota".into(),
                    severity: "danger".into(),
                    title: "Kuota habis tapi sesi masih aktif".into(),
                    detail: format!(
                        "Sesi {} masih terhubung meski batas bytes/uptime pengguna sudah tercapai. Putuskan sesi agar koneksi dihitung ulang.",
                        sesi.user
                    ),
                    i18n: Some(serde_json::json!({
                        "key": "queue.quota_exhausted",
                        "params": {}
                    })),
                    queue_id: q.id.clone(),
                    binding_id: binding.map(|b| b.id.clone()).unwrap_or_default(),
                    active_id: sesi.id.clone(),
                    repair: "kick".into(),
                    command: format!("/ip hotspot active remove {}", sesi.id),
                });
            }
        }

        baris.push(QueueRow {
            id: q.id.clone(),
            name: q.name.clone(),
            target: q.target.clone(),
            waiting_for_ip,
            max_limit: q.max_limit.clone(),
            comment: q.comment.clone(),
            disabled: q.disabled,
            tagged,
            binding_id: binding.map(|b| b.id.clone()).unwrap_or_default(),
            mac: binding
                .map(|b| b.mac.clone())
                .or_else(|| mac.clone())
                .unwrap_or_default(),
            address,
            issues: kode,
        });
    }

    QueueReport {
        queues: baris,
        issues: isu,
        summary: ringkasan,
    }
}
