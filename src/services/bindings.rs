use serde::Serialize;

use crate::{
    error::{AppError, AppResult},
    mikrotik::{FromRecord, Record, RosBool},
};

/// Satu baris IP binding hotspot.
///
/// `limit_down`/`limit_up` **bukan** kolom `/ip/hotspot/ip-binding` (RouterOS
/// tidak punya field rate-limit di menu itu). Keduanya diisi dari simple queue
/// ber-tag [`tag_queue`] - lihat [`gabung_limit`]. Satuan yang dikirim ke UI
/// adalah Mbps tanpa akhiran, mis. `"10"` dan `"2"`.
#[derive(Debug, Serialize, Clone)]
pub struct BindingRow {
    pub id: String,
    pub mac: String,
    pub address: String,
    #[serde(rename = "type")]
    pub binding_type: String,
    pub server: String,
    pub comment: String,
    pub disabled: RosBool,
    pub limit_down: Option<String>,
    pub limit_up: Option<String>,
    /// IP hotspot terkini yang cocok dengan MAC, khusus binding tanpa alamat
    /// statis. Kosong/`None` = perangkat sedang offline (UI menampilkan `-`).
    #[serde(default)]
    pub ip_aktif: Option<String>,
}

impl FromRecord for BindingRow {
    fn from_record(r: &Record) -> Self {
        BindingRow {
            id: r.id().to_string(),
            mac: r.get_or("mac-address", "-").to_string(),
            address: r.get_or("address", "-").to_string(),
            binding_type: r.get_or("type", "regular").to_string(),
            server: r.get_or("server", "all").to_string(),
            comment: r.get_or("comment", "").to_string(),
            disabled: r.get_ros_bool_or("disabled", RosBool::NO),
            limit_down: None,
            limit_up: None,
            ip_aktif: None,
        }
    }
}

/// Simple queue buatan ZhaaMon yang dipakai sebagai limit bandwidth binding.
#[derive(Debug, Serialize, Clone)]
pub struct BindingQueueRow {
    pub id: String,
    pub name: String,
    pub target: String,
    pub max_limit: String,
    pub comment: String,
    pub disabled: RosBool,
}

impl FromRecord for BindingQueueRow {
    fn from_record(r: &Record) -> Self {
        BindingQueueRow {
            id: r.id().to_string(),
            name: r.get_or("name", "").to_string(),
            target: r.get_or("target", "").to_string(),
            max_limit: r.get_or("max-limit", "").to_string(),
            comment: r.get_or("comment", "").to_string(),
            disabled: r.get_ros_bool_or("disabled", RosBool::NO),
        }
    }
}

/// Awalan tag di `comment` queue - sekaligus kunci hubung queue <-> binding.
/// Dipakai script auto-sync untuk mencari queue milik ZhaaMon.
pub(crate) const AWAL_TAG_BINDING: &str = "ZhaaMon-Binding:";

