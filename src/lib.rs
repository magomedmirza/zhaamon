//! ZhaaMon: server lokal untuk memantau dan mengelola router MikroTik.
//!
//! Akar pustaka ini dipakai biner dan test integrasi. Handler hanya bergantung
//! pada modul di sini, bukan pada `main.rs`.

pub mod config;
pub mod error;
pub mod handlers;
pub mod middleware;
pub mod mikrotik;
pub mod retry;
pub mod routeros;
pub mod routes;
pub mod services;
pub mod state;
pub mod store;
