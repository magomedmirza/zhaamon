# Skrip RouterOS di folder `routeros/`

Bukti perapian skrip RouterOS, bukan fase baru. Tanggal: 2026-12-02.

## Baseline

- Empat berkas `.rsc` (clock-v6, limit-sync-v1, v2, v3) tersimpan di dalam
  `src/handlers/`, bercampur dengan modul Rust.
- Skema sync limit aktif masih berupa string mentah di
  `src/services/bindings.rs`.
- Tidak ada test yang memeriksa daftar berkas skrip atau bentuk dasarnya.
- Unit test: 113 lulus, 2 ignored. Integrasi: 8 lulus.

## Perubahan

- Semua skrip RouterOS dipindah ke folder akar `routeros/`.
- Skema sync limit aktif diekstrak dari `src/services/bindings.rs` menjadi
  `routeros/limit-sync.rsc`. Total sekarang lima berkas `.rsc`.
- `src/routeros.rs` menjadi satu-satunya tempat `include_str!` untuk skrip
  router. `services::bindings` dan `services::profiles` memakai konstanta dari
  modul itu, jadi jalur embed tidak tersebar.
- `routeros/README.md` menjelaskan fungsi tiap berkas dan aturan versi lama.
- Enam unit test baru di `src/routeros.rs`:
  1. `semua_berkas_rsc_terdaftar`: tidak ada `.rsc` yang lupa di-embed.
  2. `konstanta_sama_dengan_berkas_di_folder`: isi embed sama dengan disk.
  3. `format_berkas_bersih`: ASCII, tanpa CRLF/tab, diakhiri newline.
  4. `kurung_dan_kutip_seimbang`: kurung `{}`, `[]`, `()` seimbang di luar
     string dan komentar.
  5. `clock_v6_kompatibel_routeros_6`: tanpa `:timestamp`, memakai
     `gmt-offset` dan `:totime`.
  6. `versi_limit_sync_dipertahankan`: tag queue, perintah update, placeholder,
     escape `\$` pada v3, dan cleanup hanya di skema aktif.

## Hasil perintah

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS |
| `cargo test` | PASS, 119 unit (2 ignored) + 5 + 1 + 2 integrasi |
| `cargo clippy --all-targets` | PASS |
| `npm test` | PASS, 94 |
| `npm run check:assets` | PASS |
| `npm run check:i18n` | PASS |
| `npm run check:size` | PASS |
| `npm run check:icons` | PASS |

## Batas pengujian

Test berjalan tanpa router fisik. Yang diperiksa adalah struktur dan invarian
skrip: keseimbangan kurung/kutip, perintah wajib, escape regex, dan kesamaan
dengan berkas yang di-embed. Perilaku penuh di RouterOS 6/7 tetap memerlukan
uji pada perangkat atau demo API; langkah klik manual di
`docs/quality/click-through.md` belum dijalankan.

## Delivery Gate

Status tetap **FAIL** karena 36 langkah klik manual belum dijalankan. Perapian
ini tidak mengubah status gate.
