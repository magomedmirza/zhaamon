//! Status router untuk dashboard.

use serde::Serialize;
use serde_json::json;

use super::client::Client;
use super::error::MtError;
use super::record::Record;

/// Status router untuk dashboard (port dari `fetchRouterStatus` di TS).
#[derive(Debug, Serialize, Clone)]
pub struct RouterStatus {
    pub uptime: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub family: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major: Option<u32>,
    pub cpu_load: String,
    #[serde(default)]
    pub cpu: String,
    #[serde(default)]
    pub cpu_count: String,
    #[serde(default)]
    pub cpu_frequency: String,
    #[serde(default)]
    pub architecture_name: String,
    #[serde(default)]
    pub platform: String,
    pub free_memory: String,
    pub total_memory: String,
    pub board_name: String,
    pub model: String,
    pub date: String,
    pub time: String,
    pub hotspot_active: u64,
    pub hotspot_users: u64,
    /// `true` bila sebagian data gagal dibaca (router lambat / sebagian
    /// perintah ditolak). UI harus menandai angkanya "tidak lengkap" -
    /// jangan menampilkan `0`/`-` seolah-olah data asli.
    pub partial: bool,
    /// Bagian mana yang gagal dibaca (untuk ditampilkan ke user).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// Metadata `warnings` untuk klien i18n, sejajar indeksnya.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings_i18n: Vec<serde_json::Value>,
}

/// Catat kegagalan pembacaan sebagian; kembalikan `None` bila gagal.
fn opsional<T>(
    hasil: Result<T, MtError>,
    label: &str,
    key: &str,
    warnings: &mut Vec<String>,
    warnings_i18n: &mut Vec<serde_json::Value>,
) -> Option<T> {
    match hasil {
        Ok(v) => Some(v),
        Err(e) => {
            warnings.push(format!("{label}: {e}"));
            warnings_i18n.push(json!({
                "key": key,
                "params": { "detail": e.to_string() }
            }));
            None
        }
    }
}

/// User bawaan RouterOS yang tidak bisa dihapus - disembunyikan dari daftar,
/// antrean cetak, "hapus semua", dan hitungan jumlah user supaya tidak
/// membingungkan operator.
pub fn user_tersembunyi(name: &str) -> bool {
    matches!(name, "default-trial" | "default")
}

/// Ambil status router.
///
/// Hanya `/system/resource/print` yang dianggap wajib - kalau itu gagal,
/// seluruh permintaan gagal. Bagian lain (board, jam, jumlah user) kalau gagal
/// **tidak** ditelan diam-diam: dicatat di `warnings` + `partial = true` supaya
/// UI bisa bilang "data tidak lengkap" alih-alih menampilkan angka palsu.
pub async fn fetch_status(client: &mut Client) -> Result<RouterStatus, MtError> {
    let resource = client.comm_read("/system/resource/print", &[]).await?;

    let mut warnings = Vec::new();
    let mut warnings_i18n = Vec::new();
    // /system/routerboard/print di-skip: `board-name` sudah ada di
    // /system/resource/print, jadi satu perintah ekstra ini hanya memperlambat
    // router yang sibuk tanpa menambah informasi.
    let board: Vec<Record> = Vec::new();
    let clock = opsional(
        client.comm_read("/system/clock/print", &[]).await,
        "jam router",
        "status.warning.clock",
        &mut warnings,
        &mut warnings_i18n,
    );
    let active = opsional(
        client.count("/ip/hotspot/active/print").await,
        "jumlah user aktif",
        "status.warning.active",
        &mut warnings,
        &mut warnings_i18n,
    );
    let users = opsional(
        client.comm_read("/ip/hotspot/user/print", &[]).await,
        "jumlah user hotspot",
        "status.warning.users",
        &mut warnings,
        &mut warnings_i18n,
    );

    // board sudah Vec (kosong) - tidak perlu unwrap
    let clock = clock.unwrap_or_default();
    let partial = !warnings.is_empty();

    let res = resource.first();
    let brd = board.first();
    let clk = clock.first();

    let cpu_load = res
        .map(|r| {
            r.get("cpu-load")
                .map(|v| format!("{v}%"))
                .unwrap_or_else(|| "-".into())
        })
        .unwrap_or_else(|| "-".into());
    let cpu = res.and_then(|r| r.get("cpu")).unwrap_or("-").to_string();
    let cpu_count = res
        .and_then(|r| r.get("cpu-count"))
        .unwrap_or("-")
        .to_string();
    let cpu_frequency = res
        .and_then(|r| r.get("cpu-frequency"))
        .unwrap_or("-")
        .to_string();
    let architecture_name = res
        .and_then(|r| r.get("architecture-name"))
        .unwrap_or("-")
        .to_string();
    let platform = res
        .and_then(|r| r.get("platform"))
        .unwrap_or("-")
        .to_string();

    let version = res
        .map(|r| r.get_or("version", "-"))
        .unwrap_or("-")
        .to_string();
    let major = crate::services::routers::major_version(&version);
    let family = crate::services::routers::family_for_major(major)
        .map(str::to_string)
        .unwrap_or_default();
    Ok(RouterStatus {
        uptime: res
            .map(|r| r.get_or("uptime", "-"))
            .unwrap_or("-")
            .to_string(),
        version,
        family,
        major,
        cpu_load,
        cpu,
        cpu_count,
        cpu_frequency,
        architecture_name,
        platform,
        free_memory: res
            .map(|r| r.get_or("free-memory", "-"))
            .unwrap_or("-")
            .to_string(),
        total_memory: res
            .map(|r| r.get_or("total-memory", "-"))
            .unwrap_or("-")
            .to_string(),
        board_name: brd
            .and_then(|r| r.get("board-name"))
            .or_else(|| res.and_then(|r| r.get("board-name")))
            .unwrap_or("-")
            .to_string(),
        model: brd.map(|r| r.get_or("model", "")).unwrap_or("").to_string(),
        date: clk
            .map(|r| r.get_or("date", "-"))
            .unwrap_or("-")
            .to_string(),
        time: clk
            .map(|r| r.get_or("time", "-"))
            .unwrap_or("-")
            .to_string(),
        hotspot_active: active.unwrap_or(0),
        hotspot_users: users
            .as_deref()
            .map(|rows| {
                rows.iter()
                    .filter(|r| !user_tersembunyi(r.get_or("name", "")))
                    .count() as u64
            })
            .unwrap_or(0),
        partial,
        warnings,
        warnings_i18n,
    })
}
