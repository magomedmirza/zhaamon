//! Konfigurasi runtime dan batas waktu server.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::time::Instant;

/// Batas waktu connect + login ke router.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(12);

/// Batas waktu satu percobaan operasi ke router, connect dan perintah.
/// Nilai awal 20 detik bisa diturunkan lewat `--attempt-timeout`.
static ATTEMPT_TIMEOUT_SECS: AtomicU64 = AtomicU64::new(20);

pub fn attempt_timeout() -> Duration {
    Duration::from_secs(ATTEMPT_TIMEOUT_SECS.load(Ordering::Relaxed))
}

pub fn set_attempt_timeout_secs(secs: u64) {
    ATTEMPT_TIMEOUT_SECS.store(secs, Ordering::Relaxed);
}

/// Batas waktu operasi tulis. Router yang diam tidak boleh menggantung WebView.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(20);

/// Jumlah percobaan operasi baca. Percobaan kedua biasanya langsung berhasil.
pub const READ_TRIES: usize = 2;

/// Jeda sebelum mencoba lagi, supaya router sibuk mendapat waktu pulih.
pub const RETRY_DELAY: Duration = Duration::from_millis(400);

/// Jaring terakhir di level HTTP. Permintaan yang melewati batas ini dipotong
/// dengan 504 JSON, bukan dibiarkan menggantung.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);

/// Tenggat kerja request, disisipkan middleware sebelum handler dipanggil.
#[derive(Clone, Copy)]
pub struct RequestDeadline(pub Instant);

/// Baca nilai argumen baris perintah dengan fallback.
pub fn arg_value(name: &str, default: &str) -> String {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
        .unwrap_or_else(|| default.to_string())
}
