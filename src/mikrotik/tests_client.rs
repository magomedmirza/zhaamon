//! Test untuk klien RouterOS dengan router mock.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::tests_common::baca_kalimat;
use super::*;

#[tokio::test]
async fn mock_router_transact() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    // "Router" mock: layani banyak kalimat (login + print),
    // balas !re + !done untuk setiap kalimat yang diterima.
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        loop {
            // baca satu kalimat sampai terminator 0
            let mut byte = [0u8; 1];
            loop {
                match sock.read_exact(&mut byte).await {
                    Ok(_) => {}
                    Err(_) => return,
                }
                if byte[0] == 0 {
                    break;
                }
            }
            let reply = encode_sentence(&[
                "!re".to_string(),
                "=name=RouterA".to_string(),
                "=version=7.15".to_string(),
            ]);
            let _ = sock.write_all(&reply).await;
            let _ = sock
                .write_all(&encode_sentence(&["!done".to_string()]))
                .await;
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
    let (rows, done) = client
        .transact(&["/system/identity/print".to_string()])
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name").unwrap(), "RouterA");
    assert_eq!(rows[0].get("version").unwrap(), "7.15");
    assert!(done.get("ret").is_none());
}

#[tokio::test]
async fn mock_router_trap() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut byte = [0u8; 1];
        loop {
            if sock.read_exact(&mut byte).await.is_err() {
                return;
            }
            if byte[0] == 0 {
                break;
            }
        }
        let reply = encode_sentence(&[
            "!trap".to_string(),
            "=message=no such directory".to_string(),
        ]);
        let _ = sock.write_all(&reply).await;
        let _ = sock
            .write_all(&encode_sentence(&["!done".to_string()]))
            .await;
        tokio::time::sleep(Duration::from_millis(200)).await;
    });

    let mut client = Client {
        stream: Stream::Plain(TcpStream::connect(addr).await.unwrap()),
        timeouts: Timeouts::default(),
    };
    let err = client
        .transact(&["/bad/command".to_string()])
        .await
        .unwrap_err();
    assert!(matches!(err, MtError::Trap(m) if m == "no such directory"));
}

/// Setelah `!trap` (+ `!done`), perintah berikutnya di koneksi yang sama
/// harus tetap terbaca benar. Dulu klien berhenti di `!trap` tanpa membaca
/// `!done` sisa, sehingga balasan perintah berikutnya tertukar.
#[tokio::test]
async fn mock_router_trap_lalu_perintah_lagi() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        if baca_kalimat(&mut sock).await.is_none() {
            return;
        }
        let _ = sock
            .write_all(&encode_sentence(&[
                "!trap".to_string(),
                "=message=no such item".to_string(),
            ]))
            .await;
        let _ = sock
            .write_all(&encode_sentence(&["!done".to_string()]))
            .await;
        if baca_kalimat(&mut sock).await.is_none() {
            return;
        }
        let _ = sock
            .write_all(&encode_sentence(&[
                "!re".to_string(),
                "=name=RouterB".to_string(),
            ]))
            .await;
        let _ = sock
            .write_all(&encode_sentence(&["!done".to_string()]))
            .await;
        tokio::time::sleep(Duration::from_millis(200)).await;
    });

    let mut client = Client {
        stream: Stream::Plain(TcpStream::connect(addr).await.unwrap()),
        timeouts: Timeouts::default(),
    };
    let err = client
        .transact(&["/bad/command".to_string()])
        .await
        .unwrap_err();
    assert!(matches!(err, MtError::Trap(m) if m == "no such item"));

    let (rows, _) = client
        .transact(&["/good/command".to_string()])
        .await
        .expect("perintah setelah trap harus tetap terbaca");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name").unwrap(), "RouterB");
}
