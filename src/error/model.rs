//! Jenis error dan status HTTP yang menyertainya.

use axum::http::StatusCode;

/// Hasil operasi handler yang bisa gagal dengan [`AppError`].
pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug)]
pub enum AppError {
    /// 404, sumber daya dengan id itu tidak ada.
    NotFound(String),
    /// 422, input tidak valid atau perintah ditolak RouterOS.
    Validation(String),
    /// 409, bentrok dengan keadaan saat ini.
    Conflict(String),
    /// 502, router tidak bisa dihubungi atau login ditolak.
    RouterUnavailable {
        message: String,
        hint: Option<&'static str>,
        retryable: bool,
    },
    /// 504, router tidak menjawab dalam batas waktu.
    RouterTimeout {
        message: String,
        hint: Option<&'static str>,
    },
    /// 500, kesalahan sisi server.
    Internal(String),
    /// Tag i18n tambahan. Status, kode, dan pesan tetap berasal dari `inner`.
    Localized {
        inner: Box<AppError>,
        key: &'static str,
        params: serde_json::Value,
    },
}

impl AppError {
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }

    pub fn router_timeout(message: impl Into<String>) -> Self {
        Self::RouterTimeout {
            message: message.into(),
            hint: None,
        }
    }

    /// Tambahkan tag i18n tanpa mengubah status, kode, pesan, atau hint lama.
    pub fn with_i18n(self, key: &'static str, params: serde_json::Value) -> Self {
        Self::Localized {
            inner: Box::new(self),
            key,
            params,
        }
    }

    /// Tambahkan konteks di depan pesan tanpa mengubah status, kode, atau hint.
    pub fn with_context(self, prefix: impl AsRef<str>) -> Self {
        let prefix = prefix.as_ref();
        match self {
            Self::NotFound(m) => Self::NotFound(format!("{prefix}: {m}")),
            Self::Validation(m) => Self::Validation(format!("{prefix}: {m}")),
            Self::Conflict(m) => Self::Conflict(format!("{prefix}: {m}")),
            Self::Internal(m) => Self::Internal(format!("{prefix}: {m}")),
            Self::RouterUnavailable {
                message,
                hint,
                retryable,
            } => Self::RouterUnavailable {
                message: format!("{prefix}: {message}"),
                hint,
                retryable,
            },
            Self::RouterTimeout { message, hint } => Self::RouterTimeout {
                message: format!("{prefix}: {message}"),
                hint,
            },
            Self::Localized { inner, key, params } => Self::Localized {
                inner: Box::new((*inner).with_context(prefix)),
                key,
                params,
            },
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::RouterUnavailable { .. } => StatusCode::BAD_GATEWAY,
            Self::RouterTimeout { .. } => StatusCode::GATEWAY_TIMEOUT,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Localized { inner, .. } => inner.status(),
        }
    }

    /// Kode mesin stabil untuk dipakai UI, bukan pesan yang bisa berubah.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "not_found",
            Self::Validation(_) => "validation",
            Self::Conflict(_) => "conflict",
            Self::RouterUnavailable { .. } => "router_unavailable",
            Self::RouterTimeout { .. } => "router_timeout",
            Self::Internal(_) => "internal",
            Self::Localized { inner, .. } => inner.code(),
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::NotFound(m) | Self::Validation(m) | Self::Conflict(m) | Self::Internal(m) => m,
            Self::RouterUnavailable { message, .. } | Self::RouterTimeout { message, .. } => {
                message
            }
            Self::Localized { inner, .. } => inner.message(),
        }
    }

    /// Saran perbaikan untuk pengguna.
    pub fn hint(&self) -> Option<&'static str> {
        match self {
            Self::RouterUnavailable { hint, .. } | Self::RouterTimeout { hint, .. } => *hint,
            Self::Localized { inner, .. } => inner.hint(),
            _ => None,
        }
    }

    /// Boleh dicoba ulang? Dipakai [`crate::retry::with_retry`] untuk operasi baca.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::RouterTimeout { .. } => true,
            Self::RouterUnavailable { retryable, .. } => *retryable,
            Self::Localized { inner, .. } => inner.is_retryable(),
            _ => false,
        }
    }

    /// Kunci terjemahan. Error tanpa tag memakai kunci berdasarkan kode lama.
    pub fn i18n_key(&self) -> &'static str {
        match self {
            Self::Localized { key, .. } => key,
            other => match other.code() {
                "not_found" => "error.not_found",
                "validation" => "error.validation",
                "conflict" => "error.conflict",
                "router_unavailable" => "error.router_unavailable",
                "router_timeout" => "error.router_timeout",
                _ => "error.internal",
            },
        }
    }

    /// Parameter terjemahan. Error tanpa tag memakai objek kosong.
    pub fn i18n_params(&self) -> serde_json::Value {
        match self {
            Self::Localized { params, .. } => params.clone(),
            _ => serde_json::json!({}),
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.message(), self.code())
    }
}

impl std::error::Error for AppError {}
