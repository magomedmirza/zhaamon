use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::{
    handlers::devices::{nama_queue, tag_queue, BindingQueueRow, BindingRow},
    mikrotik::RosBool,
};

fn demo_bindings_list() -> Vec<BindingRow> {
    vec![
        BindingRow {
            id: "*b1".into(),
            mac: "AA:BB:CC:00:01:30".into(),
            address: "10.10.10.30".into(),
            binding_type: "bypassed".into(),
            server: "hotspot1".into(),
            comment: "Kios milik desa".into(),
            disabled: RosBool::NO,
            limit_down: None,
            limit_up: None,
            ip_aktif: None,
        },
        BindingRow {
            id: "*b2".into(),
            mac: "AA:BB:CC:00:01:31".into(),
            address: "10.10.10.31".into(),
            binding_type: "blocked".into(),
            server: "hotspot1".into(),
            comment: "Perangkat diblokir".into(),
            disabled: RosBool::NO,
            limit_down: None,
            limit_up: None,
            ip_aktif: None,
        },
        BindingRow {
            id: "*b3".into(),
            mac: "AA:BB:CC:00:01:32".into(),
            address: "10.10.10.32".into(),
            binding_type: "regular".into(),
            server: "all".into(),
            comment: "Cadangan".into(),
            disabled: RosBool::YES,
            limit_down: None,
            limit_up: None,
            ip_aktif: None,
        },
    ]
}

fn demo_bindings_cell() -> &'static Mutex<Vec<BindingRow>> {
    static CELL: OnceLock<Mutex<Vec<BindingRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_bindings_list()))
}

/// IP binding demo yang bisa diubah/dihapus selama server berjalan.
pub fn demo_bindings() -> MutexGuard<'static, Vec<BindingRow>> {
    demo_bindings_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Simple queue demo - satu binding awal sudah diberi limit supaya kolom
/// "Limit" di tabel bisa langsung dilihat di mode demo.
fn demo_binding_queues_list() -> Vec<BindingQueueRow> {
    vec![BindingQueueRow {
        // `*q0` sengaja di luar rentang `next_demo_id` (mulai dari 100) supaya
        // queue baru tidak punya `.id` kembar dengan data awal.
        id: "*q0".into(),
        name: nama_queue("AA:BB:CC:00:01:30"),
        target: "10.10.10.30/32".into(),
        max_limit: "2M/10M".into(),
        comment: tag_queue("AA:BB:CC:00:01:30"),
        disabled: RosBool::NO,
    }]
}

fn demo_binding_queues_cell() -> &'static Mutex<Vec<BindingQueueRow>> {
    static CELL: OnceLock<Mutex<Vec<BindingQueueRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_binding_queues_list()))
}

/// Queue limit demo yang bisa ditambah/diubah/dihapus selama server berjalan.
pub fn demo_binding_queues() -> MutexGuard<'static, Vec<BindingQueueRow>> {
    demo_binding_queues_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
