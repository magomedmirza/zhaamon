//! Operasi penyimpanan untuk daftar router.

use std::path::PathBuf;
use std::sync::{Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use super::atomic;
use super::files::{default_data_dir, read_routers};
use super::model::{validasi_sidik_jari, Router, RouterInput, RouterPatch, RoutersFile};
use super::profile_meta_repo::profile_meta_key;
use super::validation::{port_valid, sama_host, wajib_isi};
use super::{StoreError, META_FILE, ROUTERS_FILE, SCHEMA_VERSION};

#[derive(Default)]
pub(super) struct Cache {
    pub(super) routers: Vec<Router>,
    loaded: bool,
}

/// Penyimpanan daftar router + meta profil, dengan cache di memori.
pub struct Store {
    path: PathBuf,
    cache: RwLock<Cache>,
    /// Menyerialkan read-modify-write `profile-meta.json` (file tanpa cache).
    pub(super) meta_io: Mutex<()>,
}

impl Store {
    pub fn new() -> Self {
        Self::with_file(default_data_dir().join(ROUTERS_FILE))
    }

    /// Store dengan lokasi file eksplisit (dipakai test).
    pub fn with_file(path: PathBuf) -> Self {
        Store {
            path,
            cache: RwLock::new(Cache::default()),
            meta_io: Mutex::new(()),
        }
    }

    /// Folder data (induk `routers.json`).
    pub fn data_dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub(super) fn meta_path(&self) -> PathBuf {
        self.data_dir().join(META_FILE)
    }

    pub(super) fn read_lock(&self) -> RwLockReadGuard<'_, Cache> {
        self.cache.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write_lock(&self) -> RwLockWriteGuard<'_, Cache> {
        self.cache.write().unwrap_or_else(|e| e.into_inner())
    }

    // -- Daftar router --------------------------------------------------------

    /// Semua router (dari cache bila sudah pernah dibaca).
    pub fn list(&self) -> Result<Vec<Router>, StoreError> {
        if !self.sudah_dimuat() {
            self.ensure_loaded()?;
        }
        Ok(self.read_lock().routers.clone())
    }

    /// Apakah cache sudah terisi (lock dilepas sebelum hasilnya dipakai).
    fn sudah_dimuat(&self) -> bool {
        self.read_lock().loaded
    }

    /// Satu router berdasar id.
    pub fn get(&self, id: &str) -> Result<Router, StoreError> {
        self.list()?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| StoreError::NotFound(format!("router {id} tidak ditemukan")))
    }

    /// Tambah router baru (id = UUID v4). Host harus unik.
    pub fn create(&self, input: RouterInput) -> Result<Router, StoreError> {
        let name = wajib_isi(&input.name, "nama router")?;
        let host = wajib_isi(&input.host, "host/IP router")?;
        let port = port_valid(input.port)?;
        let username = wajib_isi(&input.username, "username router")?;
        let tls_fingerprint = input.tls_fingerprint.trim().to_string();
        validasi_sidik_jari(input.use_tls, &tls_fingerprint)?;

        let mut router = Router {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            host,
            port,
            username,
            password: input.password,
            use_tls: input.use_tls,
            tls_fingerprint,
            profile_meta_id: None,
        };

        self.mutate(|routers| {
            self.pastikan_host_unik(routers, &router.host, None)?;
            if let Some(source_id) = &input.profile_source_id {
                router.profile_meta_id = Some(profile_meta_key(routers, source_id)?.to_string());
            }
            routers.push(router.clone());
            Ok(router)
        })
    }

    /// Ubah sebagian field router. Host tetap harus unik.
    pub fn update(&self, id: &str, patch: RouterPatch) -> Result<Router, StoreError> {
        self.mutate(|routers| {
            let pos = routers
                .iter()
                .position(|r| r.id == id)
                .ok_or_else(|| StoreError::NotFound(format!("router {id} tidak ditemukan")))?;

            let mut baru = routers[pos].clone();
            patch.apply_to(&mut baru)?;
            self.pastikan_host_unik(routers, &baru.host, Some(pos))?;
            routers[pos] = baru.clone();
            Ok(baru)
        })
    }

    /// Hapus router.
    pub fn remove(&self, id: &str) -> Result<(), StoreError> {
        self.mutate(|routers| {
            let pos = routers
                .iter()
                .position(|r| r.id == id)
                .ok_or_else(|| StoreError::NotFound(format!("router {id} tidak ditemukan")))?;
            routers.remove(pos);
            Ok(())
        })
    }

    /// Baca dari disk bila cache belum terisi (sekali saja).
    pub(super) fn ensure_loaded(&self) -> Result<(), StoreError> {
        let mut w = self.write_lock();
        if w.loaded {
            return Ok(());
        }
        // Bersihkan file sementara yang tertinggal bila proses sebelumnya
        // mati mendadak (umum di Android). Kegagalan bukan masalah fatal.
        let _ = atomic::bersihkan_tmp(&self.path);
        let _ = atomic::bersihkan_tmp(&self.meta_path());

        let routers = read_routers(&self.path)?;
        w.routers = routers;
        w.loaded = true;
        Ok(())
    }

    /// Jalankan perubahan pada salinan daftar, tulis ke disk, baru komit ke
    /// memori. Kalau penulisan gagal, memori tetap sama dengan isi file.
    pub(super) fn mutate<T>(
        &self,
        f: impl FnOnce(&mut Vec<Router>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.ensure_loaded()?;
        let mut w = self.write_lock();

        let mut berikut = w.routers.clone();
        let hasil = f(&mut berikut)?;
        self.persist(&berikut)?;
        w.routers = berikut;
        Ok(hasil)
    }

    fn persist(&self, routers: &[Router]) -> Result<(), StoreError> {
        let file = RoutersFile {
            version: SCHEMA_VERSION,
            routers: routers.to_vec(),
        };
        let json = serde_json::to_string_pretty(&file)
            .map_err(|e| StoreError::Serialize(e.to_string()))?;
        atomic::write_atomic(&self.path, json.as_bytes()).map_err(|e| StoreError::io(&self.path, e))
    }

    fn pastikan_host_unik(
        &self,
        routers: &[Router],
        host: &str,
        kecuali: Option<usize>,
    ) -> Result<(), StoreError> {
        let bentrok = routers
            .iter()
            .enumerate()
            .any(|(i, r)| Some(i) != kecuali && sama_host(&r.host, host));
        if bentrok {
            return Err(StoreError::Conflict(format!(
                "router dengan host {host} sudah ada"
            )));
        }
        Ok(())
    }
}
