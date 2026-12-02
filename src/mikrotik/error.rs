//! Error dari koneksi dan protokol RouterOS.

use std::fmt;

#[derive(Debug)]
pub enum MtError {
    Io(std::io::Error),
    Timeout,
    Auth(String),
    Tls(String),
    Trap(String),
    Protocol(String),
}

impl fmt::Display for MtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MtError::Io(e) => write!(f, "Koneksi gagal: {e}"),
            MtError::Timeout => write!(f, "Koneksi timeout"),
            MtError::Auth(m) => write!(f, "Autentikasi gagal: {m}"),
            MtError::Tls(m) => write!(f, "TLS RouterOS gagal: {m}"),
            MtError::Trap(m) => write!(f, "RouterOS: {m}"),
            MtError::Protocol(m) => write!(f, "Protokol tidak dikenal: {m}"),
        }
    }
}

impl std::error::Error for MtError {}

impl MtError {
    /// Saran perbaikan untuk user (muncul di UI HP).
    pub fn hint(&self) -> Option<&'static str> {
        match self {
            MtError::Timeout => Some(
                "Timeout \u{2014} cek: (1) IP router benar, (2) HP dan router satu jaringan/WiFi, \
                 (3) firewall router mengizinkan akses port API dari IP HP.",
            ),
            MtError::Io(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => Some(
                "Port ditolak (closed) \u{2014} layanan API mungkin mati. Aktifkan di router: \
                 IP \u{2192} Services \u{2192} aktifkan 'api' (8728) atau 'api-ssl' (8729), lalu cek firewall.",
            ),
            MtError::Io(_) => Some(
                "Koneksi terputus \u{2014} cek sinyal WiFi/AP isolation, dan pastikan IP router benar.",
            ),
            MtError::Auth(_) => Some(
                "Login gagal \u{2014} cek username & password API, gunakan user dengan grup 'full'. \
                 Router pre-6.43 (challenge MD5) belum didukung.",
            ),
            MtError::Trap(_) if self.is_login_failure() => Some(
                "Login ditolak RouterOS \u{2014} cek username/password dan grup user (harus 'full').",
            ),
            MtError::Tls(_) => Some(
                "Periksa sertifikat api-ssl dan sidik jari SHA-256 yang tersimpan.",
            ),
            MtError::Protocol(_) => Some(
                "Balasan tidak dikenal \u{2014} port mungkin bukan API RouterOS (tertukar dengan port lain?).",
            ),
            MtError::Trap(_) => None,
        }
    }

    /// Apakah `!trap` ini sebenarnya kegagalan login?
    ///
    /// RouterOS memakai beberapa ejaan ("login", "log in", "cannot log in"),
    /// jadi keduanya dicek. Dipakai oleh [`MtError::hint`] dan pemetaan
    /// `AppError` supaya klasifikasinya satu sumber.
    pub fn is_login_failure(&self) -> bool {
        match self {
            MtError::Trap(m) => {
                let m = m.to_lowercase();
                m.contains("login") || m.contains("log in")
            }
            _ => false,
        }
    }

    /// Error yang layak dicoba ulang: router sibuk / koneksi putus sesaat.
    ///
    /// Hanya dipakai untuk operasi BACA supaya tidak ada data yang dobel.
    pub fn is_retryable(&self) -> bool {
        match self {
            MtError::Timeout => true,
            MtError::Io(e) => matches!(
                e.kind(),
                std::io::ErrorKind::ConnectionRefused
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::BrokenPipe
                    | std::io::ErrorKind::UnexpectedEof
                    | std::io::ErrorKind::TimedOut
                    | std::io::ErrorKind::WouldBlock
            ),
            _ => false,
        }
    }
}

impl From<std::io::Error> for MtError {
    fn from(e: std::io::Error) -> Self {
        MtError::Io(e)
    }
}
