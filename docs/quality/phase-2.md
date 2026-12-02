# Fase 2: pemecahan modul Rust dan service RouterOS

Tanggal: 2026-11-30

## Baseline dan batas modul

Pada akhir Fase 1, 89 test Rust lulus, 2 ignored, dan delapan file melewati 400 baris. Angka awal di bawah berasal dari `docs/quality/phase-1.md`. Saat pekerjaan dilanjutkan, pemecahan MikroTik, store, dan demo sudah berjalan.

| Modul awal | Baris awal | Batas setelah pemecahan |
| --- | ---: | --- |
| handlers/devices.rs | 2750 | Host, cookie, log, pool, binding, limit, sinkronisasi, laporan queue |
| handlers/system.rs | 1431 | Scheduler, script, template, status setup, installer, demo |
| handlers/profiles.rs | 1088 | CRUD profil, metadata dan template on-login, batch voucher |
| mikrotik/mod.rs | 1229 | Koneksi dan TLS, codec, client, error, status, test protokol |
| store/mod.rs | 1134 | Model, repositori router dan metadata profil, I/O, validasi, test penyimpanan |
| handlers/demo/mod.rs | 701 | Data demo per domain dengan pembuat ID bersama |
| handlers/users.rs | 537 | Daftar pengguna dan sesi, operasi pengguna, aturan nama dan parameter, test |
| handlers/ntp.rs | 422 | Handler client dan server, data demo, service SNTP v6 dan NTP v7 |

## Perubahan dan kompatibilitas

- Service router menangani cache status lima detik, invalidasi setelah ubah/hapus, dan deteksi versi. Helper mempertahankan retry untuk operasi baca.
- Service profil menyatukan template router dengan metadata lokal. Service voucher mempertahankan deadline batch dan melaporkan kode yang belum terkonfirmasi saat koneksi terputus.
- Service binding memeriksa keunikan MAC dan tag queue. Konversi limit, pemilihan target, laporan queue, dan pemasangan auto-sync dipisah per tanggung jawab.
- Installer memproses komponen expiry, reboot, cleanup, dan sync secara berurutan. Test memeriksa urutan pemasangan, catatan NTP, dan pemasangan ulang auto-sync.
- Operasi router pada service menggunakan enam metode `RouterOps`. Test memakai `FakeRouter` untuk data, urutan panggilan, dan kegagalan parsial. Test transport memakai mock lokal. Dua test manual untuk router nyata tetap ignored.
- Daftar 47 path di `src/routes.rs` identik dengan daftar sebelum pemecahan pada `75e56da`. Pemeriksaan nama test juga menemukan semua test Rust pada commit tersebut di sumber hasil pemecahan.

## Verifikasi di working tree utama

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 103 lulus, 0 gagal, 2 ignored saat verifikasi ulang setelah Codex menambah test queue |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, runner melaporkan satu file test lulus, 0 gagal |
| `npm run check:assets` | PASS, semua modul JS terdaftar di js_modul! |
| `npm run check:i18n` | SKIP sesuai PRD, katalog dijadwalkan pada Fase 4 |
| `npm run check:size` | PASS, file terbesar 368 baris di src/handlers/devices/bindings/mutate.rs |

## Perbaikan menyusul setelah tabel verifikasi pertama

Tabel di atas ditulis Codex sebelum satu perbaikan queue masuk. Perbaikan itu mengubah pencarian alamat perangkat dari tabel host ke sesi aktif bila host belum punya IP, menandai queue yang masih menunggu IP, dan merapikan dua teks UI di `static/js/pages/queues.js`. Perubahan ini ikut terukur dalam angka 103 test di atas. Pemeriksaan ulang `cargo fmt --check`, `cargo clippy --all-targets`, `npm test`, `check:assets`, dan `check:size` tetap PASS.

**Delivery Gate Fase 2: PASS.** Pemeriksaan ukuran mencakup file test. Test service menguji versi RouterOS, batas dan kegagalan batch, konflik MAC, serta installer tanpa koneksi ke router nyata. Perubahan Fase 2 terbatas pada backend dan dokumentasi. Aset dan keputusan UI di DESIGN.md tetap sesuai baseline.
