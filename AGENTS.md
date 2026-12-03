# AGENTS.md

Panduan singkat untuk agen AI yang bekerja di repo ini. Baca ini dulu, lalu cek `git status` dan dokumentasi fase sebelum mengubah kode.

## Agent skills

### Issue tracker

Issue berada di tracker Codeberg repo (`zha/ZhaaMon`), diakses lewat CLI `tea`. Lihat `docs/agents/issue-tracker.md`.

### Triage labels

Kosakata default lima peran: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. Lihat `docs/agents/triage-labels.md`.

### Domain docs

Konteks tunggal: `GLOSSARY.md` dan `docs/adr/` di root repo. Lihat `docs/agents/domain.md`.

## Sumber kebenaran

- `docs/PRD-i18n-clean-code.md`: PRD dan rencana fase, sudah disetujui pemilik.
- `DESIGN.md`: arah UI sudah disetujui, dial ENERGY 2 / RHYTHM 2 / MOTION 1.
- `docs/quality/phase-1.md`: bukti fase 1.
- `docs/quality/phase-N.md`: bukti fase berikutnya. File ini baru ada setelah fase itu selesai.
- `docs/quality/css-polish.md`: bukti perapian CSS pasca-Fase 7, bukan fase baru.
- `docs/quality/icon-system.md`: bukti sistem ikon Lucide pasca-Fase 7, bukan fase baru.
- `docs/quality/sidebar-primary.md`: bukti primary oranye kemerahan dan sidebar neo-brutalism, bukan fase baru.
- `docs/quality/form-components.md`: bukti komponen form, formatter durasi/laju, kartu halaman, dan modal bersama, bukan fase baru.
- `docs/quality/routeros-scripts.md`: bukti pemisahan skrip `.rsc` ke folder `routeros/` dan test-nya, bukan fase baru.

## Status, 2026-12-03

- 2026-12-03: README dipecah menjadi `README.md` (English) dan `README.id.md` (Bahasa Indonesia). Keduanya memakai logo di tengah dan tautan bahasa di bagian atas. Isi teknis, status rilis, dan tautan dokumentasi diselaraskan.
- 2026-12-03: ADR `docs/adr/0001-zhaamon-lite-fondasi.md` menetapkan batas Lite. Pro (RADIUS, billing, harga, PPPoE) adalah domain baru, bukan salinan Lite. Data Pro memakai berkas terpisah, API Lite tetap kompatibel, identitas `applicationId` Lite tidak berubah, dan source Lite tetap MIT. Bentuk distribusi Pro sengaja belum diputuskan.
- 2026-12-03: Paket publish source ditambahkan: `LICENSE` MIT, `CHANGELOG.md`, `SECURITY.md`, `docs/PUBLISHING.md`, dan `.gitattributes`. README kini menyatakan status rilis secara jujur: source siap, APK release belum ditandatangani, dan Google Play belum siap karena `targetSdk` masih 35. Arsip source 488 KB sudah diuji dan tidak memuat data pengguna, `target/`, `node_modules/`, atau `local.properties`. Seluruh perintah otomatis PASS.
- 2026-12-02: 36 langkah klik manual benar-benar dijalankan di Chromium headless 157 untuk locale ID dan EN, masing-masing 36 PASS dan 0 FAIL, memakai dua server demo terisolasi pada port 8799 dan 8798 dengan `ZHAAMON_DATA_DIR` terpisah. Bukti per langkah ada di `docs/quality/click-through.md`. Perintah wajib PASS: `cargo test` 119 unit dan 8 integrasi (2 ignored), `npm test` 95, `check:i18n` 722 key per bahasa, `check:size` terbesar 372 baris. Gate PASS untuk seluruh blok yang dapat dieksekusi di lingkungan ini. Ikon launcher pada perangkat Android fisik dan pembaca layar nyata tetap BELUM dan tidak diklaim.
- 2026-12-02: `applicationId` dan namespace Android diganti dari `com.zhaamon.app` menjadi `zhaamon.zhaa.web.id`. Paket Kotlin dan path `MainActivity.kt` ikut dipindah. `./gradlew clean assembleDebug assembleRelease` PASS; `aapt2 dump badging` membaca package dan launchable activity baru pada APK debug dan release.
- Skrip RouterOS (`.rsc`) dipindah ke folder `routeros/` dan di-embed lewat `src/routeros.rs`. Enam test baru memeriksa daftar berkas, isi embed, format, keseimbangan kurung, jam ROS6, dan invarian versi sync limit. `cargo test` kini 119 unit (2 ignored). Bukti ada di `docs/quality/routeros-scripts.md`. Pada saat itu gate akhir masih FAIL.
- Uji `tests/demo_features` menelusuri baca/tulis semua endpoint pada demo ROS6 dan ROS7: profil, user, voucher, binding, limit-sync, host/cookie/active, NTP, jadwal, script, setup, dan template. NTP demo kini menolak daftar server pada ROS6 dan menolak field SNTP pada ROS7. Profil demo mengadaptasi jam `on-login` per keluarga. Logo header dipotong rapat oleh `scripts/gen-icons.sh` dan ditampilkan 48/46/44 px di topbar serta 112 px di halaman Tentang. APK debug dan release dibangun ulang dengan aset baru memakai JDK 17 dan `GRADLE_USER_HOME`/`ANDROID_USER_HOME` di `/home/zhaa`.
- Redesain Neo-Brutalism pasca-Fase 7 memakai stylesheet dan pemilih tema yang ada. Bukti 748 tampilan Chromium dan build APK ada di `docs/quality/neo-brutalism.md`. Checklist manual akhir tetap terbuka.

