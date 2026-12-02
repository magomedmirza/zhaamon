//! Operasi penyimpanan untuk metadata profil hotspot.

use std::collections::HashMap;
use std::path::Path;

use super::atomic;
use super::files::read_meta_all;
use super::model::{MetaFile, ProfileMeta, Router};
use super::router_repo::Store;
use super::{StoreError, SCHEMA_VERSION};

impl Store {
    // -- Meta profil hotspot --------------------------------------------------

    pub fn load_profile_meta(
        &self,
        router_id: &str,
    ) -> Result<HashMap<String, ProfileMeta>, StoreError> {
        self.ensure_loaded()?;
        let cache = self.read_lock();
        let key = profile_meta_key(&cache.routers, router_id).unwrap_or(router_id);
        let _guard = self.meta_io.lock().unwrap_or_else(|e| e.into_inner());
        Ok(read_meta_all(&self.meta_path())?
            .remove(key)
            .unwrap_or_default())
    }

    /// Ubah metadata dalam satu read-modify-write, termasuk jika dua IP berbagi ID metadata.
    pub fn update_profile_meta(
        &self,
        router_id: &str,
        update: impl FnOnce(&mut HashMap<String, ProfileMeta>) -> bool,
    ) -> Result<(), StoreError> {
        self.ensure_loaded()?;
        let cache = self.read_lock();
        let key = profile_meta_key(&cache.routers, router_id).unwrap_or(router_id);
        let _guard = self.meta_io.lock().unwrap_or_else(|e| e.into_inner());
        let path = self.meta_path();
        let mut all = read_meta_all(&path)?;
        let mut meta = all.remove(key).unwrap_or_default();
        if !update(&mut meta) {
            return Ok(());
        }
        if !meta.is_empty() {
            all.insert(key.to_string(), meta);
        }
        write_profile_meta(&path, all)
    }

    /// Hubungkan dua entri MikroTik. Profil dengan nama sama memakai metadata sumber.
    pub fn link_profile_meta(&self, router_id: &str, source_id: &str) -> Result<(), StoreError> {
        self.mutate(|routers| {
            let target = profile_meta_key(routers, router_id)?;
            let source = profile_meta_key(routers, source_id)?;
            if target == source {
                return Ok(());
            }

            // Simpan hasil dengan ID baru sebelum mengganti referensi router.
            // Jika penyimpanan daftar router gagal, semua referensi lama tetap valid.
            let _guard = self.meta_io.lock().unwrap_or_else(|e| e.into_inner());
            let path = self.meta_path();
            let mut all = read_meta_all(&path)?;
            let mut merged = all.get(target).cloned().unwrap_or_default();
            if let Some(meta) = all.get(source) {
                merged.extend(meta.clone());
            }
            let group_id = uuid::Uuid::new_v4().to_string();
            if !merged.is_empty() {
                all.insert(group_id.clone(), merged);
                write_profile_meta(&path, all)?;
            }

            let target = target.to_string();
            let source = source.to_string();
            for router in routers {
                let key = router.profile_meta_key();
                if key == target || key == source {
                    router.profile_meta_id = Some(group_id.clone());
                }
            }
            Ok(())
        })
    }
}

pub(super) fn profile_meta_key<'a>(routers: &'a [Router], id: &str) -> Result<&'a str, StoreError> {
    routers
        .iter()
        .find(|router| router.id == id)
        .map(Router::profile_meta_key)
        .ok_or_else(|| StoreError::NotFound(format!("router {id} tidak ditemukan")))
}

fn write_profile_meta(
    path: &Path,
    meta: HashMap<String, HashMap<String, ProfileMeta>>,
) -> Result<(), StoreError> {
    let file = MetaFile {
        version: SCHEMA_VERSION,
        meta,
    };
    let json =
        serde_json::to_string_pretty(&file).map_err(|e| StoreError::Serialize(e.to_string()))?;
    atomic::write_atomic(path, json.as_bytes()).map_err(|e| StoreError::io(path, e))
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}
