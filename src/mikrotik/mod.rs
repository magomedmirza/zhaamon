//! Client RouterOS API (port 8728) - protokol biner length-encoded kata.
//! Port dari `apps/api/src/services/mikrotik.ts` (ZhaaMon v3 routeros_api).
//!
//! Catatan: auth modern (RouterOS 6.43+/7.x, password plain) saja.
//! Router pre-6.43 (challenge MD5) belum didukung.

mod client;
mod codec;
mod error;
mod record;
mod status;
mod stream;

#[cfg(test)]
mod tests_client;
#[cfg(test)]
mod tests_codec;
#[cfg(test)]
mod tests_common;
#[cfg(test)]
mod tests_router_nyata;
#[cfg(test)]
mod tests_status;

pub use client::Client;
pub use codec::{decode_len, encode_len, encode_sentence};
pub use error::MtError;
pub use record::{FromRecord, Record, RosBool};
pub use status::{fetch_status, user_tersembunyi, RouterStatus};
pub(crate) use stream::parse_tls_fingerprint;
pub use stream::{Stream, Timeouts, READ_TIMEOUT, WRITE_TIMEOUT};
