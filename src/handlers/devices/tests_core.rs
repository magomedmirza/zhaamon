use super::*;
use crate::mikrotik::{FromRecord, Record, RosBool};
use crate::services::binding_limits::mbps_ke_teks;

use super::bindings::helpers::{
    gabung_limit, ip_host_dari_daftar, max_limit, pecah_limit, queue_binding, queue_tunggal,
};
use super::bindings::{
    handlers::periksa_target_legacy, mutate::binding_type_valid, rules::mac_normal,
};
use super::hosts::isi_nama_hosts;
use super::limits::limit_dari;

#[test]
fn nama_hosts_dicocokkan_dengan_ip_dan_mac() {
    let record = |values: &[(&str, &str)]| {
        let mut row = Record::new();
        for &(key, value) in values {
            row.insert(key, value.into());
        }
        row
    };
    let host = |ip, mac| HostRow::from_record(&record(&[("address", ip), ("mac-address", mac)]));
    let mac = "AA:BB:CC:00:01:30";
    let mut hosts = vec![
        host("10.0.0.1", mac),
        host("10.0.0.2", "aa-bb-cc-00-01-30"),
        host("10.0.0.3", mac),
        host("10.0.0.4", "AA:BB:CC:00:01:31"),
    ];
    let arp = [
        record(&[
            ("address", "10.0.0.1"),
            ("mac-address", mac),
            ("host-name", "arp-host"),
        ]),
        record(&[
            ("address", "10.0.0.2"),
            ("mac-address", mac),
            ("comment", "label lama"),
        ]),
        record(&[
            ("address", "10.0.0.3"),
            ("mac-address", mac),
            ("comment", "printer"),
        ]),
        record(&[
            ("address", "10.0.0.4"),
            ("mac-address", mac),
            ("comment", "perangkat lain"),
        ]),
    ];
    let leases = [
        record(&[
            ("address", "10.0.0.1"),
            ("mac-address", mac),
            ("host-name", "dhcp-lain"),
        ]),
        record(&[
            ("address", "10.0.0.1"),
            ("mac-address", mac),
            ("active-address", "10.0.0.2"),
            ("active-mac-address", mac),
            ("host-name", "dhcp-host"),
            ("status", "bound"),
        ]),
        record(&[
            ("address", "10.0.0.3"),
            ("mac-address", mac),
            ("host-name", "lease kedaluwarsa"),
            ("status", "waiting"),
        ]),
    ];
    isi_nama_hosts(&mut hosts, &arp, &leases);
    let hasil: Vec<_> = hosts
        .iter()
        .map(|row| (row.hostname.as_deref(), row.hostname_source))
        .collect();
    assert_eq!(
        hasil,
        [
            (Some("arp-host"), Some("arp")),
            (Some("dhcp-host"), Some("dhcp")),
            (Some("printer"), Some("arp-comment")),
            (None, None),
        ]
    );
}

#[test]
fn ip_aktif_hanya_dari_host_yang_online() {
    let host = |mac: &str, addr: &str| HostRow {
        id: "*h".into(),
        mac: mac.into(),
        hostname: None,
        hostname_source: None,
        mac_active: "".into(),
        address: addr.into(),
        server: "all".into(),
        comment: "".into(),
        status: "Dynamic".into(),
    };
    let hosts = vec![
        host("AA:BB:CC:00:01:30", "10.20.30.251"),
        host("0.0.0.0", "192.168.1.1"),
    ];
    assert_eq!(
        ip_host_dari_daftar(&hosts, "aa:bb:cc:00:01:30").as_deref(),
        Some("10.20.30.251")
    );
    assert_eq!(ip_host_dari_daftar(&hosts, "AA:BB:CC:00:01:99"), None);
    assert_eq!(ip_host_dari_daftar(&hosts, "-"), None);
}

#[test]
fn status_host_memakai_flag_routeros_7() {
    let host = |pasangan: &[(&str, &str)]| {
        let mut r = Record::new();
        for &(k, v) in pasangan {
            r.insert(k, v.into());
        }
        HostRow::from_record(&r).status
    };
    assert_eq!(host(&[("authorized", "true")]), "Authorized");
    assert_eq!(
        host(&[("bypassed", "true"), ("authorized", "false")]),
        "Bypassed"
    );
    assert_eq!(
        host(&[("dynamic", "true"), ("bypassed", "false")]),
        "Dynamic"
    );
    assert_eq!(host(&[]), "Static");
    // RouterOS 6: fallback ke `mac-active` bila masih ada.
    assert_eq!(host(&[("mac-active", "yes")]), "Authorized");
}

#[test]
fn tipe_binding_yang_boleh_diubah() {
    assert!(binding_type_valid("regular"));
    assert!(binding_type_valid("bypassed"));
    assert!(binding_type_valid("blocked"));
    assert!(!binding_type_valid(""));
    assert!(!binding_type_valid("regular,disabled"));
}

