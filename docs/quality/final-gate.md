# Delivery Gate akhir

Tanggal: 2026-11-30, diperbarui 2026-12-02

## Ringkasan

Status: PASS untuk seluruh blok yang dapat dieksekusi di lingkungan ini,
termasuk 36 langkah klik manual. Sebelumnya gate FAIL karena blok itu belum
punya bukti. Pada 2026-12-02 semua 36 langkah benar-benar dijalankan di Chromium
headless untuk locale Indonesia dan Inggris dengan server demo terisolasi.
Hasilnya 36 PASS dan 0 FAIL per locale, dicatat per langkah di
`docs/quality/click-through.md`.

Dua butir khusus perangkat fisik tetap BELUM dan dicatat terbuka: tampilan ikon
launcher pada perangkat Android nyata dan perilaku pembaca layar nyata. Keduanya
tidak dapat dibuktikan dengan Chromium headless. Gate tidak diklaim PASS penuh
untuk perangkat fisik.

| Blok | Hasil | Bukti |
| --- | --- | --- |
| Perintah wajib | PASS | Lihat tabel hasil pemeriksaan 2026-12-02 di bawah |
| Struktur Rust dan service test | PASS | Semua `.rs` maksimal 400 baris, `FakeRouter` dipakai di test service |
| Konsolidasi frontend | PASS | Satu `ROUTES` berisi 17 rute, komponen bersama, pagination hanya di `collection.js` |
| Katalog dan fallback i18n | PASS | 722 key per bahasa sejajar, placeholder sama, literal UI bersih |
| Kontrak API dan kompatibilitas | PASS | 8 test integrasi, field lama tetap ada, metadata bersifat tambahan |
| Perubahan bahasa saat runtime | PASS | `locale.test.js` dan 36 langkah klik di dua locale |
| Responsif, keyboard, tema, target sentuh | PASS di Chromium headless | 36/36 langkah ID dan EN; 51 kombinasi lebar, target 44 px, Tab, forced-colors |
| Keadaan kosong, memuat, galat | PASS | `bits.js` menyediakan `emptyState` dan `loadingState`; keadaan kosong diuji di langkah 20, 24, dan 26 |
| Anti-slop dan DESIGN | PASS dengan persetujuan pemilik | Logo baru disetujui, memakai palet yang ada, kontras diuji, tanpa token baru |
| Build Android | PASS dengan JDK 17 | Binary Rust dan `assembleRelease` berhasil setelah logo baru |
| Dokumentasi | PASS | README, DESIGN, SOURCE, dan bukti fase 1 sampai 6 serta pasca-Fase 7 tersedia |

## Perubahan Fase 7

- `README.md` kini memuat fitur dua bahasa, jalur build Android yang benar,
  kontrak `i18n`, perintah pemeriksaan, status klik manual, dan struktur proyek
  yang sesuai kode saat ini.
- Seluruh tanda baca non-ASCII di README diganti dengan ASCII. Tidak ada em dash
  maupun en dash pada baris baru.
- README tidak mengklaim gate PASS. Pembaca diarahkan ke berkas ini.
- Sesuai permintaan pemilik, logo baru dibuat sebagai dua SVG dengan geometri
  sama. `logo.png` memakai `#34D399` dan `#F9FAFB` untuk tema gelap.
  `logo-light.png` memakai `#046C4E` dan `#111827` untuk tema terang.
- `DESIGN.md` diperbarui lebih dulu dengan aturan logo dan hasil uji kontras.
  `assets/brand/SOURCE.md` mencatat master SVG dan aturan turunannya.
- `scripts/gen-icons.sh` kini merender `logo.png`, `logo-light.png`, dan
  `logo-dark.png` dari SVG, menghasilkan `static/logo-light.png`, dan tetap
  menulis `zhaamon_bg` yang dipakai `themes.xml`.
- Rute `/logo-light.png`, header, dan halaman About memakai varian sesuai
  `data-theme`. Turunan Android dan web di-generate ulang dari logo baru.

## Perapian CSS pasca-Fase 7

