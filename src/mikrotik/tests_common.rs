//! Helper bersama untuk test klien RouterOS.

use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

/// Baca satu kalimat RouterOS (sampai terminator 0). `None` bila koneksi
/// ditutup. Cukup untuk test: semua kata di sini pendek (< 128 byte) jadi
/// tidak ada byte 0 di tengah.
pub(super) async fn baca_kalimat(sock: &mut TcpStream) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        sock.read_exact(&mut byte).await.ok()?;
        if byte[0] == 0 {
            return Some(buf);
        }
        buf.push(byte[0]);
    }
}
