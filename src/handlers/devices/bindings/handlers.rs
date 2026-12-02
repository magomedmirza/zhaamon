use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    handlers::{
        demo,
        devices::limit_sync::status::{script_limit_sync_lama, script_limit_sync_rusak},
        helpers::{mt_client, mt_delete, mt_list},
    },
    mikrotik::{FromRecord, RosBool},
    state::AppState,
};

use super::super::HostRow;
use super::helpers::{
    alamat_ip_berarti, demo_queues_binding, gabung_limit, ip_host_dari_daftar, pastikan_mac_unik,
    queue_tunggal, queues_binding, target_ip, target_untuk_binding,
};
use super::rules::mac_normal;
use super::{
    nama_queue, tag_queue, BindingQueueRow, BindingRow, NAMA_SYNC_LIMIT, TARGET_PLACEHOLDER,
};

/// Daftar IP binding hotspot.
pub async fn ip_bindings(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<BindingRow>>> {
    let mut bindings = if crate::handlers::demo::is_demo(&id) {
        demo::demo_bindings().clone()
    } else {
        mt_list::<BindingRow>(&state, &id, "/ip/hotspot/ip-binding/print")
            .await?
            .0
    };

    // Binding MAC-only tidak punya `address` di RouterOS. Ambil IP dari tabel
    // host sekali saja (lighter untuk hAP lite), lalu kirim sebagai `ip_aktif`.
    // Bila perangkat offline, tidak ada host cocok -> UI menampilkan `-`.
    let hosts = if crate::handlers::demo::is_demo(&id) {
        demo::demo_hosts().clone()
    } else {
        mt_list::<HostRow>(&state, &id, "/ip/hotspot/host/print")
            .await
            .ok()
            .map(|r| r.0)
            .unwrap_or_default()
    };
    for b in bindings.iter_mut() {
        if !alamat_ip_berarti(&b.address) {
            b.ip_aktif = ip_host_dari_daftar(&hosts, &b.mac);
        }
    }

    // Queue boleh gagal dibaca (user API terbatas): binding tetap tampil,
    // kolom limit saja yang kosong - jangan sampai halaman IP binding mati.
    let queues = if crate::handlers::demo::is_demo(&id) {
        demo_queues_binding()
    } else {
        queues_binding(&state, &id).await.unwrap_or_default()
    };
    gabung_limit(&mut bindings, &queues);
    Ok(Json(bindings))
}

#[derive(Deserialize, Default)]
pub struct IpBindingReq {
    #[serde(default)]
    pub(super) mac: String,
    #[serde(default)]
    pub(super) address: String,
    #[serde(default = "default_binding_type")]
    pub(super) binding_type: String,
    #[serde(default)]
    pub(super) comment: String,
    /// Limit bandwidth opsional (Mbps). Isi keduanya atau kosongkan keduanya.
    #[serde(default)]
    pub(super) limit_down: String,
    #[serde(default)]
    pub(super) limit_up: String,
}

pub fn default_binding_type() -> String {
    "regular".into()
}

pub(crate) fn ada_limit(down: &str, up: &str) -> bool {
    !down.trim().is_empty() || !up.trim().is_empty()
}

/// Buat atau perbarui simple queue milik binding. `target` dan `disabled`
/// selalu diambil/set ulang supaya queue tidak ketinggalan saat binding
/// berubah. Dipakai endpoint limit maupun form tambah binding.
pub(crate) async fn pasang_limit(
    state: &AppState,
    rid: &str,
    bid: &str,
    mac: &str,
    target: &str,
    disabled: RosBool,
    max: &str,
) -> AppResult<()> {
    let nama = nama_queue(mac);
    let tag = tag_queue(mac);
    if crate::handlers::demo::is_demo(rid) {
        let mut queues = demo::demo_binding_queues();
        let lama = periksa_queue_limit(&queues, bid, mac, target)?;
        if let Some(id) = lama.map(|q| q.id.clone()) {
            if let Some(q) = queues.iter_mut().find(|q| q.id == id) {
                q.target = target.into();
                q.max_limit = max.into();
                q.disabled = disabled;
                q.comment = tag;
            }
        } else {
            queues.push(BindingQueueRow {
                id: demo::next_demo_id("q"),
                name: nama,
                target: target.into(),
                max_limit: max.into(),
                comment: tag,
                disabled,
            });
        }
        return Ok(());
    }

    let mut client = mt_client(state, rid).await?;
    let scripts = client.comm_read("/system/script/print", &[]).await?;
    if scripts.iter().any(|row| {
        row.get("name") == Some(NAMA_SYNC_LIMIT)
            && script_limit_sync_rusak(row.get_or("source", ""))
    }) {
        return Err(AppError::conflict("Pilih Perbaiki script auto-sync di halaman IP Binding sebelum menyimpan limit bandwidth."));
    }
    if scripts.iter().any(|row| {
        row.get("name") == Some(NAMA_SYNC_LIMIT) && script_limit_sync_lama(row.get_or("source", ""))
    }) {
        return Err(AppError::conflict("Pilih Aktifkan dukungan tag MAC di halaman IP Binding sebelum menyimpan limit bandwidth."));
    }
    let rows = client.comm_read("/queue/simple/print", &[]).await?;
    let queues: Vec<_> = rows.iter().map(BindingQueueRow::from_record).collect();
    let lama = periksa_queue_limit(&queues, bid, mac, target)?;
    let mut params = vec![
        ("target", target),
        ("max-limit", max),
        ("disabled", disabled.as_str()),
        ("comment", tag.as_str()),
    ];
    if let Some(q) = lama {
        client.set("/queue/simple/set", &q.id, &params).await?;
    } else {
        params.push(("name", &nama));
        client.add("/queue/simple/add", &params).await?;
    }
    Ok(())
}

pub(crate) fn periksa_target_legacy(
    queue: Option<&BindingQueueRow>,
    bid: &str,
    target: &str,
) -> AppResult<()> {
    if let Some(queue) = queue {
        if queue.comment == tag_queue(bid)
            && target_ip(&queue.target).as_deref().ok() != Some(target)
        {
            return Err(AppError::conflict("Target queue dengan tag ID lama berbeda dari target binding saat ini. Verifikasi pemilik queue di MikroTik sebelum mengganti komentarnya."));
        }
    }
    Ok(())
}

pub(crate) fn periksa_queue_limit<'a>(
    queues: &'a [BindingQueueRow],
    bid: &str,
    mac: &str,
    target: &str,
) -> AppResult<Option<&'a BindingQueueRow>> {
    let queue = queue_tunggal(queues, bid, mac)?;
    periksa_target_legacy(queue, bid, target)?;
    if target != TARGET_PLACEHOLDER
        && queues.iter().any(|q| {
            let old_id = q
                .comment
                .strip_prefix("ZhaaMon-Binding:*")
                .is_some_and(|id| {
                    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_hexdigit())
                });
            old_id
                && queue.is_none_or(|matched| matched.id != q.id)
                && target_ip(&q.target).as_deref().ok() == Some(target)
        })
    {
        return Err(AppError::conflict("Target IP ini masih dipakai queue dengan tag ID lama. Verifikasi queue yang benar di MikroTik sebelum menyimpan limit."));
    }
    Ok(queue)
}

