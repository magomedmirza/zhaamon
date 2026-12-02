//! Test untuk pengambilan status router.

use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;

use super::tests_common::baca_kalimat;
use super::*;

/// Router yang "diam": menerima koneksi + login, lalu **tidak pernah**
/// menjawab perintah berikutnya. Operasi baca maupun tulis harus berhenti
/// dengan `Timeout`, bukan menggantung selamanya.
#[tokio::test]
async fn router_diam_bikin_timeout_baca_dan_tulis() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        if baca_kalimat(&mut sock).await.is_none() {
            return;
        }
        let _ = sock
            .write_all(&encode_sentence(&["!done".to_string()]))
            .await;
        // Terus membaca (koneksi hidup) tapi tidak pernah menjawab.
        while baca_kalimat(&mut sock).await.is_some() {}
    });

    let mut client = Client::connect(
        addr.ip().to_string().as_str(),
        addr.port(),
        "admin",
        "pass",
        Duration::from_secs(5),
        None,
    )
    .await
    .unwrap();
    client.set_timeouts(Timeouts {
        read: Duration::from_millis(150),
        write: Duration::from_millis(150),
    });

    let baca = tokio::time::timeout(
        Duration::from_secs(5),
        client.comm_read("/system/resource/print", &[]),
    )
    .await
    .expect("operasi baca tidak boleh menggantung");
    assert!(matches!(baca, Err(MtError::Timeout)), "dapat {baca:?}");

    let tulis = tokio::time::timeout(
        Duration::from_secs(5),
        client.add("/ip/hotspot/user/add", &[("name", "x")]),
    )
    .await
    .expect("operasi tulis tidak boleh menggantung");
    assert!(matches!(tulis, Err(MtError::Timeout)), "dapat {tulis:?}");
}

/// Sebagian perintah gagal (router menolak `/system/clock/print`)
/// harus muncul sebagai `partial` + `warnings`, bukan diam-diam jadi 0.
// This test now checks the message code because it is available.
// The full rationale is in docs/quality/phase-6.md.
#[tokio::test]
async fn status_sebagian_gagal_dilaporkan() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        while let Some(isi) = baca_kalimat(&mut sock).await {
            let teks = String::from_utf8_lossy(&isi);
            // Satu balasan = daftar kalimat; tiap kalimat ditulis terpisah
            // (terminator 0), seperti RouterOS asli.
            let balasan: Vec<Vec<String>> = if teks.contains("/login") {
                vec![vec!["!done".into()]]
            } else if teks.contains("resource") {
                vec![
                    vec![
                        "!re".into(),
                        "=uptime=1d2h".into(),
                        "=cpu-load=5".into(),
                        "=cpu=QCA9533".into(),
                        "=cpu-count=1".into(),
                        "=cpu-frequency=650".into(),
                        "=architecture-name=mipsbe".into(),
                        "=platform=MikroTik".into(),
                    ],
                    vec!["!done".into()],
                ]
            } else if teks.contains("clock") {
                // Router menolak perintah ini (mis. belum didukung).
                vec![vec!["!trap".into(), "=message=no such command".into()]]
            } else if teks.contains("count-only") {
                vec![vec!["!done".into(), "=ret=3".into()]]
            } else if teks.contains("/ip/hotspot/user/print") {
                // Tiga user, satu di antaranya bawaan (`default`) yang
                // tidak boleh ikut dihitung.
                vec![
                    vec!["!re".into(), "=name=default".into()],
                    vec!["!re".into(), "=name=user1".into()],
                    vec!["!re".into(), "=name=user2".into()],
                    vec!["!done".into()],
                ]
            } else {
                vec![
                    vec!["!re".into(), "=date=2026-10-20".into()],
                    vec!["!done".into()],
                ]
            };
            for kalimat in balasan {
                if sock.write_all(&encode_sentence(&kalimat)).await.is_err() {
                    return;
                }
            }
        }
    });

    let mut client = Client::connect(
        addr.ip().to_string().as_str(),
        addr.port(),
        "admin",
        "pass",
        Duration::from_secs(5),
        None,
    )
    .await
    .unwrap();
    let status = fetch_status(&mut client).await.unwrap();

    assert!(status.partial, "harus ditandai tidak lengkap");
    assert_eq!(status.warnings.len(), 1, "{:?}", status.warnings);
    assert!(
        status.warnings[0].contains("jam router"),
        "{:?}",
        status.warnings
    );
    assert_eq!(status.warnings_i18n[0]["key"], "status.warning.clock");
    assert!(!status.warnings_i18n[0]["params"]["detail"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    // Data yang berhasil tetap terisi.
    assert_eq!(status.uptime, "1d2h");
    assert_eq!(status.cpu_load, "5%");
    assert_eq!(status.cpu, "QCA9533");
    assert_eq!(status.cpu_count, "1");
    assert_eq!(status.cpu_frequency, "650");
    assert_eq!(status.architecture_name, "mipsbe");
    assert_eq!(status.platform, "MikroTik");
    assert_eq!(status.hotspot_active, 3);
    // Dua user terhitung; user bawaan `default` tidak ikut.
    assert_eq!(status.hotspot_users, 2);
}