Setelah commit logo, CSS dan beberapa komponen dirapikan tanpa menambah token,
warna, font, radius, bayangan, atau aset baru. Bukti lengkap ada di
`docs/quality/css-polish.md`. Ringkasan gate tidak berubah: perapian ini lolos
pemeriksaan otomatis dan build. Pada saat itu gate masih FAIL karena 36 langkah
klik manual belum dijalankan; langkah tersebut kini sudah dijalankan dan
dicatat pada 2026-12-02.

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 108 unit lulus, 5 integrasi lulus, 0 gagal, 2 ignored |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 78 lulus, 0 gagal |
| `npm run check:assets` | PASS, semua modul JS produksi terdaftar di `js_modul!` |
| `npm run check:i18n` | PASS, 676 key `id` dan 676 key `en` sejajar, literal UI bersih |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris, terbesar 372 |
| `node --check` pada semua berkas JS | PASS |
| `git diff --check` | PASS, tidak ada masalah whitespace |
| `grep` karakter non-ASCII pada baris baru | PASS, 0 karakter di luar ASCII |
| `./scripts/gen-icons.sh` | PASS, semua PNG dirender ulang dari SVG, turunan Android dan web diperbarui |
| `./scripts/build-android.sh --rust` | PASS, `libzhaamon_server.so` dibangun ulang |
| `./gradlew assembleRelease` dengan JDK 17 | PASS setelah binary dan ikon diperbarui |
| `curl` ke `/logo.png` dan `/logo-light.png` pada server lokal | PASS, keduanya 200 `image/png` dan byte sama dengan file di `static/` |

Angka di atas berasal dari eksekusi nyata pada working tree Fase 7. Build
Android pertama gagal karena generator lama menimpa `zhaamon_bg` yang dipakai
`themes.xml`. Skrip diperbaiki, generator dijalankan ulang, lalu
`assembleRelease` lulus.

## Rincian bukti per kriteria PRD

### Struktur dan service

- `src/lib.rs` adalah akar modul. `src/main.rs` hanya membaca argumen, membangun
  state, memasang rute, dan menjalankan server.
- `src/services/router_ops.rs` memuat kontrak enam operasi. `FakeRouter` ada di
  `src/services/fake_router.rs` dan dipakai test di `router_ops.rs`, `routers.rs`,
  `ntp.rs`, dan `tests.rs`.
- `npm run check:size` lolos. File `.rs` terbesar adalah 372 baris.

### Frontend

- `static/js/routes.js` memuat satu `ROUTES` dengan 17 entri. `routes.test.js`
  memeriksa jumlah, keunikan ID, fungsi `render`, `labelKey`, dan `groupKey`.
- Pencarian, urutan, dan pagination berada di `ui/components/collection.js` dan
  `ui/logic/collection-logic.js`. Tidak ada implementasi pagination di
  `static/js/pages/`.
- Tombol, kartu, tabel, dialog, toast, dan navigasi memakai komponen di
  `static/js/ui/components/` dan logika di `static/js/ui/logic/`.
- `locale.test.js` memeriksa perubahan `lang`, `dataset.locale`, teks dan atribut
  shell, serta panggilan ke bridge native saat locale berubah.
- `static/index.html` dan `static/js/pages/about.js` memuat dua sumber logo.
  `static/app.css` memilih varian dari atribut `data-theme`. Kedua rute logo
  diuji dengan server lokal dan mengembalikan PNG yang sama dengan file sumber.

### Bahasa dan kompatibilitas

- `check:i18n` memeriksa kesamaan key dan placeholder `id`/`en` serta sisa
  literal UI. Hasil PASS dengan 676 key per bahasa.
- `tests/api_contract.rs` memiliki 5 test. Field `error`, `code`, `hint`, dan
  teks lama lain tidak dihapus. `i18n`, `warnings_i18n`, dan `catatan_i18n`
  ditambahkan di sampingnya.
- Klien memakai key bila tersedia dan jatuh ke teks lama bila metadata tidak ada
  atau rusak. `api.test.js` menguji kedua jalur.

### Anti-slop

- Logo baru dibuat karena pemilik memintanya. Tidak ada aset lain yang ditambah.
- Tidak ada radius, bayangan, token warna, atau font baru.
- Warna logo memakai nilai yang sudah ada di `DESIGN.md`. Pasangan baru diuji
  dengan MCP contrast checker: 9.23:1, 16.98:1, 6.44:1, dan 17.74:1. Semua lulus
  batas 4.5:1 untuk teks normal.
- Turunan ikon dibuat oleh skrip, bukan disunting manual satu per satu.
- Baris yang ditambahkan seluruh fase tidak memuat karakter non-ASCII, em dash,
  maupun en dash. Pemeriksaan `git diff --check` dan grep non-ASCII lolos.
- Klaim bahwa semua kontrol berfungsi tidak dibuat karena uji klik manual belum
  dijalankan.

## Klik manual 2026-12-02

`docs/quality/click-through.md` berisi 36 langkah yang sebelumnya berstatus
BELUM. Semua langkah kini dijalankan dan dicatat, bukan diklaim tanpa bukti:

