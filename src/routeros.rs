//! Skrip RouterOS (`.rsc`) yang dikirim ZhaaMon ke router.
//!
//! Berkas sumber ada di `routeros/` pada akar repo, terpisah dari kode Rust.
//! Semua `include_str!` dikumpulkan di sini supaya daftar skrip mudah
//! diperiksa. Unit test di bawah memastikan setiap berkas di folder itu
//! terdaftar, isinya sama dengan yang di-embed, dan bentuk dasarnya sah.

/// Jam cadangan untuk profil `on-login` RouterOS 6 (tanpa `:timestamp`).
pub(crate) const CLOCK_V6: &str = include_str!("../routeros/clock-v6.rsc");

/// Skema sync limit generasi pertama: tag queue berisi ID binding.
pub(crate) const LIMIT_SYNC_V1: &str = include_str!("../routeros/limit-sync-v1.rsc");

/// Skema sync limit yang menerima ID binding dan MAC, tetapi regex akhir
/// barisnya belum di-escape. Dipertahankan hanya untuk deteksi upgrade.
pub(crate) const LIMIT_SYNC_V2: &str = include_str!("../routeros/limit-sync-v2.rsc");

/// Skema sync limit dengan regex `\$`. Belum membersihkan queue yatim.
pub(crate) const LIMIT_SYNC_V3: &str = include_str!("../routeros/limit-sync-v3.rsc");

/// Skema sync limit yang dipasang sekarang, termasuk pembersihan queue yatim.
pub(crate) const LIMIT_SYNC: &str = include_str!("../routeros/limit-sync.rsc");

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use super::*;

    const TERDAFTAR: &[(&str, &str)] = &[
        ("clock-v6.rsc", CLOCK_V6),
        ("limit-sync-v1.rsc", LIMIT_SYNC_V1),
        ("limit-sync-v2.rsc", LIMIT_SYNC_V2),
        ("limit-sync-v3.rsc", LIMIT_SYNC_V3),
        ("limit-sync.rsc", LIMIT_SYNC),
    ];

    fn folder() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("routeros")
    }

    fn nama_terdaftar() -> Vec<String> {
        let mut nama: Vec<String> = TERDAFTAR
            .iter()
            .map(|(nama, _)| (*nama).to_owned())
            .collect();
        nama.sort();
        nama
    }

    #[test]
    fn semua_berkas_rsc_terdaftar() {
        let folder = folder();
        let mut di_disk: Vec<String> = fs::read_dir(&folder)
            .unwrap_or_else(|e| panic!("folder {} tidak terbaca: {e}", folder.display()))
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rsc"))
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        di_disk.sort();
        assert_eq!(
            di_disk,
            nama_terdaftar(),
            "setiap .rsc di routeros/ harus punya include_str! di src/routeros.rs"
        );
    }

    #[test]
    fn konstanta_sama_dengan_berkas_di_folder() {
        for (nama, isi) in TERDAFTAR {
            let path = folder().join(nama);
            let dari_disk = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("gagal baca {}: {e}", path.display()));
            assert_eq!(*isi, dari_disk, "{nama} berubah tanpa include_str! baru");
        }
    }

    #[test]
    fn format_berkas_bersih() {
        for (nama, isi) in TERDAFTAR {
            assert!(!isi.is_empty(), "{nama} kosong");
            assert!(isi.is_ascii(), "{nama} harus ASCII");
            assert!(!isi.contains('\r'), "{nama} memakai CRLF");
            assert!(!isi.contains('\t'), "{nama} memakai tab, pakai spasi");
            assert!(isi.ends_with('\n'), "{nama} harus diakhiri newline");
        }
    }

    #[test]
    fn kurung_dan_kutip_seimbang() {
        for (nama, isi) in TERDAFTAR {
            periksa_kurung(nama, isi);
        }
    }

    #[test]
    fn clock_v6_kompatibel_routeros_6() {
        assert!(
            !CLOCK_V6.contains(":timestamp"),
            "RouterOS 6 tidak mengenal :timestamp"
        );
        for wajib in [
            ":local zDate",
            ":local zTime",
            "gmt-offset",
            ":totime",
            ":return",
        ] {
            assert!(
                CLOCK_V6.contains(wajib),
                "clock-v6.rsc harus memuat {wajib}"
            );
        }
    }

    #[test]
    fn versi_limit_sync_dipertahankan() {
        for (nama, isi) in [
            ("limit-sync-v1.rsc", LIMIT_SYNC_V1),
            ("limit-sync-v2.rsc", LIMIT_SYNC_V2),
            ("limit-sync-v3.rsc", LIMIT_SYNC_V3),
            ("limit-sync.rsc", LIMIT_SYNC),
        ] {
            assert!(isi.contains("ZhaaMon-Binding:"), "{nama} kehilangan tag");
            assert!(
                isi.contains("/queue simple find where comment~\"^ZhaaMon-Binding:\""),
                "{nama} harus menyaring queue bertag"
            );
            assert!(
                isi.contains("/queue simple set $q target=$target"),
                "{nama} harus memperbarui target queue"
            );
            assert!(
                isi.contains("192.0.2.1/32"),
                "{nama} memakai placeholder TEST-NET"
            );
        }

        assert!(LIMIT_SYNC_V1.contains("[/ip hotspot ip-binding get $bid address]"));
        assert!(!LIMIT_SYNC_V2.contains(r"\$"));
        assert!(LIMIT_SYNC_V3.contains(r#""^[*][0-9A-Fa-f]+\$""#));
        assert_eq!(
            LIMIT_SYNC_V3.replace("\\$", "$"),
            LIMIT_SYNC_V2,
            "v3 harus sama dengan v2 kecuali escape \\$"
        );

        assert!(LIMIT_SYNC.contains("/queue simple remove $q"));
        assert!(!LIMIT_SYNC_V3.contains("/queue simple remove $q"));
    }

    fn periksa_kurung(nama: &str, isi: &str) {
        let chars: Vec<char> = isi.chars().collect();
        let mut tumpukan: Vec<(char, usize)> = Vec::new();
        let mut dalam_string = false;
        let mut escape = false;
        let mut i = 0;

        while i < chars.len() {
            let c = chars[i];
            if dalam_string {
                if escape {
                    escape = false;
                } else if c == '\\' {
                    escape = true;
                } else if c == '"' {
                    dalam_string = false;
                }
            } else {
                match c {
                    '"' => dalam_string = true,
                    '#' => {
                        while i < chars.len() && chars[i] != '\n' {
                            i += 1;
                        }
                        continue;
                    }
                    '{' | '[' | '(' => tumpukan.push((c, i)),
                    '}' | ']' | ')' => {
                        let (buka, indeks) = tumpukan.pop().unwrap_or_else(|| {
                            panic!("{nama}: {} menutup tanpa pembuka", posisi(&chars, i))
                        });
                        let cocok = matches!((buka, c), ('{', '}') | ('[', ']') | ('(', ')'));
                        assert!(
                            cocok,
                            "{nama}: {} membuka {buka} tetapi ditutup {c}",
                            posisi(&chars, indeks)
                        );
                    }
                    _ => {}
                }
            }
            i += 1;
        }

        assert!(!dalam_string, "{nama}: string tidak ditutup");
        assert!(
            tumpukan.is_empty(),
            "{nama}: {} kurung belum ditutup",
            tumpukan.len()
        );
    }

    fn posisi(chars: &[char], index: usize) -> String {
        let baris = chars[..index].iter().filter(|&&c| c == '\n').count() + 1;
        format!("baris {baris}")
    }
}
