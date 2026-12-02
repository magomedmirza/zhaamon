use axum::Json;

use super::*;
use crate::{
    handlers::devices::{INTERVAL_SYNC_LIMIT, NAMA_SYNC_LIMIT, SKEMA_SYNC_LIMIT},
    mikrotik::{FromRecord, Record, RosBool},
};

use super::scripts::script_params;
use super::setup::{demo_setup_zhaamon, ringkas_status};
use super::templates::voucher_source;

/// Baris scheduler dari router dipetakan lengkap (termasuk next-run).
#[test]
fn scheduler_row_dari_record() {
    let mut r = Record::new();
    r.insert(".id", "*2".into());
    r.insert("name", "ZhaaMon-Voucher-Expiry".into());
    r.insert("interval", "1m".into());
    r.insert(
        "on-event",
        "/system script run ZhaaMon-Voucher-Expiry".into(),
    );
    r.insert("run-count", "290".into());
    r.insert("next-run", "2026-10-21 14:29:21".into());
    r.insert("disabled", "false".into());
    let s = SchedulerRow::from_record(&r);
    assert_eq!(s.id, "*2");
    assert_eq!(s.interval, "1m");
    assert_eq!(s.next_run, "2026-10-21 14:29:21");
    // RouterOS melaporkan "false" untuk disabled -> flag NO (jadwal aktif).
    assert_eq!(s.disabled, RosBool::NO);
}

/// Field kosong tidak boleh bocor ke parameter router.
#[test]
fn script_params_hanya_field_terisi() {
    let req = ScriptReq {
        name: Some("  ".into()),
        source: Some(":log info \"halo\"\n".into()),
        policy: Some("".into()),
        disabled: Some(RosBool::YES),
    };
    let p = script_params(&req);
    let keys: Vec<&str> = p.iter().map(|(k, _)| k.as_str()).collect();
    assert!(!keys.contains(&"name"), "nama kosong tidak dikirim");
    assert!(!keys.contains(&"policy"), "policy kosong tidak dikirim");
    assert!(keys.contains(&"source"));
    assert!(keys.contains(&"disabled"));
    // Isi source dipertahankan persis (jangan trim trailing newline).
    assert!(p.iter().any(|(k, v)| k == "source" && v.ends_with('\n')));
}

// -- Pemasangan skema ZhaaMon ---------------------------------------------

/// `ringkas_status` harus mengenali script & jadwal dari NAMA-nya, bukan
/// dari urutan atau jumlah baris.
#[test]
fn ringkas_status_mengenali_skema() {
    let mut script = Record::new();
    script.insert(".id", "*7".into());
    script.insert("name", "ZhaaMon-Voucher-Expiry".into());
    let mut lain = Record::new();
    lain.insert("name", "backup-harian".into());

    let mut script_sync = Record::new();
    script_sync.insert("name", NAMA_SYNC_LIMIT.into());
    script_sync.insert("source", SKEMA_SYNC_LIMIT.into());
    let mut jadwal = Record::new();
    jadwal.insert("name", "ZhaaMon-Voucher-Expiry".into());
    jadwal.insert("interval", "1m".into());
    let mut jadwal_sync = Record::new();
    jadwal_sync.insert("name", NAMA_SYNC_LIMIT.into());
    jadwal_sync.insert("interval", INTERVAL_SYNC_LIMIT.into());

    let mut profil = Record::new();
    profil.insert("name", "PAKET-2K".into());
    profil.insert(
        "on-login",
        ":local d 6h\r\n:set ucomment \"ZHAAEXP=\"".into(),
    );
    let mut profil_kosong = Record::new();
    profil_kosong.insert("name", "default".into());
    profil_kosong.insert(
        "on-login",
        "# ZhaaMon profile v1 {\"comment\":\"ZHAAEXP= adalah penanda\"}\n".into(),
    );

    let s = ringkas_status(
        &[script.clone(), lain, script_sync],
        &[jadwal, jadwal_sync],
        &[profil, profil_kosong],
        true,
        "synchronized",
    );
    assert!(s.script_ada && s.jadwal_ada && s.terpasang);
    assert!(s.script_sync_ada && s.jadwal_sync_ada && s.sync_terpasang);
    assert!(s.ntp_siap);
    assert_eq!(s.profil_onlogin, 1, "hanya profil ber-on-login ZHAAEXP");
}

