//! Ubah IP binding pada satu koneksi RouterOS.
//!
//! Semua baca dan tulis dikerjakan pada koneksi yang sama. Sebelumnya satu
//! aksi membuka beberapa TCP + login berurutan; pada router kelas kecil tiap
//! connect/login hampir satu detik, sehingga aksi terasa lambat konsisten.

use crate::{
    error::{AppError, AppResult},
    handlers::demo,
    mikrotik::{Client, RosBool},
    state::AppState,
};

use super::handlers::periksa_target_legacy;
use super::helpers::{
    alamat_ip_berarti, alamat_ip_valid, baris_binding, baris_queue, pastikan_mac_unik,
    pastikan_mac_unik_client, queue_tunggal, target_untuk_binding, target_untuk_binding_client,
};
use super::mutate::{binding_type_valid, IpBindingUpdate};
use super::rules::{mac_normal, mac_untuk_queue, nama_queue, tag_queue};
use super::BindingRow;

/// Nilai binding hasil gabungan data lama dan permintaan update.
struct Nilai {
    mac: String,
    address: String,
    binding_type: String,
    comment: String,
    disabled: RosBool,
    mac_berubah: bool,
}

fn nilai_field(baru: Option<&str>, lama: &str, kosongkan: bool) -> String {
    match baru {
        Some(v) => {
            let v = v.trim();
            if v.is_empty() && !kosongkan {
                lama.trim().to_string()
            } else {
                v.to_string()
            }
        }
        None => lama.trim().to_string(),
    }
}

/// Gabungkan field yang dikirim dengan nilai binding lama, lalu validasi.
fn hitung(lama: &BindingRow, req: &IpBindingUpdate) -> AppResult<Nilai> {
    let mac = nilai_field(req.mac.as_deref(), &lama.mac, false);
    let mac = mac_normal(&mac).unwrap_or(mac);
    let address_mentah = nilai_field(req.address.as_deref(), &lama.address, true);
    let address_mentah = if address_mentah == "-" {
        String::new()
    } else {
        address_mentah
    };
    // `0.0.0.0`, `::`, dsb. bukan alamat statis - itu cara RouterOS menandai
    // binding MAC-only. Perlakukan seperti kosong supaya target diambil dari
    // host hotspot (auto-sync), bukan membatasi seluruh pelanggan.
    let address = if alamat_ip_berarti(&address_mentah) {
        address_mentah
    } else {
        String::new()
    };
    let binding_type = nilai_field(req.binding_type.as_deref(), &lama.binding_type, false);
    let comment = nilai_field(req.comment.as_deref(), &lama.comment, true);

    if mac.is_empty() {
        return Err(AppError::validation("MAC address wajib diisi."));
    }
    if !address.is_empty() && !alamat_ip_valid(&address) {
        return Err(AppError::validation(
            "Alamat IP tidak valid. Isi IP/IP CIDR, atau kosongkan untuk memakai IP dari MAC.",
        ));
    }
    if !binding_type_valid(&binding_type) {
        return Err(AppError::validation(
            "Tipe binding harus regular, bypassed, atau blocked.",
        ));
    }
    let disabled = req.disabled.unwrap_or(lama.disabled);
    let mac_berubah = !mac.eq_ignore_ascii_case(&lama.mac);
    Ok(Nilai {
        mac,
        address,
        binding_type,
        comment,
        disabled,
        mac_berubah,
    })
}

/// Perubahan queue limit yang harus ditulis setelah binding diperbarui.
struct RencanaQueue {
    queue_id: String,
    target: Option<String>,
    tag_baru: Option<String>,
    nama_baru: Option<String>,
    disabled_berubah: bool,
}

