use super::{profiles::template_for_row, RouterOps};
use crate::{
    error::{AppError, AppResult},
    mikrotik::MtError,
    state::AppState,
    store,
};
use serde::{Deserialize, Serialize};
use tokio::time::{timeout_at, Instant};

#[derive(Deserialize)]
pub struct VoucherReq {
    /// Jumlah voucher yang dibuat.
    count: u32,
    /// Profil hotspot yang dipakai (wajib ada di router).
    profile: String,
    /// Prefix kode, mis. "VK" -> VK-8F2KQ9. Kosong = kode tanpa awalan.
    #[serde(default = "default_prefix")]
    prefix: String,
    /// Server hotspot (opsional, kosongkan = default).
    #[serde(default)]
    server: String,
    /// Komentar (mis. "Oktober 2026").
    #[serde(default)]
    comment: String,
    /// Batas perangkat hanya ada di profil, BUKAN di `/ip/hotspot/user`.
    /// Panjang kode acak setelah prefix (default 6).
    #[serde(default = "default_code_len")]
    code_len: u32,
    /// Jenis karakter kode: "kapital"/"campur" (huruf BESAR + angka, default),
    /// "huruf" (huruf besar saja), atau "angka" (digit saja).
    #[serde(default = "default_code_type")]
    code_type: String,
    /// true (default) = sandi sama dengan username; false = sandi acak berbeda.
    #[serde(default = "default_same_password")]
    same_password: bool,
}

pub fn default_prefix() -> String {
    "VK".into()
}

pub fn default_code_len() -> u32 {
    6
}

pub fn default_code_type() -> String {
    "campur".into()
}

pub fn default_same_password() -> bool {
    true
}

/// Satu voucher hasil pembuatan.
#[derive(Debug, Serialize)]
pub struct Voucher {
    pub id: String,
    pub name: String,
    pub password: String,
}

/// Balasan pembuatan voucher sekaligus.
#[derive(Debug, Serialize)]
pub struct VoucherBatch {
    pub ok: bool,
    pub profile: String,
    pub requested: usize,
    pub count: usize,
    pub vouchers: Vec<Voucher>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<VoucherFailure>,
}

#[derive(Debug, Serialize)]
pub struct VoucherFailure {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unconfirmed_code: Option<String>,
    /// Machine key untuk UI. Pesan lama tetap ada untuk klien lama.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub i18n: Option<serde_json::Value>,
}

/// Pasangan username+sandi satu voucher. `prefix` kosong = tanpa awalan.
/// `same_password` = sandi sama dengan username; bila false sandi diacak
/// ulang (awalan tetap dipakai bila ada).
pub(crate) fn pair_voucher(
    prefix: &str,
    code_len: u32,
    jenis: &str,
    same_password: bool,
) -> (String, String) {
    let kode = random_code(code_len.clamp(4, 12) as usize, jenis);
    let name = if prefix.is_empty() {
        kode
    } else {
        format!("{prefix}-{kode}")
    };
    let password = if same_password {
        name.clone()
    } else {
        let raw = random_code(code_len.clamp(4, 12) as usize, jenis);
        if prefix.is_empty() {
            raw
        } else {
            format!("{prefix}-{raw}")
        }
    };
    (name, password)
}

