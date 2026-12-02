//! Aturan bisnis yang dipakai lebih dari satu handler.
//!
//! Handler boleh memvalidasi bentuk request, lalu memanggil satu service.
//! Percabangan aturan bisnis di handler menjadi tanda service belum dipindah.

mod router_ops;

pub use router_ops::RouterOps;

pub(crate) mod routers;

pub(crate) mod bindings;
#[cfg(test)]
pub(crate) mod fake_router;
pub(crate) mod limit_sync;
pub(crate) mod ntp;
pub(crate) mod profiles;
pub(crate) mod setup;
pub(crate) mod vouchers;

pub(crate) mod binding_limits;
pub(crate) mod queue_monitor;
#[cfg(test)]
mod tests;
pub(crate) mod users;
