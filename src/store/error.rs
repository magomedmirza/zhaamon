//! Kegagalan di lapisan penyimpanan.

use std::io;
use std::path::{Path, PathBuf};

/// Kegagalan di lapisan penyimpanan (belum tahu HTTP; dipetakan di `error.rs`).
#[derive(Debug)]
pub enum StoreError {
    /// Input tidak valid (nama kosong, port 0) -> 422.
    Validation(String),
    /// Bentrok data (dua router dengan host sama) -> 409.
    Conflict(String),
    /// Data yang diminta tidak ada -> 404.
    NotFound(String),
    /// File tidak bisa dibaca/ditulis -> 500.
    Io { path: PathBuf, source: io::Error },
    /// File ada tapi isinya tidak bisa di-parse; sudah dipindahkan -> 500.
    Corrupt {
        path: PathBuf,
        moved_to: PathBuf,
        reason: String,
    },
    /// Gagal menyusun JSON -> 500.
    Serialize(String),
}

impl StoreError {
    pub(super) fn io(path: &Path, source: io::Error) -> Self {
        StoreError::Io {
            path: path.to_path_buf(),
            source,
        }
    }
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Validation(m) | StoreError::Conflict(m) | StoreError::NotFound(m) => {
                write!(f, "{m}")
            }
            StoreError::Io { path, source } => {
                write!(f, "gagal mengakses {}: {source}", path.display())
            }
            StoreError::Corrupt {
                path,
                moved_to,
                reason,
            } => write!(
                f,
                "file konfigurasi {} rusak ({reason}) dan sudah dipindahkan ke {}; \
                 tambahkan router lagi atau pulihkan file itu",
                path.display(),
                moved_to.display()
            ),
            StoreError::Serialize(m) => write!(f, "gagal menyusun JSON: {m}"),
        }
    }
}

impl std::error::Error for StoreError {}
