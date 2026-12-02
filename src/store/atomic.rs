//! Penulisan file yang aman untuk data konfigurasi.
//!
//! Aturan mainnya:
//! 1. Tulis ke file sementara di folder yang sama.
//! 2. `sync_all()` supaya byte benar-benar sampai disk sebelum rename.
//! 3. `rename()` (atomik di POSIX) menimpa file tujuan — jadi tidak pernah ada
//!    keadaan "file separuh tertulis" kalau app/HP mati di tengah penulisan.
//! 4. File & folder data dibuat dengan izin ketat (`0600`/`0700`) karena
//!    isinya kredensial router.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Penghitung untuk nama file sementara yang unik antar-penulisan paralel.
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Buat folder (beserta induknya) dengan izin `0700` bila baru dibuat.
pub fn ensure_dir(dir: &Path) -> io::Result<()> {
    if dir.as_os_str().is_empty() || dir.is_dir() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true).mode(0o700);
        builder.create(dir)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir)
    }
}

/// Tulis `bytes` ke `path` secara atomik, lalu sinkronkan folder induknya.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());

    if let Some(dir) = parent {
        ensure_dir(dir)?;
    }

    let tmp = tmp_path(path);
    let hasil = (|| -> io::Result<()> {
        let mut file = open_private(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();

    if let Err(e) = hasil {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }

    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }

    // Sinkronkan entri direktori supaya rename-nya tidak hilang saat mati listrik.
    if let Some(dir) = parent {
        if let Ok(d) = File::open(dir) {
            let _ = d.sync_all();
        }
    }
    Ok(())
}

/// Hapus file sementara yang tertinggal dari proses yang mati mendadak
/// (`kill -9`/ANR di Android). Hanya menyentuh pola `.<nama>.tmp-*`, jadi file
/// lain di folder tidak tersentuh. Mengembalikan jumlah file yang dihapus.
pub fn bersihkan_tmp(path: &Path) -> io::Result<usize> {
    let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) else {
        return Ok(0);
    };
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else {
        return Ok(0);
    };
    let prefix = format!(".{name}.tmp-");

    let mut jumlah = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with(&prefix)
            && fs::remove_file(entry.path()).is_ok()
        {
            jumlah += 1;
        }
    }
    Ok(jumlah)
}

/// Buat file dengan mode `0600` (hanya pemilik yang bisa baca/tulis).
fn open_private(path: &Path) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
}

/// Nama file sementara di folder yang sama (supaya `rename` satu filesystem).
fn tmp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "data.json".to_string());
    let unik = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(".{name}.tmp-{}-{unik}", std::process::id());
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join(tmp_name),
        _ => PathBuf::from(tmp_name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        use uuid::Uuid;
        let dir = std::env::temp_dir().join(format!("zhaamon-atomic-{label}-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn menulis_dan_menimpa_tanpa_sisa_tmp() {
        let dir = temp_dir("timpa");
        let path = dir.join("data.json");

        write_atomic(&path, b"{\"a\":1}").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"a\":1}");

        write_atomic(&path, b"{\"a\":2}").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"a\":2}");

        // Tidak boleh ada file sementara yang tersisa.
        let sisa: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with('.'))
            .collect();
        assert!(sisa.is_empty(), "ada file sementara tersisa: {sisa:?}");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn membersihkan_file_tmp_yang_tertinggal() {
        let dir = temp_dir("bersih");
        let path = dir.join("data.json");
        write_atomic(&path, b"[]").unwrap();

        // Tmp milik proses yang mati mendadak.
        let tmp = dir.join(".data.json.tmp-999-0");
        fs::write(&tmp, b"separuh").unwrap();
        // File lain dengan pola mirip tidak boleh ikut terhapus.
        let lain = dir.join("lain.json");
        fs::write(&lain, b"[]").unwrap();

        assert_eq!(bersihkan_tmp(&path).unwrap(), 1);
        assert!(!tmp.exists());
        assert!(lain.exists(), "file lain tidak boleh dihapus");
        assert!(path.exists());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn membuat_folder_induk_otomatis() {
        let dir = temp_dir("induk");
        let path = dir.join("sub").join("data.json");
        write_atomic(&path, b"[]").unwrap();
        assert!(path.is_file());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn file_data_hanya_untuk_pemilik() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("izin");
        let path = dir.join("data.json");
        write_atomic(&path, b"[]").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "mode file harus 0600, dapat {mode:o}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
