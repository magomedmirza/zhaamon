use std::sync::atomic::{AtomicU64, Ordering};

mod bindings;
mod cookies;
mod hosts;
mod logs;
mod pools;
mod profiles;
mod status;
mod system;
mod users;

pub use bindings::{demo_binding_queues, demo_bindings};
pub use cookies::demo_cookies;
pub use hosts::demo_hosts;
pub use logs::demo_logs;
pub use pools::demo_ip_pools;
pub use profiles::{demo_hotspot_profiles, demo_hotspot_users, demo_profiles, DemoProfileRow};
pub use status::{demo_router_status, DemoStatus};
pub use system::{demo_schedulers, demo_scripts};
pub use users::{demo_active, demo_users};

pub const DEMO_ROS7_ID: &str = "demo-ros7";
pub const DEMO_ROS6_ID: &str = "demo-ros6";

pub fn is_demo(id: &str) -> bool {
    matches!(id, DEMO_ROS7_ID | DEMO_ROS6_ID)
}

pub fn demo_kind(id: &str) -> &'static str {
    if id == DEMO_ROS6_ID {
        "ros6"
    } else {
        "ros7"
    }
}

/// Pembangkit ID objek demo baru. Data awal memakai awalan berbeda
/// (`*c`, `*b`, `*q`, `*s`, `*sc`, `*p`) dengan nomor kecil, jadi penghitung
/// dimulai dari 100 supaya objek baru tidak punya `.id` kembar dengan data
/// awal (kembaran ini bikin limit queue demo salah pasang).
static DEMO_ID: AtomicU64 = AtomicU64::new(100);

pub fn next_demo_id(prefix: &str) -> String {
    format!("*{prefix}{}", DEMO_ID.fetch_add(1, Ordering::Relaxed))
}
