use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::handlers::devices::HostRow;

fn demo_hosts_list() -> Vec<HostRow> {
    vec![
        HostRow {
            id: "*h1".into(),
            mac: "AA:BB:CC:00:01:21".into(),
            hostname: Some("laptop-pos".into()),
            hostname_source: Some("dhcp"),
            mac_active: "yes".into(),
            address: "10.10.10.21".into(),
            server: "hotspot1".into(),
            comment: "user001".into(),
            status: "Authorized".into(),
        },
        HostRow {
            id: "*h2".into(),
            mac: "AA:BB:CC:00:01:22".into(),
            hostname: Some("ponsel-kasir".into()),
            hostname_source: Some("dhcp"),
            mac_active: "no".into(),
            address: "10.10.10.22".into(),
            server: "hotspot1".into(),
            comment: "vip_keluarga".into(),
            status: "Bypassed".into(),
        },
        HostRow {
            id: "*h3".into(),
            mac: "AA:BB:CC:00:01:23".into(),
            hostname: Some("printer-warung".into()),
            hostname_source: Some("arp-comment"),
            mac_active: "no".into(),
            address: "10.10.10.23".into(),
            server: "hotspot1".into(),
            comment: "kios_warung".into(),
            status: "Dynamic".into(),
        },
        HostRow {
            id: "*h4".into(),
            mac: "AA:BB:CC:00:01:24".into(),
            hostname: None,
            hostname_source: None,
            mac_active: "no".into(),
            address: "10.10.10.24".into(),
            server: "hotspot1".into(),
            comment: "Belum login".into(),
            status: "Static".into(),
        },
        HostRow {
            id: "*h5".into(),
            mac: "AA:BB:CC:00:01:30".into(),
            hostname: Some("kios-desa".into()),
            hostname_source: Some("arp-comment"),
            mac_active: "no".into(),
            address: "10.10.10.30".into(),
            server: "hotspot1".into(),
            comment: "".into(),
            status: "Bypassed".into(),
        },
    ]
}

fn demo_hosts_cell() -> &'static Mutex<Vec<HostRow>> {
    static CELL: OnceLock<Mutex<Vec<HostRow>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(demo_hosts_list()))
}

/// Host/perangkat demo yang bisa dihapus selama server berjalan.
pub fn demo_hosts() -> MutexGuard<'static, Vec<HostRow>> {
    demo_hosts_cell().lock().unwrap_or_else(|e| e.into_inner())
}
