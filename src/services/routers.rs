use std::time::{Duration, Instant};

use crate::{
    error::{AppError, AppResult},
    mikrotik::{fetch_status, RouterStatus},
    retry::{connect_by_id, with_retry},
    state::AppState,
    store::{RouterPatch, RouterPublic},
};

use super::RouterOps;

pub(crate) fn major_version(version: &str) -> Option<u32> {
    version
        .trim()
        .split('.')
        .next()
        .and_then(|major| major.parse::<u32>().ok())
}

pub(crate) fn family_for_major(major: Option<u32>) -> Option<&'static str> {
    match major {
        Some(6) => Some("ros6"),
        Some(7) => Some("ros7"),
        Some(8..) => Some("ros8plus"),
        _ => None,
    }
}

pub(crate) fn family_name(family: &str) -> &'static str {
    match family {
        "ros6" => "RouterOS 6",
        "ros7" => "RouterOS 7",
        "ros8plus" => "RouterOS 8+",
        _ => "RouterOS",
    }
}

fn supported_family(family: &str, version: &str) -> AppResult<String> {
    match family {
        "ros6" | "ros7" => Ok(family.to_string()),
        "ros8plus" => Err(AppError::validation(format!(
            "RouterOS 8+ terdeteksi ({version}). ZhaaMon menyiapkan adapter versi, tetapi ROS 8+ belum didukung sampai perilakunya diverifikasi."
        ))),
        _ => Err(AppError::validation(format!(
            "Versi RouterOS tidak didukung ({version})"
        ))),
    }
}

pub(crate) async fn detect_router_family(client: &mut impl RouterOps) -> AppResult<String> {
    let rows = client
        .read("/system/resource/print", &[(".proplist", "version")])
        .await?;
    let version = rows
        .first()
        .and_then(|row| row.get("version"))
        .ok_or_else(|| AppError::validation("Versi RouterOS tidak tersedia"))?;
    let major = major_version(version);
    let family = family_for_major(major).ok_or_else(|| {
        AppError::validation(format!("Versi RouterOS tidak didukung ({version})"))
    })?;
    supported_family(family, version)
}

pub(crate) fn update(state: &AppState, id: &str, patch: RouterPatch) -> AppResult<RouterPublic> {
    let router = state.store.update(id, patch)?;
    state.status_cache.lock().unwrap().remove(id);
    Ok(router.into())
}

pub(crate) fn delete(state: &AppState, id: &str) -> AppResult<()> {
    state.store.remove(id)?;
    state.status_cache.lock().unwrap().remove(id);
    Ok(())
}

pub async fn mt_status(state: &AppState, id: &str) -> AppResult<RouterStatus> {
    const TTL: Duration = Duration::from_secs(5);
    // cek cache
    {
        let cache = state.status_cache.lock().unwrap();
        if let Some((cached, when)) = cache.get(id) {
            if when.elapsed() < TTL {
                return Ok(cached.clone());
            }
        }
    }
    let result = with_retry(|| async {
        let mut client = connect_by_id(state, id).await?;
        Ok(fetch_status(&mut client).await?)
    })
    .await?;
    {
        let mut cache = state.status_cache.lock().unwrap();
        cache.insert(id.to_string(), (result.clone(), Instant::now()));
    }
    Ok(result)
}

#[cfg(test)]
mod version_tests {
    use super::*;
    use crate::mikrotik::Record;
    use crate::services::fake_router::FakeRouter;
    use crate::store::Store;

    #[tokio::test]
    async fn deteksi_versi_dari_resource() {
        for (version, family) in [("6.49", "ros6"), ("7.20", "ros7")] {
            let mut row = Record::new();
            row.insert("version", version.to_owned());
            let mut router = FakeRouter::with_rows("/system/resource/print", vec![row]);
            assert_eq!(detect_router_family(&mut router).await.unwrap(), family);
            assert_eq!(router.calls(), ["read /system/resource/print 1"]);
        }

        let mut row = Record::new();
        row.insert("version", "8.0beta1".to_owned());
        let mut router = FakeRouter::with_rows("/system/resource/print", vec![row]);
        let err = detect_router_family(&mut router).await.unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        assert!(err.to_string().contains("RouterOS 8+"));
    }

    #[tokio::test]
    async fn cache_kedaluwarsa_membaca_ulang_id_router() {
        let state = AppState {
            store: std::sync::Arc::new(Store::with_file(
                std::env::temp_dir()
                    .join(uuid::Uuid::new_v4().to_string())
                    .join("routers.json"),
            )),
            ..Default::default()
        };
        let status = RouterStatus {
            uptime: String::new(),
            version: "7.20".into(),
            family: "ros7".into(),
            major: Some(7),
            cpu_load: String::new(),
            cpu: String::new(),
            cpu_count: String::new(),
            cpu_frequency: String::new(),
            architecture_name: String::new(),
            platform: String::new(),
            free_memory: String::new(),
            total_memory: String::new(),
            board_name: String::new(),
            model: String::new(),
            date: String::new(),
            time: String::new(),
            hotspot_active: 0,
            hotspot_users: 0,
            partial: false,
            warnings: vec![],
            warnings_i18n: vec![],
        };
        let now = Instant::now();
        for age in [0, 5] {
            state.status_cache.lock().unwrap().insert(
                "r1".into(),
                (status.clone(), now - Duration::from_secs(age)),
            );
            let result = mt_status(&state, "r1").await;
            if age == 0 {
                assert_eq!(result.unwrap().version, "7.20");
            } else {
                assert!(matches!(result, Err(AppError::NotFound(_))));
            }
        }
    }

    #[test]
    fn versi_dibedakan_per_router() {
        assert_eq!(
            family_for_major(major_version("6.49.23 (stable)")),
            Some("ros6")
        );
        assert_eq!(
            family_for_major(major_version("7.18.2 (stable)")),
            Some("ros7")
        );
        assert_eq!(
            family_for_major(major_version("8.0beta1")),
            Some("ros8plus")
        );
        assert_eq!(family_for_major(major_version("")), None);
    }
}
