//! Pemetaan [`AppError`] ke respons HTTP.

use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::error::AppError;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let mut body = json!({ "error": self.message(), "code": self.code() });
        if let Some(hint) = self.hint() {
            body["hint"] = Value::String(hint.to_string());
        }
        body["i18n"] = json!({
            "key": self.i18n_key(),
            "params": self.i18n_params(),
        });
        (status, Json(body)).into_response()
    }
}
