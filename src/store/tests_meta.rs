//! Test untuk metadata profil hotspot.

use std::collections::HashMap;
use std::fs;

use super::files::read_meta_all;
use super::tests_common::{input, temp_store};
use super::*;

#[test]
fn api_ssl_memerlukan_sidik_jari_valid() {
    let (store, dir) = temp_store("tls-pin");
    let mut router = input("A", "10.0.0.1");
    router.use_tls = true;
    assert!(matches!(
        store.create(router),
        Err(StoreError::Validation(_))
    ));

    let router = store.create(input("A", "10.0.0.1")).unwrap();
    let pin = "AB:".repeat(31) + "CD";
    store
        .update(
            &router.id,
            RouterPatch {
                use_tls: Some(true),
                tls_fingerprint: Some(pin.clone()),
                ..Default::default()
            },
        )
        .unwrap();
    let saved = Store::with_file(dir.join(ROUTERS_FILE))
        .get(&router.id)
        .unwrap();
    assert!(saved.use_tls);
    assert_eq!(saved.tls_fingerprint, pin);

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn meta_profil_tersimpan_per_router() {
    let (store, dir) = temp_store("meta");
    let mut meta = HashMap::new();
    meta.insert(
        "Paket 1K".to_string(),
        ProfileMeta {
            validity: Some("1d".into()),
            comment: Some("paket malam".into()),
            ..Default::default()
        },
    );
    store
        .update_profile_meta("router-a", |stored| {
            *stored = meta;
            true
        })
        .unwrap();

    let teks = fs::read_to_string(dir.join(META_FILE)).unwrap();
    assert!(teks.contains("\"version\": 1"), "ada nomor versi: {teks}");

    let lagi = Store::with_file(dir.join(ROUTERS_FILE));
    let dimuat = lagi.load_profile_meta("router-a").unwrap();
    assert_eq!(dimuat["Paket 1K"].validity.as_deref(), Some("1d"));
    assert_eq!(dimuat["Paket 1K"].comment.as_deref(), Some("paket malam"));
    // Router lain tidak ikut terbawa.
    assert!(lagi.load_profile_meta("router-b").unwrap().is_empty());
    assert!(lagi.load_profile_meta("router-c").unwrap().is_empty());

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn metadata_dapat_dipakai_dari_ip_baru() {
    let (store, dir) = temp_store("meta-ganti-ip");
    let lama = store.create(input("MikroTik", "10.0.0.1")).unwrap();
    // File lama memakai ID entri router sebagai kunci metadata.
    fs::write(
        dir.join(META_FILE),
        serde_json::json!({ &lama.id: { "Paket": { "validity": "1d" } } }).to_string(),
    )
    .unwrap();

    store
        .update(
            &lama.id,
            RouterPatch {
                host: Some("192.168.1.1".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        store.load_profile_meta(&lama.id).unwrap()["Paket"]
            .validity
            .as_deref(),
        Some("1d")
    );

    let mut pengaturan = input("MikroTik lewat VPN", "172.16.0.1");
    pengaturan.profile_source_id = Some(lama.id.clone());
    let vpn = store.create(pengaturan).unwrap();
    let lagi = Store::with_file(dir.join(ROUTERS_FILE));
    lagi.update_profile_meta(&vpn.id, |meta| {
        meta.get_mut("Paket").unwrap().limit_bytes_total = Some(4096);
        true
    })
    .unwrap();
    assert_eq!(
        lagi.load_profile_meta(&lama.id).unwrap()["Paket"].limit_bytes_total,
        Some(4096)
    );
    lagi.remove(&lama.id).unwrap();
    assert_eq!(
        lagi.load_profile_meta(&vpn.id).unwrap()["Paket"]
            .validity
            .as_deref(),
        Some("1d")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hubungkan_metadata_entri_lama_dan_baru() {
    let (store, dir) = temp_store("meta-hubungkan");
    let lama = store.create(input("MikroTik", "10.0.0.1")).unwrap();
    let baru = store
        .create(input("MikroTik IP baru", "172.16.0.1"))
        .unwrap();
    let lain = store.create(input("MikroTik lain", "10.0.0.2")).unwrap();
    let mut pengaturan = input("MikroTik lewat DNS", "mikrotik.lan");
    pengaturan.profile_source_id = Some(lama.id.clone());
    let dns = store.create(pengaturan).unwrap();

    for (id, validity) in [(&lama.id, "1d"), (&baru.id, "1h"), (&lain.id, "1w")] {
        store
            .update_profile_meta(id, |meta| {
                meta.entry("Paket".into()).or_default().validity = Some(validity.into());
                true
            })
            .unwrap();
    }
    store
        .update_profile_meta(&baru.id, |meta| {
            meta.entry("Paket tambahan".into()).or_default().comment = Some("promo".into());
            true
        })
        .unwrap();

    store.link_profile_meta(&baru.id, &lama.id).unwrap();
    let lagi = Store::with_file(dir.join(ROUTERS_FILE));
    lagi.link_profile_meta(&dns.id, &baru.id).unwrap();
    for router in [&lama, &baru, &dns] {
        let meta = lagi.load_profile_meta(&router.id).unwrap();
        assert_eq!(meta["Paket"].validity.as_deref(), Some("1d"));
        assert_eq!(meta["Paket tambahan"].comment.as_deref(), Some("promo"));
        assert_eq!(lagi.get(&router.id).unwrap().host, router.host);
    }
    assert_eq!(
        lagi.load_profile_meta(&lain.id).unwrap()["Paket"]
            .validity
            .as_deref(),
        Some("1w")
    );
    assert_eq!(
        read_meta_all(&dir.join(META_FILE)).unwrap()[&baru.id]["Paket"]
            .validity
            .as_deref(),
        Some("1h")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn meta_profil_korup_dipindah() {
    let (store, dir) = temp_store("meta-korup");
    fs::write(dir.join(META_FILE), "bukan json").unwrap();

    let err = store.load_profile_meta("router-a").unwrap_err();
    assert!(matches!(err, StoreError::Corrupt { .. }));
    assert!(
        fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().contains(".corrupt-")),
        "file meta rusak harus dipindahkan, bukan dihapus"
    );

    fs::remove_dir_all(&dir).unwrap();
}
