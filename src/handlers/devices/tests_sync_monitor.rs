use super::bindings::{AWAL_TAG_BINDING, TARGET_PLACEHOLDER};
use super::*;
use crate::{
    handlers::users::{ActiveRow, UserRow},
    mikrotik::{Record, RosBool},
    state::AppState,
};

use super::bindings::helpers::{target_ip, target_untuk_binding};
use super::bindings::rules::{
    SKEMA_SYNC_LIMIT_LAMA, SKEMA_SYNC_LIMIT_SINTAKS_LAMA, SKEMA_SYNC_LIMIT_TANPA_CLEANUP,
};
use super::limit_sync::status::{
    demo_sinkronkan_queue, script_limit_sync_rusak, script_limit_sync_tanpa_cleanup,
};
use super::log::log_perlu_ditampilkan;
use super::queue_monitor::report::{
    durasi_detik, fasttrack_dari_record, mac_dari_tag, profil_dari_record, queue_bertag,
    susun_laporan_queue, target_bermasalah,
};
use super::tests_core::{binding, queue};

#[test]
fn target_ip_menerima_prefix_dan_menolak_mac() {
    assert_eq!(target_ip("10.10.10.30").unwrap(), "10.10.10.30/32");
    assert_eq!(target_ip("2001:db8::1").unwrap(), "2001:db8::1/128");
    assert_eq!(target_ip("10.10.10.0/24").unwrap(), "10.10.10.0/24");
    for jelek in [
        "",
        "-",
        "AA:BB:CC:00:01:30",
        "0.0.0.0",
        "0.0.0.0/0",
        "::",
        "::/0",
    ] {
        assert!(target_ip(jelek).is_err(), "{jelek:?} harus ditolak");
    }
    assert_eq!(
        TARGET_PLACEHOLDER, "192.0.2.1/32",
        "placeholder harus IP TEST-NET yang tidak dipakai pelanggan"
    );
}

#[tokio::test]
async fn target_mac_only_mengambil_ip_host_demo() {
    use std::sync::Arc;

    let state = AppState {
        store: Arc::new(crate::store::Store::new()),
        status_cache: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
    };
    let mut b = binding("*b99");
    b.mac = "AA:BB:CC:00:01:21".into();
    assert_eq!(
        target_untuk_binding(&state, "demo-ros7", "10.10.10.99", &b.mac)
            .await
            .unwrap(),
        "10.10.10.99/32"
    );
    assert!(target_untuk_binding(&state, "demo-ros7", "", "-")
        .await
        .is_err());

    b.address = "-".into();
    assert_eq!(
        target_untuk_binding(&state, "demo-ros7", &b.address, &b.mac)
            .await
            .unwrap(),
        "10.10.10.21/32"
    );

    // RouterOS bisa mengisi MAC-only binding dengan wildcard address.
    b.address = "0.0.0.0/0".into();
    assert_eq!(
        target_untuk_binding(&state, "demo-ros7", &b.address, &b.mac)
            .await
            .unwrap(),
        "10.10.10.21/32"
    );

    b.mac = "AA:BB:CC:00:99:99".into();
    assert_eq!(
        target_untuk_binding(&state, "demo-ros7", &b.address, &b.mac)
            .await
            .unwrap(),
        TARGET_PLACEHOLDER
    );
}

#[test]
fn log_filter_menampilkan_script_zhaamon_tanpa_noise_system() {
    assert!(log_perlu_ditampilkan("hotspot,info", "user login"));
    assert!(log_perlu_ditampilkan(
        "script,info",
        "ZhaaMon Binding Limit Sync: 2 queue(s) updated"
    ));
    assert!(log_perlu_ditampilkan(
        "script,warning",
        "ZhaaMon Binding Limit Sync: failed to update one queue"
    ));
    assert!(!log_perlu_ditampilkan(
        "system,info",
        "changed script settings by api:zhaa (/system script set ZhaaMon-Binding-Limit-Sync source=...)"
    ));
    assert!(!log_perlu_ditampilkan("system,info", "ntp synchronized"));
    assert!(!log_perlu_ditampilkan(
        "script,warning",
        "ZhaaMonDBG lenfix bid=*3"
    ));
}

