//! Konversi error lapisan bawah ke [`AppError`].

use crate::error::AppError;
use crate::mikrotik::MtError;

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::internal(format!("I/O gagal: {e}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::internal(format!("JSON tidak valid: {e}"))
    }
}

impl From<crate::store::StoreError> for AppError {
    fn from(e: crate::store::StoreError) -> Self {
        use crate::store::StoreError as S;
        let pesan = e.to_string();
        match e {
            S::Validation(m) => Self::validation(m),
            S::Conflict(m) => Self::conflict(m),
            S::NotFound(m) => Self::not_found(m),
            S::Io { .. } | S::Corrupt { .. } | S::Serialize(_) => Self::Internal(pesan),
        }
    }
}

impl From<MtError> for AppError {
    fn from(e: MtError) -> Self {
        let hint = e.hint();
        let pesan = e.to_string();
        let retryable = e.is_retryable();
        let login_gagal = e.is_login_failure();
        match e {
            MtError::Timeout => Self::RouterTimeout {
                message: pesan,
                hint,
            },
            MtError::Trap(m) if login_gagal => Self::RouterUnavailable {
                message: format!("Login ditolak RouterOS: {m}"),
                hint,
                retryable: false,
            },
            MtError::Trap(m) => Self::Validation(format!("RouterOS: {m}")),
            MtError::Auth(_) => Self::RouterUnavailable {
                message: pesan,
                hint,
                retryable: false,
            },
            MtError::Io(_) => Self::RouterUnavailable {
                message: pesan,
                hint,
                retryable,
            },
            MtError::Protocol(_) | MtError::Tls(_) => Self::RouterUnavailable {
                message: pesan,
                hint,
                retryable: false,
            },
        }
    }
}