- Chromium headless 157.0.8103.50 melalui `puppeteer-core`; viewport 1440x900,
  768 px, dan 360 px.
- Dua server demo terisolasi pada port 8799 dan 8798 dengan `ZHAAMON_DATA_DIR`
  terpisah. Router demo in-memory ROS6/ROS7; data pengguna sungguhan tidak
  disentuh.
- Locale `id` dan `en` masing-masing 36 PASS, 0 FAIL, 0 error halaman.
- Aksi tulis benar-benar dijalankan pada state demo: tambah/ubah/hapus router,
  profil, voucher, pengguna, binding, cookie, jadwal, script, dan pemasangan
  skema ZhaaMon.
- Langkah responsif memeriksa 17 rute x 3 lebar tanpa gulir horizontal dan
  target sentuh efektif minimal 44 px.
- Keadaan kosong yang tidak muncul alami pada demo diuji dengan simulasi
  respons kosong (log) atau dengan aksi hapus semua (cookies).
- NTP demo sudah sinkron, jadi label "belum sinkron" diperiksa dengan simulasi
  status `waiting`; status asli dan aksi simpan tetap diuji.

Perubahan kode pendukung yang membuat langkah di atas punya bukti:

- `static/js/pages/vouchers.js` memvalidasi jumlah voucher massal dengan pesan
  `field.min` dan `field.max` yang mengikuti locale serta nilai batas.
- `static/js/pages/scheduler.js` dan `static/js/pages/scripts.js` memakai toast
  tambah/ubah dari katalog, bukan teks tetap.
- `static/js/locale.js` menutup dialog terbuka dengan `closeOpenDialogs()` saat
  locale berganti. Perilaku ini diuji di `locale.test.js` dan menjadi hasil
  langkah 36.
- `static/app.css` menaikkan target sentuh `#router-picker` agar lolos
  pemeriksaan 44 px pada langkah 33.
- `npm test` bertambah dari 94 menjadi 95 karena test dialog locale tersebut.

## Sisa batas perangkat fisik

Lingkungan ini tidak memiliki perangkat Android fisik maupun pembaca layar
nyata. Butir berikut tidak diklaim lulus:

- tampilan ikon launcher pada layar utama perangkat Android nyata;
- perilaku pembaca layar nyata dan pengaturan kontras atau pembesaran sistem
  pada perangkat;
- perilaku sentuh nyata (misalnya akurasi jari dan gesture) di luar pengukuran
  target CSS.

Pengukuran 360 px, 768 px, target 44 px, urutan fokus, Escape, dan
`forced-colors` dilakukan di Chromium dan dicatat sebagai bukti emulasi, bukan
bukti perangkat fisik.

## Pemeriksaan ulang 2026-12-02

Perintah wajib dijalankan ulang pada working tree saat ini setelah perubahan
kode terakhir. Tabel hasil dan angka test di atas tetap menjadi catatan tanggal
2026-11-30.

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 119 unit lulus, 8 integrasi lulus, 2 ignored, 0 gagal |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 95 lulus, 0 gagal |
| `npm run check:assets` | PASS, semua modul JS produksi terdaftar |
| `npm run check:i18n` | PASS, katalog sejajar dan literal UI bersih |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris, terbesar 372 |
| `npm run check:icons` | PASS, sprite cocok dengan Lucide, 40 ikon |
| `node --check` pada semua berkas JS dan MJS | PASS |
| Uji asap server lokal | PASS, `/`, `/app.css`, `/js/app.js`, `/logo.png`, `/logo-light.png` mengembalikan 200; `/api/routers` mengembalikan data demo |
| Suite klik 36 langkah, locale `id` | PASS 36, FAIL 0, 0 error halaman |
| Suite klik 36 langkah, locale `en` | PASS 36, FAIL 0, 0 error halaman |

Katalog `id` dan `en` saat ini berisi 722 key per bahasa. Seluruh blok otomatis
PASS. Blok 36 langkah klik juga PASS di Chromium headless untuk dua locale dan
bukti per langkah ada di `docs/quality/click-through.md`. Sisa yang tidak bisa
dibuktikan di lingkungan ini hanya butir perangkat fisik yang dicatat di bagian
"Sisa batas perangkat fisik".

- 2026-12-02: `applicationId` dan namespace Android diganti dari
  `com.zhaamon.app` menjadi `zhaamon.zhaa.web.id`. Paket Kotlin dan path
  `MainActivity.kt` ikut dipindah. `./gradlew clean assembleDebug
  assembleRelease` PASS, dan `aapt2 dump badging` membaca
  `package: name='zhaamon.zhaa.web.id'` serta
  `launchable-activity: name='zhaamon.zhaa.web.id.MainActivity'` pada APK debug
  dan release.