/// Hitung tag/nama queue baru untuk MAC yang berubah. Murni, tanpa I/O.
fn rencana_tag_nama(
    queues: &[super::BindingQueueRow],
    q: &super::BindingQueueRow,
    bid: &str,
    lama: &BindingRow,
    nilai: &Nilai,
) -> AppResult<(Option<String>, Option<String>)> {
    let mut tag_baru = None;
    let mut nama_baru = None;
    if !nilai.mac_berubah {
        return Ok((tag_baru, nama_baru));
    }
    let mac_baru = mac_untuk_queue(&nilai.mac)?;
    if let Some(other) = queue_tunggal(queues, bid, &mac_baru)? {
        if other.id != q.id {
            return Err(AppError::conflict("MAC baru sudah memiliki queue limit"));
        }
    }
    if let Some(mac_lama) = mac_normal(&lama.mac) {
        if q.comment.eq_ignore_ascii_case(&tag_queue(&mac_lama)) {
            tag_baru = Some(tag_queue(&mac_baru));
            if q.name == nama_queue(&mac_lama) {
                let nama = nama_queue(&mac_baru);
                if queues
                    .iter()
                    .any(|other| other.id != q.id && other.name == nama)
                {
                    return Err(AppError::conflict(
                        "Nama queue untuk MAC baru sudah dipakai",
                    ));
                }
                nama_baru = Some(nama);
            }
        }
    }
    Ok((tag_baru, nama_baru))
}

/// Rencana queue versi non-demo, memakai koneksi yang sudah dibuka.
async fn rencana_queue_client(
    client: &mut Client,
    bid: &str,
    lama: &BindingRow,
    nilai: &Nilai,
    req: &IpBindingUpdate,
) -> AppResult<Option<RencanaQueue>> {
    let update_target = req.address.is_some() || req.mac.is_some();
    let perlu_queue = update_target || req.disabled.is_some();
    let queues = if perlu_queue {
        baris_queue(client).await?
    } else {
        Vec::new()
    };
    let q = if perlu_queue {
        queue_tunggal(&queues, bid, &lama.mac)?
    } else {
        None
    };
    if let Some(q) = q {
        if q.comment == tag_queue(bid) {
            let target_lama = target_untuk_binding_client(client, &lama.address, &lama.mac).await?;
            periksa_target_legacy(Some(q), bid, &target_lama)?;
        }
    }
    if nilai.mac_berubah {
        if let Some(mac) = mac_normal(&nilai.mac) {
            pastikan_mac_unik_client(client, bid, &mac).await?;
        }
    }
    let Some(q) = q else {
        return Ok(None);
    };
    let (tag_baru, nama_baru) = rencana_tag_nama(&queues, q, bid, lama, nilai)?;
    if let Some(mac_lama) = mac_normal(&lama.mac) {
        if q.comment.eq_ignore_ascii_case(&tag_queue(&mac_lama)) {
            pastikan_mac_unik_client(client, bid, &mac_lama).await?;
        }
    }
    let target = if update_target {
        Some(target_untuk_binding_client(client, &nilai.address, &nilai.mac).await?)
    } else {
        None
    };
    Ok(Some(RencanaQueue {
        queue_id: q.id.clone(),
        target,
        tag_baru,
        nama_baru,
        disabled_berubah: req.disabled.is_some(),
    }))
}

/// Rencana queue versi demo (tanpa koneksi).
async fn rencana_queue_demo(
    state: &AppState,
    rid: &str,
    bid: &str,
    lama: &BindingRow,
    nilai: &Nilai,
    req: &IpBindingUpdate,
) -> AppResult<Option<RencanaQueue>> {
    let update_target = req.address.is_some() || req.mac.is_some();
    let perlu_queue = update_target || req.disabled.is_some();
    let queues = if perlu_queue {
        demo::demo_binding_queues().clone()
    } else {
        Vec::new()
    };
    let q = if perlu_queue {
        queue_tunggal(&queues, bid, &lama.mac)?
    } else {
        None
    };
    if let Some(q) = q {
        if q.comment == tag_queue(bid) {
            let target_lama = target_untuk_binding(state, rid, &lama.address, &lama.mac).await?;
            periksa_target_legacy(Some(q), bid, &target_lama)?;
        }
    }
    if nilai.mac_berubah {
        if let Some(mac) = mac_normal(&nilai.mac) {
            pastikan_mac_unik(state, rid, bid, &mac).await?;
        }
    }
    let Some(q) = q else {
        return Ok(None);
    };
    let (tag_baru, nama_baru) = rencana_tag_nama(&queues, q, bid, lama, nilai)?;
    if let Some(mac_lama) = mac_normal(&lama.mac) {
        if q.comment.eq_ignore_ascii_case(&tag_queue(&mac_lama)) {
            pastikan_mac_unik(state, rid, bid, &mac_lama).await?;
        }
    }
    let target = if update_target {
        Some(target_untuk_binding(state, rid, &nilai.address, &nilai.mac).await?)
    } else {
        None
    };
    Ok(Some(RencanaQueue {
        queue_id: q.id.clone(),
        target,
        tag_baru,
        nama_baru,
        disabled_berubah: req.disabled.is_some(),
    }))
}

