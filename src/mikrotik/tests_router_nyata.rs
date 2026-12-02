//! Test manual terhadap router RouterOS nyata (HANYA BACA).

use std::time::Duration;

use super::*;

/// Dokumentasi tingkah laku RouterOS nyata (HANYA BACA) yang jadi dasar
/// tiga keputusan di Langkah 4:
///
/// 1. Kata ber-id harus `=.id=*X` (seperti ZhaaMon dan `Client::set`/`remove`).
///    RouterOS 7 menolak `=.id` pada `print` ("unknown parameter .id") dan
///    **mengabaikan** kata tanpa awalan `=` (`.id=*0` -> semua baris tetap
///    keluar). Bentuk lama `.id=*X` pada perintah aksi
///    (reset-counters/make-static) berarti id-nya dibuang diam-diam dan
///    aksinya jalan untuk SEMUA objek.
/// 2. `/log/print` **tidak mendukung kueri**: semua bentuk
///    (`?topics~hotspot`, `?topics=hotspot`, dst.) balas 0 baris padahal
///    ada ratusan baris bertopik hotspot -> `hotspot_log` menyaring di sini.
/// 3. Setelah `!trap`, RouterOS mengirim `!done`; kalau tidak dibaca, aliran
///    perintah berikutnya tertukar (lihat `mock_router_trap_lalu_perintah_lagi`).
///
/// Jalankan manual: `cargo test -- --ignored --nocapture nyata_perilaku_routeros`.
/// Hanya BACA (`print`) - tidak mengubah apa pun di router.
#[tokio::test]
#[ignore]
async fn nyata_perilaku_routeros() {
    let store = crate::store::Store::new();
    let routers = store.list().expect("daftar router terbaca");
    let r = routers.first().expect("routers.json kosong");
    let mut id = String::from("*0");
    {
        let mut client = Client::connect(
            &r.host,
            r.port,
            &r.username,
            &r.password,
            Duration::from_secs(5),
            r.use_tls.then_some(r.tls_fingerprint.as_str()),
        )
        .await
        .expect("konek");
        let (rows, _) = client
            .transact_read(&["/ip/hotspot/user/print".to_string()])
            .await
            .expect("print user");
        if let Some(r0) = rows.first() {
            id = r0.id().to_string();
        }
    }
    println!("menguji dengan .id={id}");

    for kata in [
        vec!["/ip/hotspot/user/print".to_string(), format!(".id={id}")],
        vec!["/ip/hotspot/user/print".to_string(), format!("=.id={id}")],
        vec!["/ip/hotspot/user/print".to_string(), format!("?.id={id}")],
        vec![
            "/ip/hotspot/user/print".to_string(),
            "?name=default-trial".to_string(),
        ],
        vec![
            "/ip/hotspot/user/print".to_string(),
            "?name~default".to_string(),
        ],
        vec!["/ip/hotspot/user/print".to_string()],
        vec![
            "/system/script/print".to_string(),
            "?comment=ZhaaMon".to_string(),
        ],
        vec!["/system/script/print".to_string()],
        vec!["/log/print".to_string(), "?topics~hotspot".to_string()],
        vec!["/log/print".to_string()],
    ] {
        // Koneksi BARU tiap perintah supaya efek samping antar-kalimat hilang.
        let mut client = match Client::connect(
            &r.host,
            r.port,
            &r.username,
            &r.password,
            Duration::from_secs(5),
            r.use_tls.then_some(r.tls_fingerprint.as_str()),
        )
        .await
        {
            Ok(c) => c,
            Err(e) => {
                println!("{kata:?} -> KONEK ERR {e:?}");
                continue;
            }
        };
        match client.transact_read(&kata).await {
            Ok((rows, _)) => {
                println!("{kata:?} -> OK rows={}", rows.len());
                if kata[0] == "/log/print" && kata.len() == 1 {
                    let mut topik: std::collections::BTreeMap<String, usize> =
                        std::collections::BTreeMap::new();
                    for r in rows.iter().take(2000) {
                        *topik
                            .entry(r.get_or("topics", "<kosong>").to_string())
                            .or_insert(0) += 1;
                    }
                    for (t, n) in topik.iter().take(12) {
                        println!("    topik {t} -> {n}");
                    }
                    println!("    total topik berbeda = {}", topik.len());
                }
            }
            Err(e) => println!("{kata:?} -> ERR {e:?}"),
        }
    }
}