pub(crate) fn binding(bid: &str) -> BindingRow {
    BindingRow {
        id: bid.into(),
        mac: "AA:BB:CC:00:01:30".into(),
        address: "10.10.10.30".into(),
        binding_type: "bypassed".into(),
        server: "all".into(),
        comment: "".into(),
        disabled: RosBool::NO,
        limit_down: None,
        limit_up: None,
        ip_aktif: None,
    }
}

pub(crate) fn queue(bid: &str, max: &str) -> BindingQueueRow {
    BindingQueueRow {
        id: "*q9".into(),
        name: nama_queue(bid),
        target: "10.10.10.30".into(),
        max_limit: max.into(),
        comment: tag_queue(bid),
        disabled: RosBool::NO,
    }
}

#[test]
fn mbps_jadi_format_routeros() {
    assert_eq!(mbps_ke_teks("10", "Download").unwrap(), "10M");
    assert_eq!(mbps_ke_teks(" 2.5 ", "Upload").unwrap(), "2.5M");
    // Desimal bulat tidak boleh berakhir dengan ".0M".
    assert_eq!(mbps_ke_teks("8.0", "Download").unwrap(), "8M");
    for jelek in ["", "abc", "0", "-1", "NaN", "1M"] {
        assert!(
            mbps_ke_teks(jelek, "Download").is_err(),
            "{jelek:?} harus ditolak"
        );
    }
}

#[test]
fn max_limit_urutannya_upload_download() {
    // Form: download 10, upload 2 -> RouterOS: "2M/10M".
    assert_eq!(max_limit("10", "2").unwrap(), "2M/10M");
    assert!(max_limit("10", "").is_err(), "upload kosong ditolak");
}

#[test]
fn pecah_limit_balik_ke_mbps() {
    // RouterOS: upload 2M / download 10M -> form: down 10, up 2.
    assert_eq!(pecah_limit("2M/10M"), (Some("10".into()), Some("2".into())));
    assert_eq!(
        pecah_limit("512k/1.5M"),
        (Some("1.5".into()), Some("0.512".into()))
    );
    // RouterOS juga boleh menulis bps telanjang (5 Mbps = 5000000).
    assert_eq!(
        pecah_limit("5000000/5000000"),
        (Some("5".into()), Some("5".into()))
    );
    assert_eq!(
        pecah_limit("1000000/2500000"),
        (Some("2.5".into()), Some("1".into()))
    );
    assert_eq!(pecah_limit("0/0"), (None, None));
    assert_eq!(pecah_limit(""), (None, None));
}

#[test]
fn limit_dari_queue_hanya_yang_bertag() {
    let b = binding("*b1");
    let queues = vec![queue("*b2", "99M/99M"), queue("*b1", "2M/10M")];
    let hasil = limit_dari(&b, &queues);
    assert_eq!(hasil.down.as_deref(), Some("10"));
    assert_eq!(hasil.up.as_deref(), Some("2"));
    assert_eq!(hasil.max_limit.as_deref(), Some("2M/10M"));
    assert_eq!(hasil.queue_id.as_deref(), Some("*q9"));

    let kosong = limit_dari(&b, &[]);
    assert!(kosong.down.is_none() && kosong.queue_id.is_none());
}

#[test]
fn gabung_limit_mengisi_baris_tabel() {
    let mut bindings = vec![binding("*b1"), binding("*b2")];
    gabung_limit(&mut bindings, &[queue("*b1", "2M/10M")]);
    assert_eq!(bindings[0].limit_down.as_deref(), Some("10"));
    assert_eq!(bindings[0].limit_up.as_deref(), Some("2"));
    assert!(bindings[1].limit_down.is_none());
}

#[test]
fn tag_dan_nama_queue_stabil_per_mac() {
    let mac = mac_normal(" aa-bb-cc-00-01-30 ").unwrap();
    assert_eq!(tag_queue(&mac), "ZhaaMon-Binding:AA:BB:CC:00:01:30");
    assert_eq!(nama_queue(&mac), "zm-limit-AABBCC000130");
    assert!(mac_normal("00:00:00:00:00:00").is_none());
    assert!(mac_normal("*2").is_none());
}

#[test]
fn pencocokan_mac_tetap_berlaku_saat_id_binding_berubah() {
    let queue_mac = queue("AA:BB:CC:00:01:30", "2M/10M");
    let legacy = queue("*b2", "7M/8M");
    let kedua = [legacy.clone(), queue_mac];
    assert_eq!(
        queue_binding(&kedua, "*b7", "aa:bb:cc:00:01:30")
            .unwrap()
            .max_limit,
        "2M/10M"
    );
    assert!(queue_tunggal(&kedua, "*b2", "AA:BB:CC:00:01:30").is_err());
    assert!(periksa_target_legacy(Some(&legacy), "*b2", "10.10.10.31/32").is_err());
    assert!(periksa_target_legacy(Some(&legacy), "*b2", "10.10.10.30/32").is_ok());
}