/// Tulis perubahan binding lalu queue pada satu koneksi.
pub(crate) async fn update_ip_binding_client(
    client: &mut Client,
    bid: &str,
    req: &IpBindingUpdate,
) -> AppResult<()> {
    let lama = baris_binding(client)
        .await?
        .into_iter()
        .find(|b| b.id == bid)
        .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;
    let nilai = hitung(&lama, req)?;
    let rencana = rencana_queue_client(client, bid, &lama, &nilai, req).await?;

    let mut params: Vec<(&str, &str)> = Vec::new();
    if req.mac.is_some() {
        params.push(("mac-address", nilai.mac.as_str()));
    }
    if req.address.is_some() {
        // RouterOS menolak string kosong untuk `address`. `0.0.0.0` diterima
        // sebagai "range" dan merupakan nilai default binding MAC-only.
        params.push((
            "address",
            if nilai.address.is_empty() {
                "0.0.0.0"
            } else {
                nilai.address.as_str()
            },
        ));
    }
    if req.binding_type.is_some() {
        params.push(("type", nilai.binding_type.as_str()));
    }
    if req.comment.is_some() {
        params.push(("comment", nilai.comment.as_str()));
    }
    if req.disabled.is_some() {
        params.push(("disabled", nilai.disabled.as_str()));
    }
    if !params.is_empty() {
        client
            .set("/ip/hotspot/ip-binding/set", bid, &params)
            .await?;
    }

    if let Some(r) = rencana {
        let mut qparams = Vec::new();
        if let Some(target) = r.target.as_deref() {
            qparams.push(("target", target));
        }
        if r.disabled_berubah {
            qparams.push(("disabled", nilai.disabled.as_str()));
        }
        if let Some(tag) = r.tag_baru.as_deref() {
            qparams.push(("comment", tag));
        }
        if let Some(name) = r.nama_baru.as_deref() {
            qparams.push(("name", name));
        }
        client
            .set("/queue/simple/set", &r.queue_id, &qparams)
            .await
            .map_err(|e| {
                AppError::from(e)
                    .with_context("Binding telah diubah, tetapi queue limit gagal diperbarui")
            })?;
    }
    Ok(())
}

/// Versi demo: ubah data demo tanpa membuka koneksi.
pub(crate) async fn update_ip_binding_demo(
    state: &AppState,
    rid: &str,
    bid: &str,
    req: IpBindingUpdate,
) -> AppResult<()> {
    let lama = demo::demo_bindings()
        .iter()
        .find(|b| b.id == bid)
        .cloned()
        .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;
    let nilai = hitung(&lama, &req)?;
    let rencana = rencana_queue_demo(state, rid, bid, &lama, &nilai, &req).await?;

    if let Some(row) = demo::demo_bindings().iter_mut().find(|b| b.id == bid) {
        if req.mac.is_some() {
            row.mac = nilai.mac.clone();
        }
        if req.address.is_some() {
            row.address = if nilai.address.is_empty() {
                "-".into()
            } else {
                nilai.address.clone()
            };
        }
        if req.binding_type.is_some() {
            row.binding_type = nilai.binding_type.clone();
        }
        if req.comment.is_some() {
            row.comment = nilai.comment.clone();
        }
        if req.disabled.is_some() {
            row.disabled = nilai.disabled;
        }
    }

    if let Some(r) = rencana {
        if let Some(row) = demo::demo_binding_queues()
            .iter_mut()
            .find(|row| row.id == r.queue_id)
        {
            if let Some(target) = r.target {
                row.target = target;
            }
            if let Some(tag) = r.tag_baru {
                row.comment = tag;
            }
            if let Some(nama) = r.nama_baru {
                row.name = nama;
            }
            if r.disabled_berubah {
                row.disabled = nilai.disabled;
            }
        }
    }
    Ok(())
}
