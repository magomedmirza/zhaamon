use super::{bindings, fake_router::FakeRouter, limit_sync, profiles, setup, vouchers};
use crate::{
    handlers::system::ZhaaMonSetupStatus,
    mikrotik::{MtError, Record},
    state::AppState,
};
use tokio::time::{Duration, Instant};

fn record(fields: &[(&str, &str)]) -> Record {
    let mut row = Record::new();
    for &(key, value) in fields {
        row.insert(key, value.to_owned());
    }
    row
}

#[tokio::test]
async fn mac_binding_harus_unik() {
    let mac = "AA:BB:CC:DD:EE:01";
    let row = record(&[(".id", "*1"), ("mac-address", "aa-bb-cc-dd-ee-01")]);
    let mut router = FakeRouter::with_rows("/ip/hotspot/ip-binding/print", vec![row]);
    assert!(bindings::check_mac(&mut router, "*1", mac).await.is_ok());
    assert!(bindings::check_mac(&mut router, "*2", mac).await.is_err());
}

#[tokio::test]
async fn limit_sync_idempoten() {
    let mut router = FakeRouter::default();
    let (changes, status) = limit_sync::install(&mut router).await.unwrap();
    assert_eq!(changes, ["script", "jadwal"]);
    assert!(status.script_standar && status.terpasang);
    let (changes, _) = limit_sync::install(&mut router).await.unwrap();
    assert!(changes.is_empty());
}

#[tokio::test]
async fn template_memakai_versi_router() {
    let script = format!(
        "{}1s{}",
        profiles::LEGACY_EXPIRY_PREFIX,
        profiles::EXPIRY_SUFFIX
    );
    for (version, legacy) in [("6.49", true), ("7.20", false)] {
        let mut router = FakeRouter::with_rows(
            "/system/resource/print",
            vec![record(&[("version", version)])],
        );
        let converted = profiles::adapt_generated_expiry(&mut router, script.clone())
            .await
            .unwrap();
        assert_eq!(converted.starts_with(profiles::expiry_prefix_v6()), legacy);
        assert_eq!(profiles::expiry_from_script(&converted), Some("1s"));
    }
}

#[tokio::test]
async fn adaptasi_on_login_demo_bolak_balik() {
    let ringkas = ":local now [:timestamp]; :log info $now";
    let v6 = profiles::adapt_on_login(ringkas, "ros6");
    assert!(!v6.contains(":timestamp"));
    assert!(v6.contains("zClock"));
    assert!(v6.starts_with(":local zClock do={"));
    assert_eq!(profiles::adapt_on_login(&v6, "ros7"), ringkas);
    assert_eq!(profiles::adapt_on_login(ringkas, "ros7"), ringkas);
}

#[tokio::test]
async fn voucher_melaporkan_kegagalan_setelah_satu_berhasil() {
    for (cause, uncertain) in [
        (MtError::Trap("ditolak".into()), false),
        (MtError::Timeout, true),
    ] {
        let row = record(&[("name", "paket"), ("on-login", "# ZhaaMon profile v1 {}\n")]);
        let mut router = FakeRouter::with_rows("/ip/hotspot/user/profile/print", vec![row]);
        router.add_error = Some((2, cause));
        let req = serde_json::from_str(r#"{"profile":"paket","count":3}"#).unwrap();
        let result = vouchers::batch(
            &AppState::new(),
            "r1",
            req,
            &mut router,
            Instant::now() + Duration::from_secs(5),
        )
        .await
        .unwrap();
        assert_eq!(result.count, 1);
        assert_eq!(result.requested, 3);
        assert_eq!(
            result.failure.unwrap().unconfirmed_code.is_some(),
            uncertain
        );
        assert_eq!(router.calls().len(), 3);
    }
}

#[test]
fn batas_jumlah_voucher() {
    for count in [0, 1, 40, 41] {
        let req =
            serde_json::from_value(serde_json::json!({"profile":"paket","count":count})).unwrap();
        assert_eq!(
            vouchers::validate_count(&req).is_ok(),
            (1..=40).contains(&count)
        );
    }
}

#[tokio::test]
async fn urutan_setup_dan_catatan_ntp() {
    let mut router = FakeRouter::default();
    let mut status = ZhaaMonSetupStatus::default();
    let changes = setup::install(&mut router, &status, false, "expiry", "cleanup")
        .await
        .unwrap();
    assert_eq!(
        changes,
        [
            "script",
            "jadwal",
            "script reboot",
            "jadwal reboot",
            "script cleanup",
            "jadwal cleanup",
            "script sync limit",
            "jadwal sync limit"
        ]
    );
    assert!(router
        .calls()
        .last()
        .unwrap()
        .starts_with("write /system/script/run"));
    status.ntp_status = "waiting".to_owned();
    status.profil_onlogin = 1;
    let hasil = setup::result(status, changes.clone());
    assert_eq!(hasil.catatan.len(), 1);
    assert_eq!(hasil.catatan_i18n[0]["key"], "setup.note.ntp_unsynced");
    assert!(!hasil.catatan_i18n[0]["params"]["status"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    let ready = ZhaaMonSetupStatus {
        ntp_siap: true,
        profil_onlogin: 1,
        ..Default::default()
    };
    let hasil_siap = setup::result(ready, changes);
    assert!(hasil_siap.catatan.is_empty());
    assert!(hasil_siap.catatan_i18n.is_empty());
}
