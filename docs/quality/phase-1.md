# Fase 1: pustaka, pemecahan entry point, dan checker

Tanggal: 2026-11-30
Status: selesai, dengan satu pemeriksaan yang masih FAIL sesuai rencana PRD

## Baseline sebelum perubahan

Diukur pada commit `75e56da`, sebelum file sumber disentuh.

| Pemeriksaan | Hasil |
| --- | --- |
| `cargo test` | 88 lulus, 2 ignored, 0 gagal |
| `cargo fmt --check` | FAIL, 5 blok beda format di `src/handlers/users.rs` baris 443, 468, 482, 499, 506 |
| `cargo clippy --all-targets` | 1 warning, `unnecessary_lazy_evaluations` di `src/handlers/ntp.rs:34` |
| `node --version` | v26.13.1 |

Baseline ini dicatat supaya perbaikan format dan warning tidak dikira sebagai perubahan perilaku.

## Yang diubah

- `src/lib.rs` menjadi akar modul. `src/main.rs` tinggal 72 baris, hanya membaca argumen, membangun state, memasang rute, dan menjalankan server.
- `src/config.rs` memuat konstanta timeout, `RequestDeadline`, dan pembaca argumen.
- `src/state.rs` memuat `AppState` dan konstruktornya.
- `src/retry.rs` memuat `with_retry` dan `connect_by_id`, berikut test retry yang dipindah dari `main.rs`.
- `src/middleware.rs` memuat `local_request` dan `insert_deadline`, berikut test Host dan Origin yang dipindah.
- `src/routes.rs` memuat seluruh tabel rute dan kedua layer. Jumlah rute tidak diubah.
- `src/error.rs` dipecah menjadi `src/error/mod.rs`, `model.rs`, `http.rs`, `convert.rs`, `extractor.rs`, dan `tests.rs`. File lama dihapus.
- Impor di delapan file handler diubah supaya tidak lagi mengambil `AppState`, `with_retry`, `connect_by_id`, `CONNECT_TIMEOUT`, dan `RequestDeadline` dari akar crate.
- Format `users.rs` diperbaiki sesuai `cargo fmt`. Tidak ada logika yang diubah.
- Warning clippy bawaan di `ntp.rs` diperbaiki dengan `unwrap_or`.
- `Default` ditambahkan ke `OkResponse` setelah type itu terekspos lewat pustaka dan memicu warning clippy baru.
- `package.json`, tiga script pemeriksa, dan satu file test checker ditambahkan. Script bersifat read-only.

## Hasil setelah perubahan

| Pemeriksaan | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, tanpa output |
| `cargo test` | 89 lulus, 2 ignored, 0 gagal |
| `cargo clippy --all-targets` | PASS, 0 warning |
| `npm test` | PASS, 4 test checker lulus |
| `npm run check:assets` | PASS, 33 modul JS sesuai daftar `js_modul!` |
| `npm run check:i18n` | SKIP jujur, katalog belum ada sampai fase 4 |
| `./scripts/check-rust-size.sh` | FAIL sesuai baseline, 8 file masih di atas 400 baris |

Daftar file yang masih gagal batas ukuran:

| File | Baris |
| --- | ---: |
| `src/handlers/devices.rs` | 2750 |
| `src/handlers/system.rs` | 1431 |
| `src/mikrotik/mod.rs` | 1229 |
| `src/store/mod.rs` | 1134 |
| `src/handlers/profiles.rs` | 1088 |
| `src/handlers/demo/mod.rs` | 701 |
| `src/handlers/users.rs` | 537 |
| `src/handlers/ntp.rs` | 422 |

Fase 2 harus menurunkan semua angka ini ke 400 atau kurang. `check:size` baru boleh PASS setelah itu.

## Delivery Gate fase 1

| Aturan | Status | Bukti |
| --- | --- | --- |
| R-02, tanpa em dash | PASS | `grep` pada file baru tidak menemukan em dash atau en dash |
| R-23, tidak ada aset baru | PASS | tidak ada gambar, font, atau ikon dibuat |
| R-25, kontras | N/A | tidak ada warna atau komponen visual di fase ini |
| R-26, kontrol berfungsi | N/A | tidak ada kontrol UI di fase ini |
| R-32, keyboard | N/A | tidak ada perubahan pada elemen interaktif |
| R-33, tanpa patch script | PASS | ketiga script hanya membaca dan melaporkan |
| R-35, verifikasi | PASS | seluruh perintah dijalankan dan hasilnya dicatat di atas |
| R-36, tanpa klaim buatan | PASS | angka berasal dari output perintah, bukan perkiraan |
| R-37, arah desain | PASS | `DESIGN.md` disetujui pemilik dengan dial ENERGY 2 / RHYTHM 2 / MOTION 1 |
| R-39, semantik aksesibel | N/A | tidak ada elemen DOM baru |
