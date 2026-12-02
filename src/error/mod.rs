//! Model error bertipe untuk API.
//!
//! Satu tipe [`AppError`] dipakai seluruh handler. Status HTTP ditentukan jenis
//! error, bukan selalu 500. Respons JSON memakai field `error`, `code`,
//! opsional `hint`, dan `i18n` sebagai tambahan (kunci dan parameter).

mod convert;
mod extractor;
mod http;
mod model;

#[cfg(test)]
mod tests;

pub use extractor::AppJson;
pub use model::{AppError, AppResult};
