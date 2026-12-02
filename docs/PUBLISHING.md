# Checklist Publish Source

Dokumen ini menjelaskan cara merilis source ZhaaMon. Status saat ini: source
siap dipublikasikan setelah checklist di bawah dijalankan. APK release dan
Google Play belum siap, lihat bagian batas rilis.

## Sumber kebenaran

- Versi aplikasi: `version` di `Cargo.toml`.
- Versi APK: `android/version.properties` yang di-generate oleh
  `scripts/build-android.sh`, bukan diedit manual.
- Catatan perubahan: `CHANGELOG.md`.
- Lisensi: `LICENSE` (MIT).
- Status kualitas: `docs/quality/final-gate.md`.

## Checklist sebelum tag

1. Pastikan checkout bersih dan tidak ada berkas data pengguna yang ikut.
   `routers.json`, `profile-meta.json`, `.env`, `android/local.properties`,
   `target/`, `node_modules/`, `android/app/build/`, dan
   `android/app/src/main/jniLibs/` harus tetap di luar commit.
2. Naikkan `version` di `Cargo.toml` bila perlu, lalu perbarui bagian teratas
   `CHANGELOG.md` dengan tanggal rilis.
3. Jalankan `npm install` sekali bila `node_modules/` belum ada.
4. Jalankan seluruh pemeriksaan wajib:

   ```bash
   cargo fmt --check
   cargo test
   cargo clippy --all-targets
   npm test
   npm run check:assets
   npm run check:i18n
   npm run check:size
   npm run check:icons
   ```

5. Pastikan tidak ada karakter non-ASCII pada teks baru dan tidak ada
   kredensial asli di diff.
6. Build binary desktop untuk memastikan profil release sehat:

   ```bash
   cargo build --release
   ls -lh target/release/zhaamon-server
   ```

7. Opsional, build APK debug untuk pemeriksaan perangkat:

   ```bash
   ./scripts/build-android.sh
   ```

   APK debug ditandatangani dengan debug key dan hanya untuk pengujian. Jangan
   menyebutnya sebagai APK distribusi.
8. Buat tag versi, misalnya `v0.1.0`, lalu push tag ke Codeberg.
9. Buat release di tracker dengan judul versi, isi dari `CHANGELOG.md`, dan
   tautan arsip source. Lampirkan binary desktop bila ingin menyediakan
   artefak siap pakai. Jangan melampirkan
   `android/app/build/outputs/apk/release/app-release-unsigned.apk` sebagai
   APK yang dapat dipasang.

## Arsip source

Dengan git:

```bash
git archive --format=tar.gz --prefix=zhaamon-0.1.0/ \
  -o zhaamon-0.1.0.tar.gz v0.1.0
sha256sum zhaamon-0.1.0.tar.gz
```

Tanpa git, dari checkout bersih:

```bash
tar --exclude-vcs \
  --exclude=target \
  --exclude=node_modules \
  --exclude=android/.gradle \
  --exclude=android/app/build \
  --exclude=android/local.properties \
  --exclude=android/version.properties \
  --exclude=android/app/src/main/jniLibs \
  --exclude=routers.json \
  --exclude=profile-meta.json \
  --exclude='*.corrupt-*' \
  --exclude=server.log \
  -czf ../zhaamon-0.1.0.tar.gz .
sha256sum ../zhaamon-0.1.0.tar.gz
```

Periksa isi arsip sebelum mengunggah:

```bash
tar -tzf zhaamon-0.1.0.tar.gz | less
```

Arsip tidak boleh memuat `routers.json`, `profile-meta.json`, `server.log`,
keystore, atau berkas `.env`.

## Batas rilis source

Yang sudah termasuk dalam source release:

- Kode server Rust dan UI web.
- Proyek Android, skrip build, dan skrip pemeriksaan.
- Katalog bahasa, ikon, logo, dan dokumentasi.
- Lisensi MIT dan third party notices.

Yang belum siap untuk rilis publik penuh:

- APK release belum ditandatangani dan tidak dapat dipasang.
- `targetSdk` masih 35, sedangkan Google Play mensyaratkan API 36 sejak
  31 Agustus 2026.
- Belum ada Android App Bundle, keystore rilis, atau konfigurasi signing.
- Belum ada privacy policy, formulir Data safety, dan aset listing Play Store.
- Hanya `arm64-v8a` yang didukung.
- Dukungan 16 KB page size untuk library native belum diverifikasi. Google Play
  menerapkannya untuk update mulai 1 Februari 2027.
- Ikon launcher, pembaca layar, dan sentuhan pada perangkat fisik belum diuji.

## Checklist akhir

- [ ] Versi dan changelog sesuai.
- [ ] Semua perintah wajib PASS.
- [ ] `LICENSE` dan `SECURITY.md` ada.
- [ ] Tidak ada data pengguna atau kredensial di arsip.
- [ ] Tag versi dibuat dan di-push.
- [ ] Release berisi catatan perubahan dan checksum arsip.
- [ ] Artefak diberi label jujur: source, binary desktop, atau APK debug.
