use axum::{
    extract::{Path, State},
    Json,
};

use super::scripts::default_policy;
use crate::{
    error::AppResult,
    handlers::{demo, helpers::mt_client, profiles::CLOCK_V6},
    services::routers::detect_router_family,
    state::AppState,
};

// -- Pemasangan skema ZhaaMon sekali klik -------------------------------------

/// Nama tetap script & jadwal skema kadaluarsa ZhaaMon.
///
/// Keduanya harus SAMA supaya `on-event` jadwal
/// (`/system script run ZhaaMon-Voucher-Expiry`) menemukan scriptnya.
pub const NAMA_SKRIP_ZHAAMON: &str = "ZhaaMon-Voucher-Expiry";
/// Interval jadwal pengecekan (1 menit sudah cukup untuk hotspot kecil).
pub const INTERVAL_JADWAL_ZHAAMON: &str = "1m";

/// Script auto-reboot harian.
pub const NAMA_SKRIP_REBOOT: &str = "ZhaaMon-Auto-Reboot";
/// Jadwal reboot: 04:00 AM setiap hari.
pub const START_TIME_REBOOT: &str = "04:00:00";
pub const INTERVAL_JADWAL_REBOOT: &str = "1d";

/// Skema kedaluwarsa yang dipakai installer dan formulir tambah script.
///
/// Sifatnya aman & idempoten: hanya menonaktifkan user yang komentarnya
/// `ZHAAEXP=` dan sudah lewat waktunya; kalau NTP belum tersinkron ia cuma
/// mencatat peringatan. Tidak menyentuh user lain.
pub const SKEMA_KADALUARSA: &str = r#":if ([/system ntp client get status] = "synchronized") do={
    :local now [:timestamp]
    :foreach u in=[/ip hotspot user find where disabled=no] do={
        :local c [/ip hotspot user get $u comment]
        :if ([:pick $c 0 8] = "ZHAAEXP=") do={
            :local e [:totime [:pick $c 8 [:len $c]]]
            :if ([:typeof $e] = "time") do={
                :if (($e > 0s) && ($now >= $e)) do={
                    :local n [/ip hotspot user get $u name]
                    /ip hotspot user disable $u
                    :foreach session in=[/ip hotspot active find where user=$n] do={
                        /ip hotspot active remove $session
                    }
                    :log warning ("ZhaaMon voucher expired: " . $n)
                }
            }
        }
    }
} else={
    :log warning "ZhaaMon: expiry check skipped, NTP not synchronized"
}"#;

// Both families store UTC time intervals in ZHAAEXP, so vouchers survive a downgrade.
pub(super) fn voucher_source(source: &'static str, family: &str) -> std::borrow::Cow<'static, str> {
    if family != "ros6" {
        return source.into();
    }
    let guard = r#":local synced false
:if ([/system ntp client get enabled]) do={
    :do {
        :set synced ([/system ntp client get status] = "synchronized")
    } on-error={
        :local peer [:tostr [/system ntp client get last-update-from]]
        :set synced (([:len $peer] > 0) && ($peer != "0.0.0.0") && ($peer != "::"))
    }
}
:if ($synced) do={"#;
    source
        .replacen(
            r#":if ([/system ntp client get status] = "synchronized") do={"#,
            guard,
            1,
        )
        .replacen(
            ":local now [:timestamp]",
            &format!(":local zClock do={{\n{CLOCK_V6}}}\n    :local now [$zClock]"),
            1,
        )
        .into()
}

pub async fn voucher_expiry_template() -> Json<serde_json::Value> {
    expiry_template("ros7")
}

fn expiry_template(family: &str) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": NAMA_SKRIP_ZHAAMON,
        "source": voucher_source(SKEMA_KADALUARSA, family),
        "policy": default_policy(),
    }))
}

pub async fn router_voucher_expiry_template(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let family = if demo::is_demo(&id) {
        demo::demo_kind(&id).to_owned()
    } else {
        detect_router_family(&mut mt_client(&state, &id).await?).await?
    };
    Ok(expiry_template(&family))
}

/// Script auto-reboot harian.
pub const SKEMA_REBOOT: &str = r#":log warning "ZhaaMon: system reboot requested"
/system reboot"#;

/// Cleanup berjalan setiap tujuh hari dan menghapus voucher nonaktif yang sudah kedaluwarsa.
pub const NAMA_SKRIP_CLEANUP: &str = "ZhaaMon-Cleanup-Disabled";
pub const SKEMA_CLEANUP: &str = r#":if ([/system ntp client get status] = "synchronized") do={
    :local now [:timestamp]
    :local deleted 0
    :foreach u in=[/ip hotspot user find where disabled=yes] do={
        :local c [/ip hotspot user get $u comment]
        :if ([:pick $c 0 8] = "ZHAAEXP=") do={
            :local e [:totime [:pick $c 8 [:len $c]]]
            :if ([:typeof $e] = "time") do={
                :if (($e > 0s) && ($now >= $e)) do={
                    :local n [/ip hotspot user get $u name]
                    /ip hotspot user remove $u
                    :set deleted ($deleted + 1)
                    :log info ("ZhaaMon cleanup: removed expired user " . $n)
                }
            }
        }
    }
    :if ($deleted > 0) do={
        :log warning ("ZhaaMon cleanup: deleted " . $deleted . " expired user(s)")
    }
} else={
    :log warning "ZhaaMon: cleanup skipped, NTP not synchronized"
}"#;
