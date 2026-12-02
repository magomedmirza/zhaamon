use crate::{
    error::{AppError, AppResult},
    handlers::devices::HostRow,
};

/// Terima angka Mbps dari UI -> format rate RouterOS (`10` -> `"10M"`).
/// Menolak kosong, bukan angka, dan nilai <= 0 supaya RouterOS tidak mengisi
/// `max-limit` dengan nilai yang membingungkan.
pub(crate) fn mbps_ke_teks(v: &str, label: &str) -> AppResult<String> {
    let s = v.trim();
    let n: f64 = s.parse().map_err(|_| {
        AppError::validation(format!("{label} harus angka Mbps (mis. 10 atau 2.5)"))
    })?;
    if !n.is_finite() || n <= 0.0 {
        return Err(AppError::validation(format!(
            "{label} harus lebih dari 0 Mbps"
        )));
    }
    Ok(format!("{n}M"))
}

/// Susun `max-limit` RouterOS dari dua field Mbps.
///
/// PENTING: RouterOS membaca `max-limit` sebagai **upload/download** dari sisi
/// target (lihat manual Simple Queue), sedangkan form kita menampilkan
/// download lebih dulu. Urutannya sengaja dibalik di sini.
pub(crate) fn max_limit(down: &str, up: &str) -> AppResult<String> {
    Ok(format!(
        "{}/{}",
        mbps_ke_teks(up, "Upload")?,
        mbps_ke_teks(down, "Download")?
    ))
}

/// Ubah satu nilai rate RouterOS menjadi Mbps angka.
///
/// RouterOS bisa menulis `10M`, `512k`, `5000000` (bps), atau `5Mb`. Semua
/// dikonversi ke Mbps supaya UI tidak menampilkan `5000000 Mbps`.
fn rate_ke_mbps(v: &str) -> Option<String> {
    let s = v.trim();
    let s = s.strip_suffix('b').unwrap_or(s);
    let (angka, faktor) = if let Some(a) = s.strip_suffix('M').or_else(|| s.strip_suffix('m')) {
        (a, 1.0)
    } else if let Some(a) = s.strip_suffix('G').or_else(|| s.strip_suffix('g')) {
        (a, 1_000.0)
    } else if let Some(a) = s.strip_suffix('K').or_else(|| s.strip_suffix('k')) {
        (a, 0.001)
    } else {
        (s, 0.000_001)
    };
    let n: f64 = angka.parse().ok()?;
    if !n.is_finite() || n <= 0.0 {
        return None;
    }
    let mbps = n * faktor;
    let mut teks = format!("{mbps:.6}");
    while teks.contains('.') && teks.ends_with('0') {
        teks.pop();
    }
    if teks.ends_with('.') {
        teks.pop();
    }
    if teks.is_empty() || teks == "0" {
        None
    } else {
        Some(teks)
    }
}

/// Balikkan `max-limit` RouterOS ke `(download, upload)` dalam Mbps.
pub(crate) fn pecah_limit(v: &str) -> (Option<String>, Option<String>) {
    let mut bagian = v.split('/');
    match (bagian.next(), bagian.next()) {
        (Some(up), Some(down)) => (rate_ke_mbps(down), rate_ke_mbps(up)),
        _ => (None, None),
    }
}

/// Alamat yang bisa dipakai sebagai target. RouterOS kadang mengisi MAC-only
/// binding dengan `0.0.0.0`/`0.0.0.0/0` - itu berarti "semua IP", bukan IP
/// statis. Memakainya sebagai target queue bisa membatasi seluruh pelanggan.
pub(crate) fn alamat_ip_berarti(v: &str) -> bool {
    let ip = v.trim();
    if ip.is_empty() || ip == "-" {
        return false;
    }
    let pokok = ip.split('/').next().unwrap_or("");
    let unspecified_v4 = pokok
        .parse::<std::net::Ipv4Addr>()
        .map(|a| a.is_unspecified())
        .unwrap_or(false);
    let unspecified_v6 = pokok
        .parse::<std::net::Ipv6Addr>()
        .map(|a| a.is_unspecified())
        .unwrap_or(false);
    !unspecified_v4 && !unspecified_v6
}

/// Ubah satu alamat IP menjadi `target` simple queue yang valid di RouterOS 7:
/// IPv4 telanjang dapat `/32`, IPv6 `/128`. MAC ditolak lebih awal dengan pesan
/// yang bisa dibaca user, daripada meneruskan `!trap` panjang dari router.
pub(crate) fn target_ip(address: &str) -> AppResult<String> {
    let ip = address.trim();
    if !alamat_ip_berarti(ip) {
        return Err(AppError::validation("Alamat IP belum tersedia"));
    }
    if ip.contains('/') {
        return Ok(ip.to_string());
    }
    if ip.parse::<std::net::Ipv6Addr>().is_ok() {
        return Ok(format!("{ip}/128"));
    }
    if ip.contains(':') {
        return Err(AppError::validation(
            "RouterOS tidak menerima MAC sebagai target simple queue. Isi Alamat IP pada binding.",
        ));
    }
    Ok(format!("{ip}/32"))
}

pub(crate) fn alamat_ip_valid(v: &str) -> bool {
    if !alamat_ip_berarti(v) {
        return false;
    }
    let ip = v.trim().split('/').next().unwrap_or("");
    ip.parse::<std::net::Ipv4Addr>().is_ok() || ip.parse::<std::net::Ipv6Addr>().is_ok()
}

/// Cari IP hotspot untuk MAC dari daftar host yang sudah dibaca sekali.
pub(crate) fn ip_host_dari_daftar(hosts: &[HostRow], mac: &str) -> Option<String> {
    let mac = mac.trim();
    if mac.is_empty() || mac == "-" {
        return None;
    }
    hosts
        .iter()
        .find(|h| h.mac.trim().eq_ignore_ascii_case(mac) && alamat_ip_valid(&h.address))
        .map(|h| h.address.trim().to_string())
}

pub(crate) fn ip_perangkat(
    hosts: &[HostRow],
    sessions: &[crate::handlers::users::ActiveRow],
    mac: &str,
) -> Option<String> {
    let mac = super::bindings::mac_normal(mac)?;
    ip_host_dari_daftar(hosts, &mac).or_else(|| {
        sessions
            .iter()
            .find(|session| session.mac.eq_ignore_ascii_case(&mac) && alamat_ip_valid(&session.ip))
            .map(|session| session.ip.clone())
    })
}