/// Pasang ulang di demo harus menghasilkan script ke-4 (sync limit).
#[test]
fn demo_setup_memasang_sync_limit() {
    let hasil = demo_setup_zhaamon(crate::handlers::demo::DEMO_ROS7_ID, true);
    assert!(hasil.ok);
    assert!(hasil.status.script_sync_ada && hasil.status.jadwal_sync_ada);
    assert!(hasil.status.sync_terpasang);
}

/// Router kosong (belum ada script/jadwal) -> belum terpasang.
#[test]
fn ringkas_status_router_kosong() {
    let s = ringkas_status(&[], &[], &[], false, "");
    assert!(!s.script_ada && !s.jadwal_ada && !s.terpasang);
    assert!(!s.script_sync_ada && !s.jadwal_sync_ada && !s.sync_terpasang);
    assert!(!s.ntp_siap, "NTP nonaktif = belum siap");
    assert_eq!(s.profil_onlogin, 0);
}

/// Script sync ada tapi jadwalnya belum -> belum dianggap terpasang.
#[test]
fn ringkas_status_sync_belum_lengkap() {
    let mut script_sync = Record::new();
    script_sync.insert("name", NAMA_SYNC_LIMIT.into());
    let s = ringkas_status(&[script_sync], &[], &[], true, "synchronized");
    assert!(s.script_sync_ada);
    assert!(!s.jadwal_sync_ada);
    assert!(!s.sync_terpasang);
}

/// NTP aktif tapi belum sinkron -> belum siap (script akan menolak jalan).
#[test]
fn ntp_aktif_belum_sinkron_bukan_siap() {
    let s = ringkas_status(&[], &[], &[], true, "waiting");
    assert!(!s.ntp_siap);
}

#[test]
fn voucher_v6_uses_legacy_clock_and_sync_fields() {
    for source in [SKEMA_KADALUARSA, SKEMA_CLEANUP] {
        let v6 = voucher_source(source, "ros6");
        assert!(v6.contains("get last-update-from"));
        assert!(v6.contains("get gmt-offset"));
        assert!(!v6.contains(":timestamp"));
        assert!(v6.contains("ZHAAEXP="));
        assert_eq!(voucher_source(source, "ros7"), source);
        assert_eq!(voucher_source(source, "ros8plus"), source);
    }
}

/// Skema yang dipasang aplikasi harus memuat penanda ZHAAEXP, penjaga NTP,
/// dan penangkap waktu sekali (`:local now`) - inilah yang membuat
/// penonaktifan voucher bekerja dengan benar.
#[test]
fn skema_kadaluarsa_berisi_penanda_dan_penjaga_ntp() {
    assert!(SKEMA_KADALUARSA.contains("ZHAAEXP="));
    assert!(SKEMA_KADALUARSA.contains("synchronized"));
    assert!(SKEMA_KADALUARSA.contains("/ip hotspot user disable"));
    // Waktu ditangkap sekali di awal (bukan `[:timestamp]` di dalam loop)
    // supaya perbandingan `$now >= $e` konsisten per pemakai.
    assert!(SKEMA_KADALUARSA.contains(":local now [:timestamp]"));
    assert!(SKEMA_KADALUARSA.contains("$now >= $e"));
    assert!(!SKEMA_KADALUARSA.contains("[:timestamp] >= $e"));
    // Nama script & on-event jadwal harus sinkron.
    assert_eq!(NAMA_SKRIP_ZHAAMON, "ZhaaMon-Voucher-Expiry");
    let on_event = format!("/system script run {NAMA_SKRIP_ZHAAMON}");
    assert!(on_event.ends_with(NAMA_SKRIP_ZHAAMON));
}

#[tokio::test]
async fn template_dan_installer_memakai_script_yang_sama() {
    let Json(template) = voucher_expiry_template().await;
    assert_eq!(template["name"], NAMA_SKRIP_ZHAAMON);
    assert_eq!(template["source"], SKEMA_KADALUARSA);
    assert_eq!(template["policy"], default_policy());
}
