use super::{
    routers::{detect_router_family, family_name},
    RouterOps,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::{AppError, AppResult},
    mikrotik::{FromRecord, Record, RosBool},
};

#[derive(Serialize)]
pub(crate) struct NtpStatus {
    pub(crate) enabled: bool,
    pub(crate) status: String,
    pub(crate) mode: String,
    pub(crate) vrf: String,
    pub(crate) synced_server: String,
    pub(crate) synced_stratum: Option<u64>,
    pub(crate) system_offset: String,
}

impl FromRecord for NtpStatus {
    fn from_record(row: &Record) -> Self {
        let enabled = row.get_ros_bool_or("enabled", RosBool::NO).enabled();
        let peer = row.get_or("last-update-from", "");
        let status = row.get("status").filter(|s| !s.is_empty()).unwrap_or({
            if !enabled {
                "stopped"
            } else if !matches!(peer, "" | "0.0.0.0" | "::") {
                "synchronized"
            } else {
                "waiting"
            }
        });
        Self {
            enabled,
            status: status.into(),
            mode: row.get_or("mode", "").to_string(),
            vrf: row.get_or("vrf", "").to_string(),
            synced_server: row.get_or("synced-server", "").to_string(),
            synced_stratum: row.get_num("synced-stratum"),
            system_offset: row.get_or("system-offset", "").to_string(),
        }
    }
}

#[derive(Clone, Serialize)]
pub(crate) struct NtpServer {
    pub(crate) id: String,
    pub(crate) address: String,
    pub(crate) resolved_address: String,
    pub(crate) dynamic: bool,
    pub(crate) disabled: bool,
}

impl FromRecord for NtpServer {
    fn from_record(row: &Record) -> Self {
        Self {
            id: row.id().to_string(),
            address: row.get_or("address", "").to_string(),
            resolved_address: row.get_or("resolved-address", "").to_string(),
            dynamic: row.get_ros_bool_or("dynamic", RosBool::NO).enabled(),
            disabled: row.get_ros_bool_or("disabled", RosBool::NO).enabled(),
        }
    }
}

#[derive(Serialize)]
pub(crate) struct SntpSettings {
    pub(crate) primary_ntp: String,
    pub(crate) secondary_ntp: String,
    pub(crate) server_dns_names: Option<String>,
    pub(crate) active_server: String,
    pub(crate) last_update_from: String,
    pub(crate) last_update_before: String,
}

#[derive(Serialize)]
pub struct NtpClient {
    #[serde(flatten)]
    pub(crate) status: NtpStatus,
    pub(crate) servers: Vec<NtpServer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) sntp: Option<SntpSettings>,
}

pub(crate) fn require_ntp_family(family: &str) -> AppResult<()> {
    if family != "ros7" {
        return Err(AppError::validation(format!(
            "Daftar server NTP khusus RouterOS 7. {} memakai pengaturan SNTP Client.",
            family_name(family)
        )));
    }
    Ok(())
}

pub(crate) async fn require_ntp_menu(client: &mut impl RouterOps) -> AppResult<()> {
    let family = detect_router_family(client).await?;
    require_ntp_family(&family)
}

pub(crate) async fn read_ntp_status(client: &mut impl RouterOps) -> AppResult<NtpStatus> {
    Ok(NtpStatus::from_record(&read_client_record(client).await?))
}

pub(crate) async fn read_client_record(client: &mut impl RouterOps) -> AppResult<Record> {
    client
        .read("/system/ntp/client/print", &[])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("Status NTP Client tidak tersedia di router"))
}

pub(crate) async fn read_servers(client: &mut impl RouterOps) -> AppResult<Vec<NtpServer>> {
    Ok(client
        .read("/system/ntp/client/servers/print", &[])
        .await?
        .iter()
        .map(NtpServer::from_record)
        .collect())
}

#[derive(Deserialize)]
pub struct NtpClientReq {
    pub(crate) enabled: Option<RosBool>,
    pub(crate) primary_ntp: Option<String>,
    pub(crate) secondary_ntp: Option<String>,
    pub(crate) server_dns_names: Option<String>,
}