/// Hapus queue limit milik binding yang dapat diidentifikasi.
pub(crate) async fn hapus_limit(
    state: &AppState,
    rid: &str,
    binding: &BindingRow,
) -> AppResult<()> {
    let queues = daftar_queue_binding(state, rid).await?;
    if let Some(q) = queue_tunggal(&queues, &binding.id, &binding.mac)? {
        if q.comment == tag_queue(&binding.id) {
            let target = target_untuk_binding(state, rid, &binding.address, &binding.mac).await?;
            periksa_target_legacy(Some(q), &binding.id, &target)?;
        }
        if let Some(mac) = mac_normal(&binding.mac) {
            if q.comment.eq_ignore_ascii_case(&tag_queue(&mac)) {
                pastikan_mac_unik(state, rid, &binding.id, &mac).await?;
            }
        }
        if crate::handlers::demo::is_demo(rid) {
            demo::demo_binding_queues().retain(|row| row.id != q.id);
        } else {
            mt_delete(state, rid, "/queue/simple/remove", &q.id).await?;
        }
    }
    Ok(())
}

pub(crate) async fn daftar_queue_binding(
    state: &AppState,
    rid: &str,
) -> AppResult<Vec<BindingQueueRow>> {
    if crate::handlers::demo::is_demo(rid) {
        return Ok(demo_queues_binding());
    }
    queues_binding(state, rid)
        .await
        .map_err(|e| e.with_context("Gagal memeriksa queue limit binding"))
}
