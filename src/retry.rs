//! Percobaan ulang untuk operasi baca dan koneksi ke router tersimpan.

use crate::config::{attempt_timeout, CONNECT_TIMEOUT, READ_TRIES, RETRY_DELAY, WRITE_TIMEOUT};
use crate::error::{AppError, AppResult};
use crate::mikrotik::{Client, Timeouts};
use crate::state::AppState;

/// Jalankan operasi baca dengan batas waktu dan percobaan ulang.
/// Operasi tulis tidak memakai ini supaya tidak tercatat dua kali di router.
pub async fn with_retry<T, F, Fut>(f: F) -> AppResult<T>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = AppResult<T>>,
{
    let mut last: Option<AppError> = None;
    for attempt in 0..READ_TRIES {
        let err = match tokio::time::timeout(attempt_timeout(), f()).await {
            Ok(Ok(v)) => return Ok(v),
            Ok(Err(e)) => e,
            Err(_) => AppError::router_timeout("router tidak menjawab (sedang sibuk)"),
        };
        if !err.is_retryable() || attempt + 1 >= READ_TRIES {
            return Err(err);
        }
        last = Some(err);
        tokio::time::sleep(RETRY_DELAY).await;
    }
    Err(last.unwrap_or_else(|| AppError::router_timeout("router tidak menjawab (sedang sibuk)")))
}

/// Koneksi ke router tersimpan berdasar id.
pub async fn connect_by_id(state: &AppState, id: &str) -> AppResult<Client> {
    let router = state.store.get(id)?;
    let mut client = Client::connect(
        &router.host,
        router.port,
        &router.username,
        &router.password,
        CONNECT_TIMEOUT,
        router.use_tls.then_some(router.tls_fingerprint.as_str()),
    )
    .await?;
    client.set_timeouts(Timeouts {
        read: attempt_timeout(),
        write: WRITE_TIMEOUT,
    });
    Ok(client)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::mikrotik::{fetch_status, MtError};
    use crate::store::Store;

    #[tokio::test]
    async fn percobaan_ulang_setelah_timeout() {
        let n = AtomicUsize::new(0);
        let hasil: Result<u32, AppError> = with_retry(|| async {
            if n.fetch_add(1, Ordering::SeqCst) == 0 {
                Err(AppError::from(MtError::Timeout))
            } else {
                Ok(42)
            }
        })
        .await;
        assert_eq!(hasil.unwrap(), 42);
        assert_eq!(n.load(Ordering::SeqCst), 2, "harus tepat 2 percobaan");
    }

    #[tokio::test]
    async fn trap_tidak_diulang() {
        let n = AtomicUsize::new(0);
        let hasil: Result<u32, AppError> = with_retry(|| async {
            n.fetch_add(1, Ordering::SeqCst);
            Err(AppError::from(MtError::Trap("no such item".into())))
        })
        .await;
        assert!(hasil.is_err());
        assert_eq!(n.load(Ordering::SeqCst), 1, "tidak boleh diulang");
    }

    #[tokio::test]
    async fn auth_gagal_tidak_diulang() {
        let n = AtomicUsize::new(0);
        let hasil: Result<u32, AppError> = with_retry(|| async {
            n.fetch_add(1, Ordering::SeqCst);
            Err(AppError::from(MtError::Auth("wrong password".into())))
        })
        .await;
        assert!(hasil.is_err());
        assert_eq!(n.load(Ordering::SeqCst), 1);
    }

    /// Uji nyata ke router di `routers.json`. Jalankan manual dengan
    /// `cargo test -- --ignored --nocapture nyata`.
    #[tokio::test]
    #[ignore]
    async fn nyata_baca_router() {
        let store = Store::new();
        let routers = store.list().unwrap();
        assert!(!routers.is_empty(), "routers.json kosong");
        let r = &routers[0];
        println!("router: {} ({}:{})", r.name, r.host, r.port);

        let status = with_retry(|| async {
            let mut client = Client::connect(
                &r.host,
                r.port,
                &r.username,
                &r.password,
                CONNECT_TIMEOUT,
                r.use_tls.then_some(r.tls_fingerprint.as_str()),
            )
            .await?;
            Ok(fetch_status(&mut client).await?)
        })
        .await
        .unwrap();
        println!(
            "STATUS OK board={} ros={} cpu={} aktif={} user={}",
            status.board_name,
            status.version,
            status.cpu_load,
            status.hotspot_active,
            status.hotspot_users
        );

        let rows = with_retry(|| async {
            let mut client = Client::connect(
                &r.host,
                r.port,
                &r.username,
                &r.password,
                CONNECT_TIMEOUT,
                r.use_tls.then_some(r.tls_fingerprint.as_str()),
            )
            .await?;
            Ok(client
                .comm_read("/ip/hotspot/user/profile/print", &[])
                .await?)
        })
        .await
        .unwrap();
        println!("PROFIL OK jumlah={}", rows.len());

        let rows = with_retry(|| async {
            let mut client = Client::connect(
                &r.host,
                r.port,
                &r.username,
                &r.password,
                CONNECT_TIMEOUT,
                r.use_tls.then_some(r.tls_fingerprint.as_str()),
            )
            .await?;
            let (rows, _done) = client
                .transact_read(&["/log/print".into(), "?topics~hotspot".into()])
                .await?;
            Ok(rows)
        })
        .await
        .unwrap();
        println!("LOG OK jumlah={}", rows.len());
    }
}
