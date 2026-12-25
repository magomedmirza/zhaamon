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
        helpers::{mt_client, mt_read_session},
    },
    mikrotik::{Client, RosBool},
    state::AppState,
};

use super::helpers::{
    alamat_ip_berarti, baris_binding, baris_host, baris_queue, demo_queues_binding, gabung_limit,
    ip_host_dari_daftar, pastikan_mac_unik, pastikan_mac_unik_client, queue_tunggal, target_ip,
    target_untuk_binding, target_untuk_binding_client,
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
    if crate::handlers::demo::is_demo(&id) {
        let mut bindings = demo::demo_bindings().clone();
        let hosts = demo::demo_hosts().clone();
        for b in bindings.iter_mut() {
            if !alamat_ip_berarti(&b.address) {
                b.ip_aktif = ip_host_dari_daftar(&hosts, &b.mac);
            }
        }
        gabung_limit(&mut bindings, &demo_queues_binding());
        return Ok(Json(bindings));
    }

    // Satu koneksi untuk binding + host + queue. Dulu ketiganya membuka
    // connect/login sendiri-sendiri; di router kelas kecil itu yang membuat
    // halaman terasa lambat konsisten.
    let (mut bindings, hosts, queues) = mt_read_session(&state, &id, |mut client| async move {
        let bindings = baris_binding(&mut client).await?;
        let hosts = baris_host(&mut client).await.unwrap_or_default();
        let queues = baris_queue(&mut client).await.unwrap_or_default();
        Ok((bindings, hosts, queues))
    })
    .await?;

    // Binding MAC-only tidak punya `address` di RouterOS. Ambil IP dari tabel
    // host, lalu kirim sebagai `ip_aktif`. Perangkat offline -> `-` di UI.
    for b in bindings.iter_mut() {
        if !alamat_ip_berarti(&b.address) {
            b.ip_aktif = ip_host_dari_daftar(&hosts, &b.mac);
        }
    }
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
    if crate::handlers::demo::is_demo(rid) {
        return pasang_limit_demo(bid, mac, target, disabled, max);
    }
    let mut client = mt_client(state, rid).await?;
    pasang_limit_client(&mut client, bid, mac, target, disabled, max).await
}

fn pasang_limit_demo(
    bid: &str,
    mac: &str,
    target: &str,
    disabled: RosBool,
    max: &str,
) -> AppResult<()> {
    let mut queues = demo::demo_binding_queues();
    let lama = periksa_queue_limit(&queues, bid, mac, target)?;
    if let Some(id) = lama.map(|q| q.id.clone()) {
        if let Some(q) = queues.iter_mut().find(|q| q.id == id) {
            q.target = target.into();
            q.max_limit = max.into();
            q.disabled = disabled;
            q.comment = tag_queue(mac);
        }
    } else {
        queues.push(BindingQueueRow {
            id: demo::next_demo_id("q"),
            name: nama_queue(mac),
            target: target.into(),
            max_limit: max.into(),
            comment: tag_queue(mac),
            disabled,
        });
    }
    Ok(())
}

/// Versi [`pasang_limit`] yang memakai koneksi yang sudah dibuka.
pub(crate) async fn pasang_limit_client(
    client: &mut Client,
    bid: &str,
    mac: &str,
    target: &str,
    disabled: RosBool,
    max: &str,
) -> AppResult<()> {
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
    let queues = baris_queue(client).await?;
    let lama = periksa_queue_limit(&queues, bid, mac, target)?;
    let nama = nama_queue(mac);
    let tag = tag_queue(mac);
    let mut params = vec![
        ("target", target),
        ("max-limit", max),
        ("disabled", disabled.as_str()),
        ("comment", tag.as_str()),
    ];
    if let Some(q) = lama {
        client.set("/queue/simple/set", &q.id, &params).await?;
    } else {
        params.push(("name", nama.as_str()));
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
    if crate::handlers::demo::is_demo(rid) {
        let queues = demo_queues_binding();
        if let Some(q) = queue_tunggal(&queues, &binding.id, &binding.mac)? {
            if q.comment == tag_queue(&binding.id) {
                let target =
                    target_untuk_binding(state, rid, &binding.address, &binding.mac).await?;
                periksa_target_legacy(Some(q), &binding.id, &target)?;
            }
            if let Some(mac) = mac_normal(&binding.mac) {
                if q.comment.eq_ignore_ascii_case(&tag_queue(&mac)) {
                    pastikan_mac_unik(state, rid, &binding.id, &mac).await?;
                }
            }
            demo::demo_binding_queues().retain(|row| row.id != q.id);
        }
        return Ok(());
    }
    let mut client = mt_client(state, rid).await?;
    hapus_limit_client(&mut client, binding).await
}

/// Versi [`hapus_limit`] yang memakai koneksi yang sudah dibuka.
pub(crate) async fn hapus_limit_client(client: &mut Client, binding: &BindingRow) -> AppResult<()> {
    let queues = baris_queue(client).await?;
    if let Some(q) = queue_tunggal(&queues, &binding.id, &binding.mac)? {
        if q.comment == tag_queue(&binding.id) {
            let target =
                target_untuk_binding_client(client, &binding.address, &binding.mac).await?;
            periksa_target_legacy(Some(q), &binding.id, &target)?;
        }
        if let Some(mac) = mac_normal(&binding.mac) {
            if q.comment.eq_ignore_ascii_case(&tag_queue(&mac)) {
                pastikan_mac_unik_client(client, &binding.id, &mac).await?;
            }
        }
        client.remove("/queue/simple/remove", &q.id).await?;
    }
    Ok(())
}
