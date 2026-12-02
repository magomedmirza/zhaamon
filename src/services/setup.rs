use serde_json::json;

use super::{
    bindings::{INTERVAL_SYNC_LIMIT, KOMENTAR_SYNC_LIMIT, NAMA_SYNC_LIMIT, SKEMA_SYNC_LIMIT},
    RouterOps,
};
use crate::{
    error::AppResult,
    handlers::system::{
        default_policy, ZhaaMonSetupHasil, ZhaaMonSetupStatus, INTERVAL_JADWAL_REBOOT,
        INTERVAL_JADWAL_ZHAAMON, NAMA_SKRIP_CLEANUP, NAMA_SKRIP_REBOOT, NAMA_SKRIP_ZHAAMON,
        SKEMA_REBOOT, START_TIME_REBOOT,
    },
};

struct Component<'a> {
    name: &'static str,
    source: &'a str,
    interval: &'static str,
    start: Option<&'static str>,
    policy: &'static str,
    comments: [&'static str; 2],
    present: [bool; 2],
    added: [&'static str; 2],
    updated: [&'static str; 2],
}

pub(crate) async fn install(
    router: &mut impl RouterOps,
    status: &ZhaaMonSetupStatus,
    overwrite: bool,
    expiry: &str,
    cleanup: &str,
) -> AppResult<Vec<&'static str>> {
    let components = [
        Component {
            name: NAMA_SKRIP_ZHAAMON,
            source: expiry,
            interval: INTERVAL_JADWAL_ZHAAMON,
            start: None,
            policy: default_policy(),
            comments: ["Pemeriksaan kadaluarsa voucher ZhaaMon"; 2],
            present: [status.script_ada, status.jadwal_ada],
            added: ["script", "jadwal"],
            updated: ["isi script diperbarui", "jadwal diperbarui"],
        },
        Component {
            name: NAMA_SKRIP_REBOOT,
            source: SKEMA_REBOOT,
            interval: INTERVAL_JADWAL_REBOOT,
            start: Some(START_TIME_REBOOT),
            policy: "reboot,read,write,policy,test",
            comments: [
                "Auto-reboot harian (04:00 AM)",
                "Auto-reboot harian jam 04:00 AM",
            ],
            present: [status.script_reboot_ada, status.jadwal_reboot_ada],
            added: ["script reboot", "jadwal reboot"],
            updated: ["script reboot diperbarui", "jadwal reboot diperbarui"],
        },
        Component {
            name: NAMA_SKRIP_CLEANUP,
            source: cleanup,
            interval: "7d",
            start: Some("00:00:00"),
            policy: default_policy(),
            comments: [
                "Hapus voucher ZHAAEXP yang nonaktif dan melewati masa berlaku",
                "Cleanup voucher kedaluwarsa setiap 7 hari pukul 00:00",
            ],
            present: [status.script_cleanup_ada, status.jadwal_cleanup_ada],
            added: ["script cleanup", "jadwal cleanup"],
            updated: ["script cleanup diperbarui", "jadwal cleanup diperbarui"],
        },
        Component {
            name: NAMA_SYNC_LIMIT,
            source: SKEMA_SYNC_LIMIT,
            interval: INTERVAL_SYNC_LIMIT,
            start: None,
            policy: default_policy(),
            comments: [KOMENTAR_SYNC_LIMIT; 2],
            present: [status.script_sync_ada, status.jadwal_sync_ada],
            added: ["script sync limit", "jadwal sync limit"],
            updated: [
                "isi script sync limit diperbarui",
                "jadwal sync limit diperbarui",
            ],
        },
    ];
    let mut changes = Vec::new();
    for item in components {
        let event = format!("/system script run {}", item.name);
        for (i, path) in ["/system/script", "/system/scheduler"]
            .into_iter()
            .enumerate()
        {
            if item.present[i] && !overwrite {
                continue;
            }
            let sync = item.name == NAMA_SYNC_LIMIT;
            let id = if item.present[i] || sync {
                router
                    .read(&format!("{path}/print"), &[])
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .find(|r| r.get("name") == Some(item.name))
                    .map(|r| r.id().to_owned())
            } else {
                None
            };
            let mut params = if i == 0 {
                vec![("source", item.source)]
            } else {
                let mut schedule = vec![("on-event", event.as_str()), ("interval", item.interval)];
                if let Some(start) = item.start {
                    schedule.push(("start-time", start));
                }
                schedule
            };
            if i == 0 && (id.is_none() || sync) {
                params.push(("policy", item.policy));
            }
            if let Some(id) = id {
                router.set(&format!("{path}/set"), &id, &params).await?;
                changes.push(item.updated[i]);
            } else if !item.present[i] || sync {
                params.extend([("name", item.name), ("comment", item.comments[i])]);
                router.add(&format!("{path}/add"), &params).await?;
                changes.push(item.added[i]);
            }
        }
    }
    if let Some(script) = router
        .read("/system/script/print", &[])
        .await
        .unwrap_or_default()
        .iter()
        .find(|r| r.get("name") == Some(NAMA_SYNC_LIMIT))
    {
        let _ = router
            .write("/system/script/run", &[(".id", script.id())])
            .await;
    }
    Ok(changes)
}

pub(crate) fn result(
    akhir: ZhaaMonSetupStatus,
    dibuat: Vec<impl std::borrow::Borrow<str>>,
) -> ZhaaMonSetupHasil {
    let mut catatan = Vec::new();
    let mut catatan_i18n = Vec::new();
    if !akhir.ntp_siap {
        catatan.push(format!(
            "NTP router belum tersinkron (status: \"{}\"). Skema tetap terpasang, tapi pengecekan baru berjalan setelah NTP sinkron \u{2014} aktifkan NTP client di router dan tunggu beberapa menit.",
            akhir.ntp_status
        ));
        catatan_i18n.push(json!({
            "key": "setup.note.ntp_unsynced",
            "params": { "status": akhir.ntp_status.clone() }
        }));
    }
    if akhir.profil_onlogin == 0 {
        catatan.push(
            "Isi Masa berlaku voucher di Profil Pengguna lalu simpan agar on-login mencatat waktu kedaluwarsa saat login pertama."
                .to_string(),
        );
        catatan_i18n.push(json!({
            "key": "setup.note.expiry_missing",
            "params": {}
        }));
    }
    if dibuat.is_empty() {
        catatan.push(
            "Skema ZhaaMon sudah terpasang sebelumnya \u{2014} tidak ada yang diubah.".to_string(),
        );
        catatan_i18n.push(json!({
            "key": "setup.note.already_installed",
            "params": {}
        }));
    }

    ZhaaMonSetupHasil {
        ok: true,
        dibuat: if dibuat.is_empty() {
            "tidak ada".to_string()
        } else {
            dibuat.join(" + ")
        },
        status: akhir,
        catatan,
        catatan_i18n,
    }
}