#[test]
fn skema_sync_hanya_menyentuh_queue_bertag() {
    assert!(
        SKEMA_SYNC_LIMIT.contains(AWAL_TAG_BINDING),
        "script harus mencari tag queue ZhaaMon"
    );
    assert!(
        SKEMA_SYNC_LIMIT.contains("/ip hotspot host find where mac-address=$mac"),
        "script harus mencari IP dari MAC di tabel host"
    );
    assert!(
        SKEMA_SYNC_LIMIT.contains("[:len $addr] > 0")
            && SKEMA_SYNC_LIMIT.contains("[:len $target] = 0"),
        "perbandingan string kosong harus memakai :len (nilai get bisa bukan string)"
    );
    assert!(
        SKEMA_SYNC_LIMIT.contains("/queue simple set $q target=$target"),
        "script harus memperbarui target simple queue"
    );
    assert!(
        SKEMA_SYNC_LIMIT.contains(TARGET_PLACEHOLDER),
        "script harus punya fallback saat perangkat offline"
    );
    assert!(
        SKEMA_SYNC_LIMIT.contains("0.0.0.0/0"),
        "script tidak boleh mengira address wildcard sebagai IP statis"
    );
    assert_eq!(INTERVAL_SYNC_LIMIT, "1m");
}

#[test]
fn skema_sync_mengutip_akhir_regex_routeros() {
    assert!(SKEMA_SYNC_LIMIT.contains(r#""^[*][0-9A-Fa-f]+\$""#));
    assert!(SKEMA_SYNC_LIMIT.contains(r#""^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}\$""#));
    assert!(script_limit_sync_rusak(SKEMA_SYNC_LIMIT_SINTAKS_LAMA));
    assert!(!script_limit_sync_rusak(SKEMA_SYNC_LIMIT));
    assert!(!script_limit_sync_rusak(SKEMA_SYNC_LIMIT_LAMA));
}

#[test]
fn cleanup_hanya_menghapus_queue_mac_tanpa_binding() {
    let mut offline = binding("*b1");
    offline.address = "0.0.0.0".into();
    offline.disabled = RosBool::YES;
    let mut manual = queue("94:D3:31:57:15:6D", "2M/10M");
    manual.comment = "Queue manual".into();
    let mut queues = vec![
        queue("94:D3:31:57:15:6D", "2M/10M"),
        queue(&offline.mac, "2M/10M"),
        queue("*2", "2M/10M"),
        queue("94:d3:31:57:15:6d", "2M/10M"),
        manual,
    ];

    demo_sinkronkan_queue(&mut queues, &[offline.clone()], &[], &[], false);
    assert_eq!(queues.len(), 5);
    demo_sinkronkan_queue(&mut queues, &[offline], &[], &[], true);
    assert_eq!(queues.len(), 4);
    assert!(queues
        .iter()
        .all(|q| q.comment != tag_queue("94:D3:31:57:15:6D")));
    assert_eq!(queues[0].target, TARGET_PLACEHOLDER);
    assert_eq!(queues[1].comment, "ZhaaMon-Binding:*2");
    assert_eq!(queues[2].comment, "ZhaaMon-Binding:94:d3:31:57:15:6d");
    assert_eq!(queues[3].comment, "Queue manual");
    assert!(script_limit_sync_tanpa_cleanup(
        SKEMA_SYNC_LIMIT_TANPA_CLEANUP
    ));
    assert!(!script_limit_sync_tanpa_cleanup(SKEMA_SYNC_LIMIT));
}

#[test]
fn target_placeholder_dan_durasi_dikenali() {
    assert!(target_bermasalah(TARGET_PLACEHOLDER));
    assert!(!target_bermasalah("192.0.2.10/32"));
    assert!(target_bermasalah(""));
    assert!(target_bermasalah("0.0.0.0/0"));
    assert!(!target_bermasalah("10.10.10.30/32"));

    assert_eq!(durasi_detik("1h"), Some(3600));
    assert_eq!(
        durasi_detik("1w2d3h4m5s"),
        Some(604_800 + 172_800 + 10_800 + 240 + 5)
    );
    assert_eq!(durasi_detik("01:30:00"), Some(5400));
    assert_eq!(durasi_detik("90"), Some(90));
    assert_eq!(durasi_detik("none"), None);
    assert_eq!(durasi_detik(""), None);
}

#[test]
fn monitor_queue_mendeteksi_empat_gejala() {
    let record = |values: &[(&str, &str)]| {
        let mut row = Record::new();
        for &(key, value) in values {
            row.insert(key, value.into());
        }
        row
    };
    let mut q = queue("AA:BB:CC:00:01:30", "2M/10M");
    q.target = TARGET_PLACEHOLDER.into();
    assert!(queue_bertag(&q));
    assert_eq!(
        mac_dari_tag(&q.comment).as_deref(),
        Some("AA:BB:CC:00:01:30")
    );

    let user = UserRow {
        id: "*u1".into(),
        name: "voucher-1".into(),
        password: "".into(),
        profile: "3jam".into(),
        server: "all".into(),
        uptime: "0s".into(),
        disabled: RosBool::NO,
        comment: "".into(),
        limit_uptime: "1h".into(),
        limit_bytes_total: None,
        limit_bytes_down: None,
        limit_bytes_up: None,
        bytes_in: Some(0),
        bytes_out: Some(0),
    };
    let aktif = ActiveRow {
        id: "*a1".into(),
        user: "voucher-1".into(),
        ip: "10.10.10.30".into(),
        mac: "aa:bb:cc:00:01:30".into(),
        uptime: "2h".into(),
        uptime_out: "".into(),
        mac_active: "".into(),
    };
    let profil = profil_dari_record(&[record(&[("name", "3jam"), ("rate-limit", "1M/1M")])]);
    let fasttrack = fasttrack_dari_record(&[record(&[
        ("action", "fasttrack-connection"),
        ("disabled", "no"),
        ("comment", "fasttrack utama"),
    ])]);

    let laporan = susun_laporan_queue(
        vec![q],
        &[binding("*b1")],
        Some(&[]),
        &[user],
        &[aktif],
        profil,
        fasttrack,
    );
    let kode: Vec<&str> = laporan.issues.iter().map(|i| i.code.as_str()).collect();
    for gejala in [
        "target_placeholder",
        "fasttrack",
        "profile_rate_limit",
        "quota",
    ] {
        assert!(kode.contains(&gejala), "{gejala} tidak terdeteksi");
    }
    assert_eq!(laporan.summary.placeholder, 1);
    assert_eq!(laporan.summary.fasttrack, 1);
    assert_eq!(laporan.summary.conflict, 1);
    assert_eq!(laporan.summary.quota, 1);
    assert_eq!(laporan.queues.len(), 1);
    assert_eq!(laporan.queues[0].issues.len(), 4);
    assert_eq!(laporan.queues[0].mac, "AA:BB:CC:00:01:30");
}

#[test]
fn monitor_membedakan_placeholder_offline_dan_target_tertinggal() {
    use crate::mikrotik::FromRecord;
    let mut b = binding("*b1");
    b.mac = "6C:2F:80:68:01:14".into();
    b.address = "0.0.0.0".into();
    let mut q = queue(&b.mac, "2M/10M");
    q.target = TARGET_PLACEHOLDER.into();
    let report = |hosts: Option<&[HostRow]>| {
        susun_laporan_queue(
            vec![q.clone()],
            std::slice::from_ref(&b),
            hosts,
            &[],
            &[],
            vec![],
            vec![],
        )
    };
    let offline = report(Some(&[]));
    assert!(offline.queues[0].waiting_for_ip);
    assert!(offline.issues.is_empty());
    assert_eq!(offline.summary.placeholder, 0);

    let mut row = Record::new();
    row.insert("mac-address", b.mac.clone());
    row.insert("address", "10.10.10.30".into());
    let online = report(Some(&[HostRow::from_record(&row)]));
    assert!(!online.queues[0].waiting_for_ip);
    assert_eq!(online.issues[0].repair, "sync");
    assert!(online.issues[0].detail.contains("10.10.10.30"));
    assert!(!report(None).queues[0].waiting_for_ip);
}
