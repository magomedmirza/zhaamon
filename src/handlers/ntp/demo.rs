use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::handlers::demo::DEMO_ROS6_ID;
use crate::services::ntp::{NtpServer, NtpStatus, SntpSettings};

pub(super) struct DemoNtp {
    pub(super) enabled: bool,
    pub(super) servers: Vec<NtpServer>,
    pub(super) primary_ntp: String,
    pub(super) secondary_ntp: String,
    pub(super) server_dns_names: String,
}

impl DemoNtp {
    pub(super) fn status(&self, ros6: bool) -> NtpStatus {
        let selected = if self.enabled {
            if ros6 {
                let ip = [self.primary_ntp.as_str(), self.secondary_ntp.as_str()]
                    .into_iter()
                    .find(|ip| !ip.trim().is_empty() && !matches!(*ip, "0.0.0.0" | "::"));
                ip.map(|ip| NtpServer {
                    id: String::new(),
                    address: ip.to_string(),
                    resolved_address: ip.to_string(),
                    dynamic: false,
                    disabled: false,
                })
            } else {
                self.servers.iter().find(|server| !server.disabled).cloned()
            }
        } else {
            None
        };
        let status = match (self.enabled, selected.as_ref()) {
            (false, _) => "stopped",
            (true, Some(_)) => "synchronized",
            (true, None) => "waiting",
        };
        NtpStatus {
            enabled: self.enabled,
            status: status.into(),
            mode: if ros6 { "".into() } else { "unicast".into() },
            vrf: if ros6 { "".into() } else { "main".into() },
            synced_server: selected
                .as_ref()
                .map(|server| server.address.clone())
                .unwrap_or_default(),
            synced_stratum: selected.as_ref().map(|_| 2),
            system_offset: selected.as_ref().map(|_| "0 ms".into()).unwrap_or_default(),
        }
    }

    pub(super) fn sntp(&self) -> SntpSettings {
        let active = [self.primary_ntp.as_str(), self.secondary_ntp.as_str()]
            .into_iter()
            .find(|ip| !ip.trim().is_empty() && !matches!(*ip, "0.0.0.0" | "::"))
            .unwrap_or("");
        SntpSettings {
            primary_ntp: self.primary_ntp.clone(),
            secondary_ntp: self.secondary_ntp.clone(),
            server_dns_names: Some(self.server_dns_names.clone()),
            active_server: active.to_string(),
            last_update_from: if self.enabled && !active.is_empty() {
                active.to_string()
            } else {
                String::new()
            },
            last_update_before: if self.enabled && !active.is_empty() {
                "00:00:10".into()
            } else {
                String::new()
            },
        }
    }
}

pub(super) fn demo_ntp(id: &str) -> MutexGuard<'static, DemoNtp> {
    static ROS6: OnceLock<Mutex<DemoNtp>> = OnceLock::new();
    static ROS7: OnceLock<Mutex<DemoNtp>> = OnceLock::new();
    let cell = if id == DEMO_ROS6_ID { &ROS6 } else { &ROS7 };
    cell.get_or_init(|| {
        Mutex::new(DemoNtp {
            enabled: true,
            servers: vec![NtpServer {
                id: "ntp-demo".into(),
                address: "pool.ntp.org".into(),
                resolved_address: "192.0.2.123".into(),
                dynamic: false,
                disabled: false,
            }],
            primary_ntp: "162.159.200.1".into(),
            secondary_ntp: "162.159.200.123".into(),
            server_dns_names: "time.cloudflare.com".into(),
        })
    })
    .lock()
    .unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn demo_ntp_status(id: &str) -> NtpStatus {
    demo_ntp(id).status(id == DEMO_ROS6_ID)
}
