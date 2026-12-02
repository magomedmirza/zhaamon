use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use crate::{
    error::{AppError, AppJson, AppResult},
    handlers::{
        demo,
        helpers::{created, mt_add, mt_delete, mt_list, mt_set, ok, Created, OkResponse},
    },
    mikrotik::RosBool,
    state::AppState,
};

use super::handlers::{
    ada_limit, daftar_queue_binding, hapus_limit, pasang_limit, periksa_target_legacy,
};
use super::helpers::{
    alamat_ip_berarti, alamat_ip_valid, max_limit, pastikan_mac_unik, queue_tunggal,
    target_untuk_binding,
};
use super::rules::{mac_normal, mac_untuk_queue, BINDING_WRITE};
use super::{nama_queue, tag_queue, BindingRow, IpBindingReq};

/// Tambah IP binding (bypassed = gratis, blocked = tolak).
pub async fn create_ip_binding(
    State(state): State<AppState>,
    Path(id): Path<String>,
    AppJson(req): AppJson<IpBindingReq>,
) -> AppResult<Json<Created>> {
    let _guard = BINDING_WRITE.lock().await;
    let mac = mac_normal(&req.mac);
    if let Some(mac) = mac.as_deref() {
        pastikan_mac_unik(&state, &id, "", mac).await?;
    }
    let binding_mac = mac.as_deref().unwrap_or_else(|| req.mac.trim());
    let limit = if ada_limit(&req.limit_down, &req.limit_up) {
        let mac = mac_untuk_queue(&req.mac)?;
        let max = max_limit(&req.limit_down, &req.limit_up)?;
        let target = target_untuk_binding(&state, &id, &req.address, &mac).await?;
        Some((mac, target, max))
    } else {
        None
    };

    if crate::handlers::demo::is_demo(&id) {
        let new_id = demo::next_demo_id("b");
        let isi = |v: &str, fallback: &str| {
            let v = v.trim();
            if v.is_empty() {
                fallback.to_string()
            } else {
                v.to_string()
            }
        };
        demo::demo_bindings().push(BindingRow {
            id: new_id.clone(),
            mac: isi(binding_mac, "-"),
            address: isi(&req.address, "-"),
            binding_type: req.binding_type.clone(),
            server: "all".into(),
            comment: req.comment.trim().to_string(),
            disabled: RosBool::NO,
            limit_down: None,
            limit_up: None,
            ip_aktif: None,
        });
        if let Some((mac, target, max)) = limit {
            if let Err(e) =
                pasang_limit(&state, &id, &new_id, &mac, &target, RosBool::NO, &max).await
            {
                demo::demo_bindings().retain(|row| row.id != new_id);
                return Err(e);
            }
        }
        return Ok(created(new_id));
    }
    let mut params: Vec<(&str, &str)> = vec![("type", req.binding_type.as_str())];
    if !binding_mac.is_empty() {
        params.push(("mac-address", binding_mac));
    }
    if !req.address.trim().is_empty() {
        params.push(("address", req.address.trim()));
    }
    if !req.comment.trim().is_empty() {
        params.push(("comment", req.comment.trim()));
    }
    let new_id = mt_add(&state, &id, "/ip/hotspot/ip-binding/add", &params).await?;
    if let Some((mac, target, max)) = limit {
        if let Err(e) = pasang_limit(&state, &id, &new_id, &mac, &target, RosBool::NO, &max).await {
            // Queue ditolak router (mis. target MAC tidak didukung) -> jangan
            // tinggalkan binding setengah jadi.
            let _ = mt_delete(&state, &id, "/ip/hotspot/ip-binding/remove", &new_id).await;
            return Err(e);
        }
    }
    Ok(created(new_id))
}

#[derive(Deserialize, Default)]
pub struct IpBindingUpdate {
    /// `"yes"`/`"no"` (atau `true`/`false`) - nilai lain ditolak 422.
    #[serde(default)]
    disabled: Option<RosBool>,
    /// Field binding yang boleh diubah. `None` = biarkan nilai lama;
    /// `Some("")` = kosongkan (khusus `address` dan `comment`).
    #[serde(default)]
    mac: Option<String>,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    binding_type: Option<String>,
    #[serde(default)]
    comment: Option<String>,
}

pub(crate) fn binding_type_valid(v: &str) -> bool {
    matches!(v, "regular" | "bypassed" | "blocked")
}

pub(crate) async fn binding_row(
    state: &AppState,
    rid: &str,
    bid: &str,
) -> AppResult<Option<BindingRow>> {
    if crate::handlers::demo::is_demo(rid) {
        return Ok(demo::demo_bindings().iter().find(|b| b.id == bid).cloned());
    }
    Ok(
        mt_list::<BindingRow>(state, rid, "/ip/hotspot/ip-binding/print")
            .await?
            .0
            .into_iter()
            .find(|b| b.id == bid),
    )
}

