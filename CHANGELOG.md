# Changelog

Semua perubahan penting pada ZhaaMon dicatat di berkas ini. Format mengikuti
Keep a Changelog dan versi mengikuti Cargo.toml.

## [0.1.0] - 2026-12-03

Rilis source pertama. Artefak build yang tercatat pada dokumen kualitas dibuat
pada 2026-12-02.

### Added

- Server desktop Rust dengan bind loopback dan opsi timeout.
- APK Android ARM64 yang menjalankan binary Rust di dalam aplikasi dan memuat
  UI lewat WebView.
- Manajemen router, profil hotspot, voucher, pengguna, sesi aktif, host,
  cookie, IP binding, queue, NTP, script, dan jadwal.
- Adapter RouterOS 6 dan RouterOS 7 untuk skrip, jadwal, NTP, profil, setup,
  dan template voucher. RouterOS 8 dan lebih baru ditolak dengan pesan jelas.
- Mode demo RouterOS 6 dan RouterOS 7 dengan data sementara di memori.
- Katalog bahasa Indonesia dan Inggris untuk 17 rute, pemilih bahasa di topbar
  dan sheet menu, serta fallback teks lama pada API.
- Metadata `i18n`, `warnings_i18n`, dan `catatan_i18n` di samping field respons
  lama agar klien lama tetap kompatibel.
- Penyimpanan JSON atomik dengan mode berkas 0600 dan pemulihan berkas
  sementara.
- Sidik jari SHA-256 untuk koneksi API-SSL RouterOS.
- Diagnosa queue hotspot untuk target placeholder, fasttrack, rate-limit
  profil, dan kuota habis.
- 36 langkah uji klik manual untuk locale Indonesia dan Inggris, dijalankan di
  Chromium headless pada 2026-12-02.
- Sistem ikon Lucide 1.84.0, logo neo-brutalism, serta tema terang dan gelap.
- Lisensi MIT, changelog, kebijakan keamanan, dan checklist publish source.

### Changed

- `applicationId` dan namespace Android menjadi `zhaamon.zhaa.web.id`.
- Warna primary menjadi `#FF7959` pada kedua tema.
- Skrip RouterOS dipindah ke folder `routeros/` dan di-embed lewat
  `src/routeros.rs`.
- README dan dokumen kualitas diselaraskan dengan perilaku i18n, build Android,
  logo, dan struktur kode saat ini.

### Known limitations

- APK release belum ditandatangani dan belum dapat dipasang tanpa keystore
  sendiri.
- `targetSdk` masih 35. Google Play mensyaratkan API 36 untuk aplikasi baru dan
  update sejak 31 Agustus 2026, jadi rilis Play Store belum siap.
- Hanya `arm64-v8a` yang didukung. Perangkat 32-bit dan x86 tidak termasuk.
- Kredensial router disimpan lokal dalam JSON dengan mode 0600, tetapi belum
  dienkripsi.
- Ikon launcher pada perangkat Android fisik, pembaca layar nyata, dan perilaku
  sentuh nyata belum diverifikasi.
- Aset listing Play Store, privacy policy, dan formulir Data safety belum ada.
- Dua test yang memerlukan router fisik tetap ignored.

### Testing

- `cargo test`: 119 unit dan 8 integrasi lulus, 2 ignored.
- `npm test`: 95 lulus.
- `cargo clippy --all-targets`: tanpa warning.
- `npm run check:assets`, `check:i18n`, `check:size`, dan `check:icons`: PASS.
- `cargo build --release`: PASS.
- Uji klik 36 langkah: 36 PASS dan 0 FAIL untuk locale `id` dan `en` menurut
  `docs/quality/click-through.md`.
