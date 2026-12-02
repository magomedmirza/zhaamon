use super::{tersembunyi, UserReq};
use crate::services::users::{user_params, valid_uptime};

/// `default-trial` dan `default` bawaan RouterOS disembunyikan dari semua
/// alur UI - hanya nama persis yang cocok (user biasa tidak boleh hilang).
#[test]
fn user_bawaan_disembunyikan() {
    assert!(tersembunyi("default-trial"));
    assert!(tersembunyi("default"));
    assert!(!tersembunyi("VK-ABC123"));
    assert!(!tersembunyi("default-trial2"), "hanya nama persis");
    assert!(!tersembunyi("default2"), "hanya nama persis");
    assert!(!tersembunyi(""));
}

#[test]
fn uptime_dikenal() {
    for s in [
        "30m",
        "2h30m",
        "1d",
        "2w",
        "1d02:03:04",
        "02:03:04",
        "45s",
        "1W2D3H",
    ] {
        assert!(valid_uptime(s), "{s} seharusnya valid");
    }
}

#[test]
fn uptime_ditolak() {
    // Validator bersifat kasar: menolak yang jelas salah (huruf asing,
    // spasi, tanpa angka). Sisanya biar RouterOS yang menilai.
    for s in ["", "abc", "2x", "10 jam", "1h 30m", "m", "::", "-5m"] {
        assert!(!valid_uptime(s), "{s} seharusnya ditolak");
    }
}

/// Rate limit & shared-users hanya ada di PROFIL - jangan dikirim ke
/// `/ip/hotspot/user` (router menolak 400 "unknown parameter").
#[test]
fn params_tanpa_limit_profil() {
    let isi = UserReq {
        name: "TEST001".into(),
        ..Default::default()
    };
    let p = user_params(&isi).expect("harus valid");
    assert!(
        !p.iter().any(|(k, _)| k == "rate-limit"),
        "rate-limit bukan param user"
    );
    assert!(
        !p.iter().any(|(k, _)| k == "shared-users"),
        "shared-users bukan param user"
    );
    assert!(p.contains(&("name".into(), "TEST001".into())));

    // Yang SAH di user: limit-uptime & limit-bytes-*.
    let sah = UserReq {
        name: "a".into(),
        limit_uptime: Some("2h".into()),
        limit_bytes_total: Some(5242880),
        limit_bytes_down: Some(1048576),
        limit_bytes_up: Some(2097152),
        ..Default::default()
    };
    let p = user_params(&sah).expect("harus valid");
    for k in [
        "limit-uptime",
        "limit-bytes-total",
        "limit-bytes-in",
        "limit-bytes-out",
    ] {
        assert!(p.iter().any(|(x, _)| x == k), "{k} harus terkirim");
    }
}

/// Komentar kosong harus bisa dikirim untuk menghapus ZHAAEXP lama saat
/// user expired diaktifkan ulang; `None` berarti jangan ubah komentar.
#[test]
fn komentar_bisa_dikosongkan() {
    let kosong = UserReq {
        name: "X".into(),
        comment: Some("".into()),
        ..Default::default()
    };
    let p = user_params(&kosong).expect("harus valid");
    assert!(
        p.contains(&("comment".into(), "".into())),
        "komentar kosong harus terkirim"
    );

    let tidak_diubah = UserReq {
        name: "X".into(),
        ..Default::default()
    };
    let p = user_params(&tidak_diubah).expect("harus valid");
    assert!(
        !p.iter().any(|(k, _)| k == "comment"),
        "None tidak boleh mengubah komentar"
    );
}