/// Ubah IP binding (aktif/nonaktifkan, MAC, alamat, tipe, komentar).
pub async fn update_ip_binding(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
    AppJson(req): AppJson<IpBindingUpdate>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    let lama = binding_row(&state, &id, &bid)
        .await?
        .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;

    let nilai = |baru: Option<&str>, lama: &str, kosongkan: bool| -> String {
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
    };
    let mac = nilai(req.mac.as_deref(), &lama.mac, false);
    let mac = mac_normal(&mac).unwrap_or(mac);
    let address_mentah = nilai(req.address.as_deref(), &lama.address, true);
    let address_mentah = if address_mentah == "-" {
        String::new()
    } else {
        address_mentah
    };
    // `0.0.0.0`, `::`, dsb. bukan alamat statis - itu cara RouterOS menandai
    // binding MAC-only. Perlakukan seperti kosong supaya target diambil dari
    // host hotspot (auto-sync), bukan malah membatasi seluruh pelanggan.
    let address = if alamat_ip_berarti(&address_mentah) {
        address_mentah
    } else {
        String::new()
    };
    let binding_type = nilai(req.binding_type.as_deref(), &lama.binding_type, false);
    let comment = nilai(req.comment.as_deref(), &lama.comment, true);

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
    let update_target = req.address.is_some() || req.mac.is_some();
    let queues = if update_target || req.disabled.is_some() {
        daftar_queue_binding(&state, &id).await?
    } else {
        Vec::new()
    };
    let queue = queue_tunggal(&queues, &bid, &lama.mac)?;
    if let Some(q) = queue.filter(|q| q.comment == tag_queue(&bid)) {
        let target_lama = target_untuk_binding(&state, &id, &lama.address, &lama.mac).await?;
        periksa_target_legacy(Some(q), &bid, &target_lama)?;
    }
    let mut tag_baru = None;
    let mut nama_baru = None;
    if !mac.eq_ignore_ascii_case(&lama.mac) {
        if let Some(mac) = mac_normal(&mac) {
            pastikan_mac_unik(&state, &id, &bid, &mac).await?;
        }
        if let Some(q) = queue {
            let mac_baru = mac_untuk_queue(&mac)?;
            if let Some(other) = queue_tunggal(&queues, &bid, &mac_baru)? {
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
        }
    }
    if let Some(q) = queue {
        if let Some(mac_lama) = mac_normal(&lama.mac) {
            if q.comment.eq_ignore_ascii_case(&tag_queue(&mac_lama)) {
                pastikan_mac_unik(&state, &id, &bid, &mac_lama).await?;
            }
        }
    }
    let target = if update_target && queue.is_some() {
        Some(target_untuk_binding(&state, &id, &address, &mac).await?)
    } else {
        None
    };

    if crate::handlers::demo::is_demo(&id) {
        if let Some(row) = demo::demo_bindings().iter_mut().find(|b| b.id == bid) {
            if req.mac.is_some() {
                row.mac = mac.clone();
            }
            if req.address.is_some() {
                row.address = if address.is_empty() {
                    "-".into()
                } else {
                    address.clone()
                };
            }
            if req.binding_type.is_some() {
                row.binding_type = binding_type.clone();
            }
            if req.comment.is_some() {
                row.comment = comment.clone();
            }
            if req.disabled.is_some() {
                row.disabled = disabled;
            }
        }
    } else {
        let mut params: Vec<(&str, &str)> = Vec::new();
        if req.mac.is_some() {
            params.push(("mac-address", mac.as_str()));
        }
        if req.address.is_some() {
            // RouterOS menolak string kosong untuk `address`. `0.0.0.0`
            // diterima sebagai "range" dan merupakan nilai default binding
            // MAC-only - kode lain sudah memperlakukannya sebagai kosong.
            params.push((
                "address",
                if address.is_empty() {
                    "0.0.0.0"
                } else {
                    address.as_str()
                },
            ));
        }
        if req.binding_type.is_some() {
            params.push(("type", binding_type.as_str()));
        }
        if req.comment.is_some() {
            params.push(("comment", comment.as_str()));
        }
        if req.disabled.is_some() {
            params.push(("disabled", disabled.as_str()));
        }
        if !params.is_empty() {
            mt_set(&state, &id, "/ip/hotspot/ip-binding/set", &bid, &params).await?;
        }
    }

    if let Some(q) = queue {
        if crate::handlers::demo::is_demo(&id) {
            if let Some(row) = demo::demo_binding_queues()
                .iter_mut()
                .find(|row| row.id == q.id)
            {
                if let Some(target) = target {
                    row.target = target;
                }
                if let Some(tag) = tag_baru {
                    row.comment = tag;
                }
                if let Some(nama) = nama_baru {
                    row.name = nama;
                }
                if req.disabled.is_some() {
                    row.disabled = disabled;
                }
            }
        } else {
            let mut params = Vec::new();
            if let Some(target) = target.as_deref() {
                params.push(("target", target));
            }
            if req.disabled.is_some() {
                params.push(("disabled", disabled.as_str()));
            }
            if let Some(tag) = tag_baru.as_deref() {
                params.push(("comment", tag));
            }
            if let Some(name) = nama_baru.as_deref() {
                params.push(("name", name));
            }
            mt_set(&state, &id, "/queue/simple/set", &q.id, &params)
                .await
                .map_err(|e| {
                    e.with_context("Binding telah diubah, tetapi queue limit gagal diperbarui")
                })?;
        }
    }

    Ok(ok())
}

pub async fn delete_ip_binding(
    State(state): State<AppState>,
    Path((id, bid)): Path<(String, String)>,
) -> AppResult<Json<OkResponse>> {
    let _guard = BINDING_WRITE.lock().await;
    // Bersihkan queue dulu - setelah binding hilang, tag-nya tidak bisa dicari
    // lagi dari daftar binding.
    let binding = binding_row(&state, &id, &bid)
        .await?
        .ok_or_else(|| AppError::not_found("IP binding tidak ditemukan"))?;
    hapus_limit(&state, &id, &binding).await?;
    if crate::handlers::demo::is_demo(&id) {
        demo::demo_bindings().retain(|b| b.id != bid);
        return Ok(ok());
    }
    mt_delete(&state, &id, "/ip/hotspot/ip-binding/remove", &bid).await?;
    Ok(ok())
}
