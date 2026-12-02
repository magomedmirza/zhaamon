# Verifikasi desain Neo-Brutalism

30 November 2026. Baseline commit `0f224f5`. Pekerjaan ini memperbarui
identitas visual setelah Fase 7.

## Audit dan perubahan

- Shell HTML, modul ES dan 17 rute memakai satu stylesheet yang di-embed di
  binary. Tema dipilih sebelum CSS dimuat. Sidebar desktop, drawer, sheet,
  bottom nav dan aturan cetak punya aturan responsif sendiri.
- Header, navigasi bawah dan backdrop sebelumnya memakai blur. About, voucher
  dan skeleton memakai gradien. Komponen tertentu menimpa radius, warna select
  dan warna fokus bersama.
- Token tema dan aturan komponen diubah di `static/app.css`. Garis luar 2 px
  dan bayangan padat membedakan panel dari kanvas. Batas antarbaris lebih tipis.
  Menu aktif dan aksi utama memakai oranye di tema gelap dan kuning di tema terang. Pemilih tema mempertahankan
  `localStorage['zhaamon-theme']` dan sinkronisasi bridge Android.
  Pembaruan kemudian: primary jadi #FF7959 di kedua tema dan item sidebar aktif
  kembali memakai garis 2 px serta bayangan padat. Bukti ada di
  `docs/quality/sidebar-primary.md`.
- Status dan metrik router memakai satu panel. Log memisahkan waktu, topik dan
  pesan. Enam angka diagnosis queue mengisi tiga kolom pada layar lebar.
- Chrome browser memakai warna latar aktif. Overlay dan inset Android memakai
  resource warna aplikasi. Preferensi native menyalin pilihan web untuk
  digunakan selama WebView mulai.
- Label keluarga RouterOS pada dashboard menggunakan satu key dengan parameter
  major di kedua katalog. Pemeriksaan baseline menemukan tiga literal di sana.
  Kedua katalog kini memiliki 679 key.

## Pemeriksaan browser

Chromium headless memakai server hasil `cargo build`, data sementara dan
router demo. Lebar CSS yang diuji adalah 320, 360, 390, 420, 520, 640, 720,
768, 860, 1024 dan 1440 px.

| Cakupan | Hasil |
| --- | --- |
| 17 rute x 11 lebar x 2 tema x 2 bahasa | PASS, 748 tampilan. Pengukuran elemen di luar wadah gulir tabel/log dan pemantauan exception JavaScript tidak menemukan luapan halaman atau exception. |
| Kontras teks yang terukur di konten utama, header dan bottom nav | PASS pada matriks di atas. Warna netral hover tema terang disesuaikan setelah pengukuran awal 4.47:1. |
| Dashboard 360 dan 1440 px | Screenshot diperiksa untuk kepadatan ringkasan, navigasi, hierarki angka dan baris log. |
| Tema dan menu | Preferensi sistem terbaca pada kunjungan pertama. Pilihan tersimpan setelah reload. Ukuran panel status sama setelah toggle. Drawer, sheet bahasa, picker, fokus keyboard dan Escape diuji. |
| Koleksi, form dan voucher | Pencarian tanpa hasil, validasi field wajib, pembuatan voucher demo, antrean cetak dan tinta hitam untuk kedua tema diuji. |
| Keadaan data | Fixture respons lokal 55 router mengaktifkan pager. Enter membalik sort. Respons status tertunda lalu HTTP 503 memunculkan skeleton dan pesan galat. Diuji pada 320, 768 dan 1440 px dalam dua tema. |

## Perintah

| Pemeriksaan | Hasil |
| --- | --- |
| `cargo fmt --check`, `cargo clippy --all-targets`, `cargo build` | PASS |
| `cargo test --offline` | PASS, 111 unit dan 5 integrasi, 2 ignored |
| `npm test` | PASS |
| `npm run check:assets`, `npm run check:i18n`, `npm run check:size` | PASS |
| `./scripts/build-android.sh --rust` | PASS, binary ARM64 |
| `./gradlew --offline assembleDebug assembleRelease` dengan JDK 17 | PASS, APK debug dan release unsigned |
| `git diff --check` | PASS |

Delivery Gate akhir repo: FAIL. Verifikasi browser di atas memakai viewport
mobile emulasi. Checklist manual 36 langkah serta pemeriksaan pada perangkat
fisik masih terbuka di `docs/quality/click-through.md`.