/// Limit yang disalin dari meta profil ke setiap voucher baru: masa aktif
/// (`validity` -> `limit-uptime`) dan kuota bytes (`limit-bytes-*`).
pub(crate) fn limit_dari_meta(m: &store::ProfileMeta) -> Vec<(&'static str, String)> {
    let mut limits: Vec<(&'static str, String)> = Vec::new();
    if let Some(v) = &m.validity {
        if !v.trim().is_empty() {
            limits.push(("limit-uptime", v.trim().to_string()));
        }
    }
    if let Some(v) = m.limit_bytes_total {
        limits.push(("limit-bytes-total", v.to_string()));
    }
    if let Some(v) = m.limit_bytes_down {
        limits.push(("limit-bytes-in", v.to_string()));
    }
    if let Some(v) = m.limit_bytes_up {
        limits.push(("limit-bytes-out", v.to_string()));
    }
    limits
}

pub(crate) fn validate_count(req: &VoucherReq) -> AppResult<()> {
    if req.count == 0 || req.count > 40 {
        return Err(AppError::validation("jumlah voucher harus 1\u{2013}40"));
    }

    Ok(())
}

pub(crate) fn demo(req: VoucherReq) -> AppResult<VoucherBatch> {
    let profile = req.profile.trim().to_string();
    if profile.is_empty() {
        return Err(AppError::validation("profil voucher wajib diisi"));
    }
    let prefix = req.prefix.trim().to_uppercase();
    let jenis = req.code_type.trim().to_lowercase();
    let pakai_sandi_sama = req.same_password;
    let mut vouchers = Vec::with_capacity(req.count as usize);
    for _ in 0..req.count {
        let (code, sandi) = pair_voucher(&prefix, req.code_len, &jenis, pakai_sandi_sama);
        vouchers.push(Voucher {
            id: String::new(),
            name: code,
            password: sandi,
        });
    }
    Ok(VoucherBatch {
        ok: true,
        profile,
        requested: req.count as usize,
        count: vouchers.len(),
        vouchers,
        failure: None,
    })
}

pub(crate) async fn batch(
    state: &AppState,
    id: &str,
    req: VoucherReq,
    client: &mut impl RouterOps,
    deadline: Instant,
) -> AppResult<VoucherBatch> {
    let profile = req.profile.trim().to_string();
    let prefix = req.prefix.trim().to_uppercase();
    let jenis = req.code_type.trim().to_lowercase();
    let pakai_sandi_sama = req.same_password;
    let batch_timeout = || AppError::router_timeout("Batas waktu pembuatan batch voucher tercapai");
    let rows = timeout_at(
        deadline,
        client.read("/ip/hotspot/user/profile/print", &[("?name", &profile)]),
    )
    .await
    .map_err(|_| batch_timeout())??;
    let row = rows
        .iter()
        .find(|r| r.get("name") == Some(profile.as_str()))
        .ok_or_else(|| AppError::not_found("Profil voucher tidak ditemukan"))?;
    let (template, pending) = template_for_row(state, id, row, &mut None)?;
    if pending {
        return Err(AppError::validation("Buka Profil Pengguna dan simpan limit uptime dan kuota profil ini sebelum membuat voucher"));
    }
    let limits = limit_dari_meta(&template);
    let mut vouchers = Vec::with_capacity(req.count as usize);
    let mut failure = None;
    for _ in 0..req.count {
        if Instant::now() >= deadline {
            let error = batch_timeout();
            if vouchers.is_empty() {
                return Err(error);
            }
            failure = Some(VoucherFailure {
                message: error.message().to_string(),
                unconfirmed_code: None,
                i18n: Some(serde_json::json!({
                    "key": "voucher.partial",
                    "params": {
                        "ok": vouchers.len(),
                        "fail": req.count as usize - vouchers.len()
                    }
                })),
            });
            break;
        }
        let (code, sandi) = pair_voucher(&prefix, req.code_len, &jenis, pakai_sandi_sama);
        let mut params: Vec<(&str, &str)> = vec![
            ("name", code.as_str()),
            ("password", sandi.as_str()),
            ("profile", profile.as_str()),
        ];
        if !req.server.trim().is_empty() {
            params.push(("server", req.server.trim()));
        }
        if !req.comment.trim().is_empty() {
            params.push(("comment", req.comment.trim()));
        }
        for (k, v) in &limits {
            params.push((k, v.as_str()));
        }

        let result = timeout_at(deadline, client.add("/ip/hotspot/user/add", &params)).await;
        let (error, unconfirmed) = match result {
            Ok(Ok(id)) => {
                vouchers.push(Voucher {
                    id,
                    name: code,
                    password: sandi,
                });
                continue;
            }
            Ok(Err(error)) => {
                // RouterOS bisa menyimpan voucher sebelum koneksi terputus.
                let unconfirmed = !matches!(error, MtError::Trap(_));
                (AppError::from(error), unconfirmed)
            }
            Err(_) => (batch_timeout(), true),
        };

        let error = error.with_context(format!("Pembuatan voucher {code} terhenti"));
        if vouchers.is_empty() && !unconfirmed {
            return Err(error);
        }
        failure = Some(VoucherFailure {
            message: error.message().to_string(),
            unconfirmed_code: unconfirmed.then_some(code),
            i18n: Some(serde_json::json!({
                "key": "voucher.partial",
                "params": {
                    "ok": vouchers.len(),
                    "fail": req.count as usize - vouchers.len()
                }
            })),
        });
        break;
    }
    Ok(VoucherBatch {
        ok: failure.is_none(),
        profile,
        requested: req.count as usize,
        count: vouchers.len(),
        vouchers,
        failure,
    })
}

/// Kode acak sesuai jenis: "angka" (2-9), "huruf" (kapital saja), "kapital"
/// (kapital + angka), atau "campur" (default, sama dengan kapital) - selalu
/// tanpa karakter membingungkan (0/O/1/I).
pub fn random_code(len: usize, jenis: &str) -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};

    const ANGKA: &[u8] = b"23456789";
    const HURUF: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
    const KAPITAL: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let alfabet: &[u8] = match jenis {
        "angka" => ANGKA,
        "huruf" => HURUF,
        _ => KAPITAL,
    };
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
        ^ RandomState::new().build_hasher().finish();

    let mut out = String::with_capacity(len);
    for _ in 0..len {
        // xorshift64* - cukup untuk kode voucher lokal
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        out.push(alfabet[(seed % alfabet.len() as u64) as usize] as char);
    }
    out
}