pub(crate) fn mac_normal(mac: &str) -> Option<String> {
    let mac = mac.trim().replace('-', ":").to_ascii_uppercase();
    if mac.len() != 17
        || !mac.bytes().enumerate().all(|(i, byte)| {
            if i % 3 == 2 {
                byte == b':'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
        || matches!(mac.as_str(), "00:00:00:00:00:00" | "FF:FF:FF:FF:FF:FF")
    {
        return None;
    }
    Some(mac)
}

pub(crate) fn mac_untuk_queue(mac: &str) -> AppResult<String> {
    mac_normal(mac).ok_or_else(|| {
        AppError::validation("Limit bandwidth memerlukan MAC address perangkat yang valid")
    })
}

/// Komentar dan nama queue baru diturunkan dari MAC yang sudah dinormalisasi.
pub(crate) fn tag_queue(mac: &str) -> String {
    format!("{AWAL_TAG_BINDING}{mac}")
}

pub(crate) fn nama_queue(mac: &str) -> String {
    format!("zm-limit-{}", mac.replace(':', ""))
}

/// Nama script + jadwal yang memutakhirkan `target` simple queue dari MAC.
/// Scheduler menjalankan script ini tiap [`INTERVAL_SYNC_LIMIT`].
pub const NAMA_SYNC_LIMIT: &str = "ZhaaMon-Binding-Limit-Sync";
pub const INTERVAL_SYNC_LIMIT: &str = "1m";
pub const KOMENTAR_SYNC_LIMIT: &str =
    "Sinkron target simple queue limit IP binding ZhaaMon dari MAC";

pub(crate) static BINDING_WRITE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// IP TEST-NET-1 (RFC 5737) dipakai kalau perangkat belum login. Queue tetap
/// valid di RouterOS, tapi tidak membatasi alamat yang dipakai pelanggan lain.
pub(crate) const TARGET_PLACEHOLDER: &str = "192.0.2.1/32";

/// Source script RouterOS untuk auto-sync. Script hanya menyentuh queue yang
/// comment-nya berawalan `ZhaaMon-Binding:` - queue buatan user tidak diubah.
///
/// Urutan pencarian target per binding:
/// 1. `address` di ip-binding bila diisi dan bukan `0.0.0.0`/`::` (static);
/// 2. IP di `/ip/hotspot/host` yang cocok dengan `mac-address` binding;
/// 3. [`TARGET_PLACEHOLDER`] bila perangkat sedang offline.
pub(crate) const SKEMA_SYNC_LIMIT_LAMA: &str = crate::routeros::LIMIT_SYNC_V1;
pub(crate) const SKEMA_SYNC_LIMIT_SINTAKS_LAMA: &str = crate::routeros::LIMIT_SYNC_V2;
pub(crate) const SKEMA_SYNC_LIMIT_TANPA_CLEANUP: &str = crate::routeros::LIMIT_SYNC_V3;
pub const SKEMA_SYNC_LIMIT: &str = crate::routeros::LIMIT_SYNC;

pub(crate) fn queue_binding<'a>(
    queues: &'a [BindingQueueRow],
    bid: &str,
    mac: &str,
) -> Option<&'a BindingQueueRow> {
    let tag = mac_normal(mac).map(|mac| tag_queue(&mac));
    let lama = tag_queue(bid);
    queues
        .iter()
        .find(|q| {
            tag.as_ref()
                .is_some_and(|tag| q.comment.eq_ignore_ascii_case(tag))
        })
        .or_else(|| queues.iter().find(|q| q.comment == lama))
}

pub(crate) fn queue_tunggal<'a>(
    queues: &'a [BindingQueueRow],
    bid: &str,
    mac: &str,
) -> AppResult<Option<&'a BindingQueueRow>> {
    let tag = mac_normal(mac).map(|mac| tag_queue(&mac));
    let lama = tag_queue(bid);
    let mut cocok = queues.iter().filter(|q| {
        q.comment == lama
            || tag
                .as_ref()
                .is_some_and(|tag| q.comment.eq_ignore_ascii_case(tag))
    });
    let pertama = cocok.next();
    if cocok.next().is_some() {
        return Err(AppError::conflict("Terdapat beberapa queue ZhaaMon untuk binding ini. Periksa komentar dan limit queue di MikroTik sebelum mengubahnya.")
            .with_i18n("binding.multiple_queues", serde_json::json!({})));
    }
    Ok(pertama)
}

pub(crate) async fn check_mac(
    client: &mut impl super::RouterOps,
    bid: &str,
    mac: &str,
) -> AppResult<()> {
    let rows = client.read("/ip/hotspot/ip-binding/print", &[]).await?;
    let bindings: Vec<_> = rows.iter().map(BindingRow::from_record).collect();
    unique_mac(&bindings, bid, mac)
}
pub(crate) fn unique_mac(rows: &[BindingRow], bid: &str, mac: &str) -> AppResult<()> {
    if rows
        .iter()
        .any(|b| b.id != bid && mac_normal(&b.mac).as_deref() == Some(mac))
    {
        return Err(AppError::conflict(format!(
            "MAC {mac} sudah dipakai oleh IP binding lain"
        )));
    }
    Ok(())
}