- Fase 0 sampai 7 sudah dikerjakan. Bukti terbaru ada di `docs/quality/final-gate.md`. Pada saat itu Delivery Gate FAIL karena uji klik manual belum dijalankan; kini 36 langkah sudah dijalankan dan dicatat.
- Perapian CSS dan simetri komponen pasca-Fase 7 tercatat di `docs/quality/css-polish.md`. Perintah otomatis dan build Android PASS; pada saat itu gate akhir masih FAIL.
- Sprite ikon frontend memakai Lucide 1.84.0 lewat `scripts/icons.mjs`. ID lama dipertahankan, garis 2 px, ukuran 16/18/20 px, dan `npm run check:icons` PASS. Bukti ada di `docs/quality/icon-system.md`. Pada saat itu gate akhir masih FAIL.
- Primary jadi `#FF7959` di kedua tema. Item sidebar aktif memakai garis 2 px dan bayangan padat 3 px, item lain tetap rata. Aksi destruktif dipisah dari primary. Bukti dan kontras ada di `docs/quality/sidebar-primary.md`. Pada saat itu gate akhir masih FAIL.
- Semua field form memakai spesifikasi komponen yang sama. Durasi dan laju punya kontrol angka + satuan, jadi pengguna tidak mengetik `6h` atau `10M/10M` manual. `openForm`, sheet menu, dan halaman memakai kartu/modal bersama. Modal form memakai kartu field, kontrol majemuk selebar penuh, dan isi yang bergulir sendiri. `wrapPageCards()` sudah diperbaiki dari `HierarchyRequestError`. Label modal profil Bahasa Indonesia sudah tidak menyisakan istilah Inggris. Bukti ada di `docs/quality/form-components.md`. Pada saat itu gate akhir masih FAIL.
- Frontend memakai satu state koleksi, satu `ROUTES` di `static/js/routes.js`, dan komponen bersama di `static/js/ui/components/`.
- Katalog i18n ada di `static/js/i18n/` dengan 722 key per bahasa. `npm run check:i18n` PASS dan memeriksa sisa literal UI per batch.
- Teks UI pada 17 rute sudah memakai katalog. Uji klik 36 langkah sudah dijalankan pada 2026-12-02 dan buktinya ada di `docs/quality/click-through.md`.
- Pemilih bahasa ada di topbar dan sheet "Semua menu". Locale web tersimpan di `localStorage['zhaamon-locale']`; locale native tersimpan di SharedPreferences `zhaamon` / `locale` dan disamakan lewat `Android.setLocale`.
- `src/lib.rs` adalah akar modul. `src/main.rs` hanya membaca argumen, membangun state, memasang rute, dan menjalankan server.
- Kontrak `RouterOps` ada di `src/services/router_ops.rs`. Test service memakai `src/services/fake_router.rs` tanpa koneksi.
- Semua file Rust memenuhi batas 400 baris termasuk test. File terbesar 372 baris.
- Respons API menambah `i18n: {key, params}` di samping field lama. Payload sukses juga punya `warnings_i18n` atau `catatan_i18n` yang sejajar dengan teks lama. Klien memakai kunci itu dengan fallback ke teks lama.
- `gradlew assembleRelease` lolos dengan JDK 17. JDK 27 default belum didukung Kotlin DSL Gradle 8.10.2. Binary Rust dan APK release sudah dibangun ulang setelah perubahan info prosesor/merek dashboard dan perbaikan lebar field select modal pengguna/profil; APK siap dari `android/app/build/outputs/apk/release/app-release-unsigned.apk`. Pada saat itu gate akhir masih FAIL.
- Logo memakai emblem neo-brutalism, diturunkan ke `assets/brand/logo*.svg/png` dan `static/` oleh `scripts/gen-icons.sh`. Rute `/logo-light.png` dan UI memakai varian sesuai `data-theme`; favicon dan ikon PWA ikut diperbarui.
- README sudah diselaraskan dengan perilaku i18n, build Android, logo, dan struktur kode saat ini. Semua perintah otomatis PASS.
- 36 langkah di `docs/quality/click-through.md` sudah dijalankan pada 2026-12-02: 36/36 PASS per locale di Chromium headless. Sisa butir fisik (ikon launcher Android nyata, pembaca layar nyata, sentuhan perangkat) tidak diklaim. Jangan menulis PASS penuh perangkat fisik tanpa bukti baru.

## Aturan kerja

- Jangan mulai fase baru sebelum fase sebelumnya punya file bukti di `docs/quality/`.
- Maksimal 400 baris per file `.rs`, termasuk test. Ukur dengan `npm run check:size`.
- Teks baru memakai ASCII. Tanpa em dash atau en dash. Tanpa klaim buatan dan tanpa aset baru.
- Backend tetap kompatibel: `i18n: {key, params}` ditambahkan di samping `error`, `hint`, `title`, dan `detail`.
- Test lama yang memeriksa substring Bahasa Indonesia dipertahankan sampai fase 6.
- Jangan edit file yang sedang diedit agen lain. Buat checkpoint git sebelum handoff.

## Perintah sebelum menyatakan selesai

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets
npm test
npm run check:assets
npm run check:i18n
npm run check:size
```

Catatan: `check:size` baru PASS setelah Fase 2. `check:i18n` baru PASS setelah Fase 4.

## Penutup tiap fase

Saat Fase N selesai, tulis `docs/quality/phase-N.md` berisi baseline, daftar perubahan, hasil semua perintah di atas, dan Delivery Gate PASS atau FAIL berikut buktinya. Lalu perbarui bagian Status di file ini. Jangan hapus catatan fase lama.
