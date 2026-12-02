use crate::{
    error::{AppError, AppResult},
    handlers::{
        demo,
        helpers::{mt_list, mt_rows},
    },
    mikrotik::FromRecord,
    state::AppState,
};

use super::super::HostRow;
use super::{BindingQueueRow, BindingRow, TARGET_PLACEHOLDER};

pub(crate) use crate::services::binding_limits::{
    alamat_ip_berarti, alamat_ip_valid, ip_host_dari_daftar, max_limit, pecah_limit, target_ip,
};
/// Cari IP hotspot terkini untuk sebuah MAC. Kueri sengaja dilakukan dengan
/// memfilter di sini: pada beberapa RouterOS, kueri API `/ip/hotspot/host/print`
/// tidak selalu mengembalikan baris seperti yang diharapkan.
async fn ip_host_untuk_mac(state: &AppState, rid: &str, mac: &str) -> AppResult<Option<String>> {
    let mac = mac.trim();
    if mac.is_empty() || mac == "-" {
        return Ok(None);
    }
    if crate::handlers::demo::is_demo(rid) {
        return Ok(ip_host_dari_daftar(&demo::demo_hosts(), mac));
    }
    let hosts = mt_list::<HostRow>(state, rid, "/ip/hotspot/host/print").await?;
    Ok(ip_host_dari_daftar(&hosts.0, mac))
}

/// Pakai IP statis atau cari IP sesuai MAC. Gunakan placeholder hanya jika
/// pembacaan tabel host berhasil dan perangkat belum ada di tabel.
pub(crate) async fn target_untuk_binding(
    state: &AppState,
    rid: &str,
    address: &str,
    mac: &str,
) -> AppResult<String> {
    if alamat_ip_berarti(address) {
        return target_ip(address);
    }
    if mac.trim().is_empty() || mac.trim() == "-" {
        return Err(AppError::validation(
            "Binding ini belum punya MAC maupun alamat IP",
        ));
    }
    match ip_host_untuk_mac(state, rid, mac).await? {
        Some(ip) => target_ip(&ip),
        None => Ok(TARGET_PLACEHOLDER.to_string()),
    }
}

pub(crate) use super::rules::{queue_binding, queue_tunggal};
pub(crate) async fn pastikan_mac_unik(
    state: &AppState,
    rid: &str,
    bid: &str,
    mac: &str,
) -> AppResult<()> {
    if crate::handlers::demo::is_demo(rid) {
        return super::rules::unique_mac(&demo::demo_bindings(), bid, mac);
    }
    crate::handlers::helpers::mt_read_session(state, rid, |mut client| async move {
        super::rules::check_mac(&mut client, bid, mac).await
    })
    .await
}

/// Tempel nilai limit dari queue ke baris binding supaya tabel bisa menampilkan
/// "10 down / 2 up Mbps" tanpa satu request per baris.
pub(crate) fn gabung_limit(bindings: &mut [BindingRow], queues: &[BindingQueueRow]) {
    for b in bindings.iter_mut() {
        if let Some(q) = queue_binding(queues, &b.id, &b.mac) {
            let (down, up) = pecah_limit(&q.max_limit);
            b.limit_down = down;
            b.limit_up = up;
        }
    }
}

/// Baca semua simple queue lalu petakan ke DTO.
pub(crate) async fn queues_binding(state: &AppState, rid: &str) -> AppResult<Vec<BindingQueueRow>> {
    let rows = mt_rows(state, rid, "/queue/simple/print").await?;
    Ok(rows.iter().map(BindingQueueRow::from_record).collect())
}

pub(crate) fn demo_queues_binding() -> Vec<BindingQueueRow> {
    demo::demo_binding_queues().clone()
}

/// Ambil satu binding (atau 404) - dipakai endpoint limit supaya target queue
/// selalu diambil dari data binding terbaru di router.
pub(crate) async fn cari_binding(state: &AppState, rid: &str, bid: &str) -> AppResult<BindingRow> {
    let rows = mt_rows(state, rid, "/ip/hotspot/ip-binding/print").await?;
    rows.iter()
        .map(BindingRow::from_record)
        .find(|b| b.id == bid)
        .ok_or_else(|| AppError::not_found(format!("IP binding {bid} tidak ditemukan")))
}
