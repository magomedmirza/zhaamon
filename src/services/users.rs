use super::RouterOps;
use crate::{
    error::{AppError, AppResult},
    mikrotik::RosBool,
};
use serde::Deserialize;

pub(crate) async fn name_taken(
    router: &mut impl RouterOps,
    name: &str,
    except: Option<&str>,
) -> AppResult<bool> {
    let rows = router.read("/ip/hotspot/user/print", &[]).await?;
    Ok(rows
        .iter()
        .any(|r| r.get_or("name", "") == name && except != Some(r.id())))
}

#[derive(Deserialize, Default)]
pub struct UserReq {
    #[serde(default)]
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) password: String,
    #[serde(default)]
    pub(crate) profile: String,
    /// `None` = tidak ubah komentar (berguna untuk update parsial).
    /// `Some("")` = hapus komentar (penting untuk reset ZHAAEXP agar on-login bisa tulis ulang).
    #[serde(default)]
    pub(crate) comment: Option<String>,
    /// `"yes"`/`"no"` (atau `true`/`false`) - nilai lain ditolak 422.
    #[serde(default)]
    pub(crate) disabled: Option<RosBool>,
    /// Durasi gaya RouterOS: `"30m"`, `"2h30m"`, `"1d"`, `"1d02:03:04"`.
    #[serde(default)]
    pub(crate) limit_uptime: Option<String>,
    #[serde(default)]
    pub(crate) limit_bytes_total: Option<u64>,
    #[serde(default)]
    pub(crate) limit_bytes_down: Option<u64>,
    #[serde(default)]
    pub(crate) limit_bytes_up: Option<u64>,
}

/// Validasi kasar durasi RouterOS sebelum dikirim - menolak input yang jelas
/// salah dengan 422, bukan meneruskan galat RouterOS yang membingungkan.
/// Format yang dikenal: `"30m"`, `"2h30m"`, `"1d"`, `"2w"`, `"1d02:03:04"`,
/// `"02:03:04"` (angka + satuan `w/d/h/m/s`, boleh berselang `:`).
pub(crate) fn valid_uptime(s: &str) -> bool {
    let mut ada_angka = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            ada_angka = true;
        } else if !"wdhmsWDHMS:".contains(c) {
            return false;
        }
    }
    ada_angka
}

/// Terjemah permintaan user -> parameter RouterOS (field kosong = tidak diatur).
/// Nama wajib sudah divalidasi pemanggil. Mengembalikan `Err` bila `limit-uptime`
/// diisi tapi formatnya tidak dikenal.
pub(crate) fn user_params(req: &UserReq) -> AppResult<Vec<(String, String)>> {
    let mut params: Vec<(String, String)> = Vec::new();
    if !req.name.trim().is_empty() {
        params.push(("name".into(), req.name.trim().to_string()));
    }
    if !req.password.is_empty() {
        params.push(("password".into(), req.password.clone()));
    }
    if !req.profile.trim().is_empty() {
        params.push(("profile".into(), req.profile.trim().to_string()));
    }
    // Komentar: jika dikirim, terapkan nilainya (trim; kosong = hapus).
    // Penting untuk alur ZHAAEXP - skrip on-login hanya menulis ZHAAEXP jika
    // komentar kosong, jadi user expired/terpakai harus bisa dibersihkan
    // komentarnya agar masa aktif baru bisa diterbitkan saat login ulang.
    if let Some(c) = &req.comment {
        params.push(("comment".into(), c.trim().to_string()));
    }
    // Catatan: `rate-limit` & `shared-users` TIDAK ADA di `/ip/hotspot/user`
    // (hanya di profil) - jangan dikirim atau router menolak 400.
    if let Some(disabled) = req.disabled {
        params.push(("disabled".into(), disabled.as_str().to_string()));
    }
    if let Some(v) = req.limit_uptime.as_deref().map(str::trim) {
        if !v.is_empty() {
            if !valid_uptime(v) {
                return Err(AppError::validation(
                    "format batas uptime tidak dikenal (contoh: 30m, 2h30m, 1d)",
                ));
            }
            params.push(("limit-uptime".into(), v.to_string()));
        }
    }
    if let Some(v) = req.limit_bytes_total {
        params.push(("limit-bytes-total".into(), v.to_string()));
    }
    if let Some(v) = req.limit_bytes_down {
        params.push(("limit-bytes-in".into(), v.to_string()));
    }
    if let Some(v) = req.limit_bytes_up {
        params.push(("limit-bytes-out".into(), v.to_string()));
    }
    Ok(params)
}
