//! Kontrak operasi router untuk lapisan service.
//!
//! Enam operasi ini mengikuti tanda tangan `mikrotik::Client` yang sudah ada.
//! Service menerima trait ini supaya aturan bisnis bisa diuji dengan
//! `FakeRouter` tanpa membuka koneksi.

use crate::mikrotik::{Client, MtError, Record};

/// `Send` ditulis tegas supaya future bisa dipakai handler axum.
pub trait RouterOps {
    fn read(
        &mut self,
        path: &str,
        params: &[(&str, &str)],
    ) -> impl std::future::Future<Output = Result<Vec<Record>, MtError>> + Send;
    fn write(
        &mut self,
        path: &str,
        params: &[(&str, &str)],
    ) -> impl std::future::Future<Output = Result<(), MtError>> + Send;
    fn add(
        &mut self,
        path: &str,
        params: &[(&str, &str)],
    ) -> impl std::future::Future<Output = Result<String, MtError>> + Send;
    fn set(
        &mut self,
        path: &str,
        id: &str,
        params: &[(&str, &str)],
    ) -> impl std::future::Future<Output = Result<(), MtError>> + Send;
    fn remove(
        &mut self,
        path: &str,
        id: &str,
    ) -> impl std::future::Future<Output = Result<(), MtError>> + Send;
    fn count(
        &mut self,
        path: &str,
    ) -> impl std::future::Future<Output = Result<u64, MtError>> + Send;
}

impl RouterOps for Client {
    async fn read(&mut self, path: &str, params: &[(&str, &str)]) -> Result<Vec<Record>, MtError> {
        self.comm_read(path, params).await
    }

    async fn write(&mut self, path: &str, params: &[(&str, &str)]) -> Result<(), MtError> {
        self.comm(path, params).await.map(|_| ())
    }

    async fn add(&mut self, path: &str, params: &[(&str, &str)]) -> Result<String, MtError> {
        self.add(path, params).await
    }

    async fn set(&mut self, path: &str, id: &str, params: &[(&str, &str)]) -> Result<(), MtError> {
        self.set(path, id, params).await
    }

    async fn remove(&mut self, path: &str, id: &str) -> Result<(), MtError> {
        self.remove(path, id).await
    }

    async fn count(&mut self, path: &str) -> Result<u64, MtError> {
        self.count(path).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::fake_router::FakeRouter;

    fn baris(id: &str, name: &str) -> Record {
        let mut row = Record::new();
        row.insert(".id", id.to_string());
        row.insert("name", name.to_string());
        row
    }

    #[tokio::test]
    async fn fake_mengembalikan_baris_yang_disiapkan() {
        let mut router = FakeRouter::with_rows(
            "/ip/hotspot/user/print",
            vec![baris("*1", "voucher-1"), baris("*2", "voucher-2")],
        );
        let rows = router.read("/ip/hotspot/user/print", &[]).await.unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].get("name"), Some("voucher-1"));
        assert_eq!(router.calls(), vec!["read /ip/hotspot/user/print 0"]);
    }

    #[tokio::test]
    async fn fake_mencatat_urutan_operasi() {
        let mut router = FakeRouter::default();
        let id = router
            .add("/ip/hotspot/user/add", &[("name", "u1")])
            .await
            .unwrap();
        router
            .set("/ip/hotspot/user/set", &id, &[("disabled", "yes")])
            .await
            .unwrap();
        router.remove("/ip/hotspot/user/remove", &id).await.unwrap();
        assert_eq!(
            router.calls(),
            vec![
                "add /ip/hotspot/user/add 1".to_string(),
                format!("set /ip/hotspot/user/set {id} 1"),
                format!("remove /ip/hotspot/user/remove {id}"),
            ]
        );
    }

    #[tokio::test]
    async fn fake_count_memakai_nilai_yang_diset() {
        let mut router = FakeRouter::default();
        router.counts.insert("/ip/hotspot/user/print".into(), 7);
        assert_eq!(router.count("/ip/hotspot/user/print").await.unwrap(), 7);
        assert_eq!(
            router.calls(),
            vec!["count /ip/hotspot/user/print".to_string()]
        );
    }
}
