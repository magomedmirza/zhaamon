//! Folder data, baca file, dan penanganan file rusak.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::model::{MetaFile, ProfileMeta, Router, RoutersFile};
use super::StoreError;

/// Folder data default di desktop: `$ZHAAMON_DATA_DIR`, lalu `$XDG_DATA_HOME`,
/// lalu `~/.local/share/zhaamon`. Di Android env-nya selalu di-set aplikasi.
pub fn default_data_dir() -> PathBuf {
    if let Some(dir) = env_dir("ZHAAMON_DATA_DIR") {
        return dir;
    }
    if let Some(dir) = env_dir("XDG_DATA_HOME") {
        return dir.join("zhaamon");
    }
    if let Some(home) = env_dir("HOME") {
        return home.join(".local").join("share").join("zhaamon");
    }
    PathBuf::from(".")
}

fn env_dir(name: &str) -> Option<PathBuf> {
    let value = std::env::var(name).ok()?;
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(PathBuf::from(value))
    }
}

// -- Baca file + penanganan file rusak ----------------------------------------

/// Baca `routers.json`. Mendukung format baru (`{version, routers}`) dan format
/// lama (array polos) supaya file lama tetap terbaca.
pub(super) fn read_routers(path: &Path) -> Result<Vec<Router>, StoreError> {
    let Some(text) = read_text(path)? else {
        return Ok(Vec::new());
    };
    match parse_routers(&text) {
        Ok(routers) => Ok(routers),
        Err(alasan) => Err(pindahkan_rusak(path, &alasan)),
    }
}

/// Terima skema baru (`{"version":1,"routers":[...]}`) dan format lama
/// (array router polos). Bentuk lain dianggap rusak - **jangan** diam-diam
/// dianggap "daftar kosong", karena file akan ditimpa pada penyimpanan
/// berikutnya dan datanya hilang.
fn parse_routers(text: &str) -> Result<Vec<Router>, String> {
    if text.trim().is_empty() {
        return Err("file kosong".to_string());
    }
    let nilai: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    match nilai {
        serde_json::Value::Array(_) => {
            serde_json::from_str::<Vec<Router>>(text).map_err(|e| e.to_string())
        }
        serde_json::Value::Object(map) if map.contains_key("routers") => {
            serde_json::from_str::<RoutersFile>(text)
                .map(|f| f.routers)
                .map_err(|e| e.to_string())
        }
        serde_json::Value::Object(_) => Err("objek JSON tidak punya kunci \"routers\"".to_string()),
        _ => Err(
            "isi file harus daftar router (array) atau objek dengan kunci \"routers\"".to_string(),
        ),
    }
}

pub(super) fn read_meta_all(
    path: &Path,
) -> Result<HashMap<String, HashMap<String, ProfileMeta>>, StoreError> {
    let Some(text) = read_text(path)? else {
        return Ok(HashMap::new());
    };
    match parse_meta(&text) {
        Ok(meta) => Ok(meta),
        Err(alasan) => Err(pindahkan_rusak(path, &alasan)),
    }
}

/// Terima skema berversi (`{"version":1,"meta":{...}}`) dan bentuk lama
/// (peta langsung `router_id -> profil`) supaya file lama tetap terbaca.
fn parse_meta(text: &str) -> Result<HashMap<String, HashMap<String, ProfileMeta>>, String> {
    if text.trim().is_empty() {
        return Err("file kosong".to_string());
    }
    let nilai: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    match nilai {
        serde_json::Value::Object(map) if map.contains_key("meta") => {
            serde_json::from_str::<MetaFile>(text)
                .map(|f| f.meta)
                .map_err(|e| e.to_string())
        }
        serde_json::Value::Object(_) => {
            serde_json::from_str::<HashMap<String, HashMap<String, ProfileMeta>>>(text)
                .map_err(|e| e.to_string())
        }
        _ => Err("isi file meta harus objek".to_string()),
    }
}

fn read_text(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(StoreError::io(path, e)),
    }
}

/// Pindahkan file rusak ke `<nama>.corrupt-<timestamp>` (isi tidak hilang).
fn pindahkan_rusak(path: &Path, alasan: &str) -> StoreError {
    let moved = match pindahkan(path) {
        Ok(p) => p,
        Err(e) => return e,
    };
    StoreError::Corrupt {
        path: path.to_path_buf(),
        moved_to: moved,
        reason: alasan.to_string(),
    }
}

fn pindahkan(path: &Path) -> Result<PathBuf, StoreError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "data.json".into());
    let tujuan = path.with_file_name(format!("{name}.corrupt-{stamp}"));
    fs::rename(path, &tujuan).map_err(|e| StoreError::io(path, e))?;
    Ok(tujuan)
}