impl NtpClientReq {
    pub(crate) fn params(&self, family: &str) -> AppResult<Vec<(&str, &str)>> {
        let mut params = Vec::new();
        if let Some(enabled) = self.enabled {
            params.push(("enabled", enabled.as_str()));
        }
        for (key, value) in [
            ("primary-ntp", &self.primary_ntp),
            ("secondary-ntp", &self.secondary_ntp),
        ] {
            if let Some(ip) = value {
                let ip = ip.trim();
                let ip = if ip.is_empty() { "0.0.0.0" } else { ip };
                ip.parse::<std::net::IpAddr>().map_err(|_| {
                    AppError::validation(format!("Isi {key} dengan alamat IPv4 atau IPv6"))
                })?;
                params.push((key, ip));
            }
        }
        if let Some(names) = &self.server_dns_names {
            params.push(("server-dns-names", names.trim()));
        }
        if family != "ros6" && params.iter().any(|(key, _)| *key != "enabled") {
            return Err(AppError::validation(format!(
                "Gunakan daftar server NTP untuk {}",
                family_name(family)
            )));
        }
        if params.is_empty() {
            return Err(AppError::validation("Tidak ada pengaturan NTP yang diubah"));
        }
        Ok(params)
    }
}

pub(crate) async fn read_client(client: &mut impl RouterOps) -> AppResult<NtpClient> {
    let family = detect_router_family(client).await?;
    let row = read_client_record(client).await?;
    let status = NtpStatus::from_record(&row);
    if family == "ros6" {
        let sntp = SntpSettings {
            primary_ntp: row.get_or("primary-ntp", "").into(),
            secondary_ntp: row.get_or("secondary-ntp", "").into(),
            server_dns_names: row.get("server-dns-names").map(str::to_owned),
            active_server: row.get_or("active-server", "").into(),
            last_update_from: row.get_or("last-update-from", "").into(),
            last_update_before: row.get_or("last-update-before", "").into(),
        };
        return Ok(NtpClient {
            status,
            servers: Vec::new(),
            sntp: Some(sntp),
        });
    }
    let servers = read_servers(client).await?;
    Ok(NtpClient {
        status,
        servers,
        sntp: None,
    })
}

pub(crate) async fn update_client(
    client: &mut impl RouterOps,
    req: &NtpClientReq,
) -> AppResult<()> {
    let family = detect_router_family(client).await?;
    client
        .write("/system/ntp/client/set", &req.params(&family)?)
        .await?;
    Ok(())
}

pub(crate) fn validate_address(address: &str) -> AppResult<&str> {
    let address = address.trim();
    if address.is_empty() || address.contains(',') || address.chars().any(char::is_control) {
        return Err(AppError::validation(
            "Isi satu nama host atau alamat IP server NTP",
        ));
    }
    Ok(address)
}

pub(crate) fn editable_server(servers: &[NtpServer], sid: &str) -> AppResult<usize> {
    let index = servers
        .iter()
        .position(|server| !server.id.is_empty() && server.id == sid)
        .ok_or_else(|| AppError::not_found("Server NTP tidak ditemukan"))?;
    if servers[index].dynamic {
        return Err(AppError::validation(
            "Server NTP dinamis dikelola oleh RouterOS, misalnya lewat DHCP",
        ));
    }
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::fake_router::FakeRouter;

    #[tokio::test]
    async fn sntp_menolak_menu_server_v7() {
        let mut row = Record::new();
        row.insert("version", "6.49".into());
        let mut router = FakeRouter::with_rows("/system/resource/print", vec![row]);
        assert!(require_ntp_menu(&mut router).await.is_err());
        assert_eq!(router.calls(), ["read /system/resource/print 1"]);
    }

    #[test]
    fn alamat_server_tunggal() {
        assert_eq!(validate_address(" time.example ").unwrap(), "time.example");
        for invalid in ["", "a,b", "a\nb"] {
            assert!(validate_address(invalid).is_err());
        }
    }

    #[test]
    fn sntp_dan_daftar_server_terpisah_per_keluarga() {
        let sntp = NtpClientReq {
            enabled: None,
            primary_ntp: Some("192.0.2.10".into()),
            secondary_ntp: None,
            server_dns_names: None,
        };
        assert_eq!(
            sntp.params("ros6").unwrap(),
            [("primary-ntp", "192.0.2.10")]
        );
        assert!(sntp.params("ros7").is_err());

        let aktif = NtpClientReq {
            enabled: Some(RosBool::YES),
            primary_ntp: None,
            secondary_ntp: None,
            server_dns_names: None,
        };
        assert_eq!(aktif.params("ros7").unwrap(), [("enabled", "yes")]);
        assert_eq!(aktif.params("ros6").unwrap(), [("enabled", "yes")]);
    }
}