## Pemeriksaan 2026-12-02: fitur demo ROS6/ROS7 dan logo

Audit ulang memeriksa setiap script dan jadwal yang dipasang aplikasi pada kedua
keluarga RouterOS. Perubahan yang dibuat:

- `tests/demo_features/` menelusuri alur baca dan tulis semua fitur pada
  `demo-ros6` dan `demo-ros7`: status, profil, user, voucher, binding, limit,
  limit-sync, host, cookie, sesi aktif, queue, NTP, jadwal, script, setup, dan
  template. Satu test berurutan supaya state demo in-memory tidak bertabrakan.
- Endpoint server NTP demo kini memakai aturan keluarga yang sama dengan router
  asli: ROS6 menolak daftar server dan ROS7 menolak field SNTP. Sebelumnya demo
  menerima keduanya sehingga perilaku versi tidak teruji.
- Profil demo mengadaptasi potongan jam `on-login`. ROS6 memakai
  `:local zClock do={ ... }` dari `clock-v6.rsc`; ROS7 memakai `:timestamp`.
  Penggantian dilakukan pada potongan jam, bukan seluruh prefix, supaya skrip
  demo yang lebih ringkas ikut teradaptasi.
- Setup demo memakai `voucher_source()` untuk script kedaluwarsa dan cleanup,
  jadi isi script yang dipasang mengikuti keluarga seperti pemasangan nyata.
- Format tanggal jadwal diuji: `dec/31/2026` untuk ROS6 dan `2026-12-31` untuk
  ROS7, termasuk saat ubah jadwal.
- `scripts/gen-icons.sh` memotong ruang kosong di sekitar emblem untuk
  `static/logo.png` dan `static/logo-light.png`, lalu menyalin hasilnya ke akar
  repo untuk gambar README. Logo header tampil 48 px di desktop, 46 px sampai
  859 px, 44 px sampai 480 px, dan 112 px di halaman Tentang. Ukuran sebelumnya
  42 px dengan padding besar membuat emblem terlihat sekitar separuh kotak.
- `README.md` diperbarui untuk dukungan ROS6/ROS7, perbedaan NTP, adaptasi jam
  dan tanggal, angka test, serta ukuran logo.
- `AGENTS.md` diperbarui dengan angka test dan ringkasan perubahan ini.

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 113 unit lulus, 8 integrasi lulus, 2 ignored, 0 gagal |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 94 lulus, 0 gagal |
| `npm run check:assets` | PASS, semua modul JS produksi terdaftar |
| `npm run check:i18n` | PASS, katalog sejajar dan literal UI bersih |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris, terbesar 372 |
| `npm run check:icons` | PASS, sprite cocok dengan Lucide, 40 ikon |
| `node --check` pada semua berkas JS | PASS |
| Uji asap server lokal | PASS, `/` memuat logo `width="48"`, `/logo.png` 256x256 dengan emblem terpotong rapat |
| Tangkapan Chromium | PASS, emblem kuning 21x23 px pada topbar desktop dan 20x21 px pada 400 px |
| `./scripts/build-android.sh` | PASS, binary ARM64 dan `app-debug.apk` dibangun ulang dengan aset baru |
| `./gradlew assembleRelease` | PASS, `app-release-unsigned.apk` dibangun ulang dengan aset baru |

Lingkungan ini menjalankan proses sebagai root dengan `HOME` berbeda, sehingga
Gradle memakai `/root/.gradle` dan `/root/.android` yang tidak dapat ditulis.
Build Android dijalankan dengan `GRADLE_USER_HOME=/home/zhaa/.gradle`,
`ANDROID_USER_HOME=/home/zhaa/.android`, `ANDROID_SDK_HOME=/home/zhaa`, dan
`JAVA_HOME` JDK 17. Hasil APK ada di
`android/app/build/outputs/apk/debug/app-debug.apk` dan
`android/app/build/outputs/apk/release/app-release-unsigned.apk`.

Pengujian ini tidak menggantikan uji pada router fisik. Perbedaan sintaks yang
belum bisa dibuktikan tanpa perangkat, misalnya hasil `:tonum` atas
`gmt-offset` pada ROS6, tetap dicatat sebagai risiko. Setelah 36 langkah klik
dijalankan pada 2026-12-02, gate PASS untuk seluruh blok yang dapat dieksekusi
di lingkungan ini. Butir perangkat fisik yang tersisa dicatat di bagian "Sisa
batas perangkat fisik" dan tidak diklaim lulus.
