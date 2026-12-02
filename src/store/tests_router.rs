//! Test untuk daftar router.

use std::fs;

use super::model::RoutersFile;
use super::tests_common::{input, temp_store};
use super::*;

#[test]
fn simpan_lalu_baca_lagi() {
    let (store, dir) = temp_store("bulat");
    let dibuat = store.create(input("Bunga", "192.168.0.100")).unwrap();

    // Store baru dari file yang sama harus melihat router yang sama.
    let lagi = Store::with_file(dir.join(ROUTERS_FILE));
    let list = lagi.list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, dibuat.id);
    assert_eq!(list[0].name, "Bunga");

    // Isinya memakai skema berversi.
    let teks = fs::read_to_string(dir.join(ROUTERS_FILE)).unwrap();
    assert!(teks.contains("\"version\": 1"), "ada nomor versi: {teks}");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn id_selalu_unik() {
    let (store, dir) = temp_store("id");
    let a = store.create(input("A", "10.0.0.1")).unwrap();
    let b = store.create(input("B", "10.0.0.2")).unwrap();
    assert_ne!(a.id, b.id, "dua router tidak boleh punya id sama");
    uuid::Uuid::parse_str(&a.id).expect("id harus UUID yang valid");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn json_korup_dipindah_bukan_hilang() {
    let (store, dir) = temp_store("korup");
    let path = dir.join(ROUTERS_FILE);
    fs::write(&path, "{ini bukan json").unwrap();

    let err = store.list().unwrap_err();
    match &err {
        StoreError::Corrupt { moved_to, .. } => {
            assert!(moved_to.exists(), "file rusak harus dipindahkan");
            assert_eq!(fs::read_to_string(moved_to).unwrap(), "{ini bukan json");
        }
        lain => panic!("harus Corrupt, dapat {lain:?}"),
    }
    assert!(!path.exists(), "file rusak tidak boleh tetap di tempatnya");

    // Panggilan berikutnya: file sudah tidak ada -> daftar kosong (bukan error).
    assert!(store.list().unwrap().is_empty());
    // Dan tidak menulis file kosong diam-diam.
    assert!(!path.exists(), "jangan menimpa dengan daftar kosong");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn objek_tanpa_kunci_routers_dianggap_rusak() {
    let (store, dir) = temp_store("bentuk");
    let path = dir.join(ROUTERS_FILE);
    // JSON valid tapi bukan daftar router (mis. salah salin file lain):
    // harus dilaporkan rusak, bukan diam-diam jadi daftar kosong lalu
    // ditimpa pada penyimpanan berikutnya.
    fs::write(&path, r#"{"hello":"world"}"#).unwrap();
    assert!(matches!(
        store.list().unwrap_err(),
        StoreError::Corrupt { .. }
    ));
    assert!(!path.exists(), "file rusak harus dipindahkan");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn format_lama_tetap_terbaca() {
    let (store, dir) = temp_store("lama");
    let path = dir.join(ROUTERS_FILE);
    fs::write(
        &path,
        r#"[{"id":"1792348525602","name":"Bunga","host":"192.168.0.100","port":8728,
                "username":"admin","password":"x","use_tls":false}]"#,
    )
    .unwrap();

    let list = store.list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "1792348525602");

    // Setelah ada perubahan, file naik ke format baru + izin 0600.
    store
        .update("1792348525602", RouterPatch::default())
        .unwrap();
    let teks = fs::read_to_string(&path).unwrap();
    assert!(teks.contains("\"version\": 1"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn penulisan_paralel_tidak_merusak_file() {
    use std::sync::Arc;
    let (store, dir) = temp_store("paralel");
    let store = Arc::new(store);

    let mut handles = Vec::new();
    for i in 0..20 {
        let s = Arc::clone(&store);
        handles.push(std::thread::spawn(move || {
            s.create(input(&format!("R{i}"), &format!("10.1.0.{i}")))
                .unwrap();
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    // File harus tetap JSON valid dan memuat seluruh 20 router.
    let teks = fs::read_to_string(dir.join(ROUTERS_FILE)).unwrap();
    let file: RoutersFile = serde_json::from_str(&teks).expect("file harus JSON valid");
    assert_eq!(file.routers.len(), 20);
    assert_eq!(store.list().unwrap().len(), 20);

    // Tidak ada file sementara yang tertinggal.
    let tmp: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with('.'))
        .collect();
    assert!(tmp.is_empty(), "sisa file sementara: {tmp:?}");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn validasi_input_dan_host_unik() {
    let (store, dir) = temp_store("validasi");

    let kosong = store.create(input("   ", "10.0.0.1")).unwrap_err();
    assert!(matches!(kosong, StoreError::Validation(_)));

    let mut port_nol = input("A", "10.0.0.1");
    port_nol.port = 0;
    assert!(matches!(
        store.create(port_nol).unwrap_err(),
        StoreError::Validation(_)
    ));

    store.create(input("A", "10.0.0.1")).unwrap();
    let kembar = store.create(input("B", "10.0.0.1")).unwrap_err();
    assert!(matches!(kembar, StoreError::Conflict(_)));

    // Host beda tapi sama setelah dinormalkan juga dianggap bentrok.
    let beda_huruf = store.create(input("C", " 10.0.0.1 ")).unwrap_err();
    assert!(matches!(beda_huruf, StoreError::Conflict(_)));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn update_sebagian_tidak_menghapus_field_lain() {
    let (store, dir) = temp_store("patch");
    let r = store.create(input("A", "10.0.0.1")).unwrap();

    // Password kosong = jangan diubah; name diubah.
    let patch = RouterPatch {
        name: Some("A baru".into()),
        password: Some(String::new()),
        ..Default::default()
    };
    let baru = store.update(&r.id, patch).unwrap();
    assert_eq!(baru.name, "A baru");
    assert_eq!(baru.password, "rahasia", "password lama harus tetap");
    assert_eq!(baru.host, "10.0.0.1");

    // Host milik router itu sendiri tidak dianggap bentrok.
    let patch = RouterPatch {
        host: Some("10.0.0.1".into()),
        ..Default::default()
    };
    assert!(store.update(&r.id, patch).is_ok());

    // Nama kosong ditolak.
    let patch = RouterPatch {
        name: Some("  ".into()),
        ..Default::default()
    };
    assert!(matches!(
        store.update(&r.id, patch).unwrap_err(),
        StoreError::Validation(_)
    ));

    // Hapus lalu update -> NotFound.
    store.remove(&r.id).unwrap();
    assert!(matches!(
        store.update(&r.id, RouterPatch::default()).unwrap_err(),
        StoreError::NotFound(_)
    ));
    assert!(matches!(
        store.remove(&r.id).unwrap_err(),
        StoreError::NotFound(_)
    ));

    fs::remove_dir_all(&dir).unwrap();
}
