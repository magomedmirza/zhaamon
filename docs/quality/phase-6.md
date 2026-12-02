# Fase 6: kode pesan backend dan string Kotlin

Tanggal: 2026-11-30

Catatan 2026-12-02: uji klik manual 36 langkah yang disebut belum dijalankan di
dokumen ini sudah dijalankan dan dicatat di
`docs/quality/click-through.md`. Status gate terbaru ada di
`docs/quality/final-gate.md`.

## Baseline

Angka awal diambil dari `docs/quality/phase-5.md` dan working tree sebelum Fase 6 dimulai.

| Ukuran | Sebelum | Sesudah |
| --- | ---: | ---: |
| Key per bahasa | 668 | 676 |
| Test JavaScript lulus | 75 | 78 |
| Test Rust unit lulus | 107 | 108 |
| Test Rust integrasi lulus | 3 | 5 |
| Test Rust ignored | 2 | 2 |
| File `.rs` terbesar | 372 baris | 372 baris |
| Field metadata payload sukses | 0 | 4 |
| `gradlew assembleRelease` | belum dijalankan | PASS dengan JDK 17 |

Delapan key baru terdiri dari 2 key `binding.note.*`, 3 key `setup.note.*`, dan 3 key `status.warning.*`. Katalog `id` dan `en` tetap sejajar.

Catatan baseline: `phase-5.md` mencatat 667 key. Hitung ulang entri unik dari commit `d3c9fa0` memberi 668 key pada `id` dan 668 pada `en`. Selisih satu sudah ada sebelum Fase 6 dan tidak diubah oleh fase ini.

## Perubahan

### 1. Metadata i18n pada payload sukses

Field baru ditambahkan di samping field teks lama. Field lama tidak dihapus dan tidak diubah isinya.

| Struct | Field baru | Isi |
| --- | --- | --- |
| `RouterStatus` | `warnings_i18n` | Sejajar indeksnya dengan `warnings` |
| `DemoStatus` | `warnings_i18n` | Diteruskan ke `RouterStatus` demo |
| `ZhaaMonSetupHasil` | `catatan_i18n` | Sejajar indeksnya dengan `catatan` |
| `LimitSyncHasil` | `catatan_i18n` | Sejajar indeksnya dengan `catatan` |

Semua field memakai `#[serde(skip_serializing_if = "Vec::is_empty")]`, sehingga payload lama tidak membengkak bila tidak ada catatan. Kunci yang dipakai:

- `status.warning.clock`, `status.warning.active`, `status.warning.users` dengan `params.detail` berisi teks galat pembacaan.
- `setup.note.ntp_unsynced` dengan `params.status`, `setup.note.expiry_missing`, `setup.note.already_installed`.
- `binding.note.no_limits`, `binding.note.sync_ran` untuk hasil auto-sync limit binding.

Teks fallback Bahasa Indonesia tetap diproduksi backend untuk log dan klien lama. Klien baru membaca metadata, lalu jatuh ke teks lama bila metadata tidak ada atau rusak.

### 2. Konsumsi metadata di frontend

- `static/js/api.js` mendapat `localizedText(meta, fallback)`. Fungsi ini membaca `meta.key` dan `meta.params`, lalu memakai `t()` bila key dikenal. Metadata yang bukan objek, key bukan string, atau key tidak ada di katalog jatuh ke teks lama.
- `pages/dashboard.js` dan `pages/routers.js` memakai `warnings_i18n[i]` untuk tiap `warnings[i]`.
- `ui/zhaamon-setup.js` dan `pages/binding.js` memakai `catatan_i18n[i]` untuk tiap `catatan[i]`.
- `locale.js` memanggil `window.ZhaaMon.setLocale(next)` setelah pergantian bahasa. Panggilan dibungkus `try/catch`, jadi browser biasa tetap bekerja.

### 3. String native Android

`MainActivity.kt` kini menyimpan pilihan bahasa native di SharedPreferences `zhaamon`, key `locale`. Aturan pilihan sama dengan web: nilai tersimpan `id` atau `en` menang, jika kosong maka awalan `Locale.getDefault().language` yang menentukan. Metode `tr(id, en)` dipakai untuk semua teks yang terlihat pengguna.

String yang dilokalikan: tagline splash, status mulai server, status muat UI, pesan binary tidak ditemukan, pesan server gagal, pesan exception, pesan restart, empat teks dialog keluar, pesan MediaStore ditolak, tiga pesan penyimpanan file. Nama `ZhaaMon` sengaja tidak diterjemahkan. Elipsis Unicode diganti tiga titik ASCII.

Jembatan baru `Android.setLocale(locale)` menerima hanya `id` atau `en`, menyimpan pilihan, lalu menggambar ulang status splash bila overlay masih terlihat. WebView tidak di-reload. `static/bridge.js` membuka `ZhaaMon.setLocale(locale)` dengan pola yang sama seperti `setTheme`. Tidak ada dependensi, resource, ikon, atau warna baru.

### 4. Test

- `src/mikrotik/tests_status.rs`: assertion lama untuk substring `jam router` dipertahankan. Assertion baru memeriksa `warnings_i18n[0]["key"]` dan `params.detail`. Alasan: kode pesan kini tersedia, jadi test boleh memeriksa kontrak baru tanpa menghapus bukti fallback lama.
- `src/services/tests.rs`: test urutan setup memeriksa `catatan_i18n` untuk NTP belum sinkron dan kondisi siap tanpa catatan.
- `src/handlers/devices/limit_sync/install.rs`: test baru memeriksa dua key `binding.note.*` berurutan.
- `tests/api_contract.rs`: dua test baru memeriksa payload sukses. Field lama `uptime`, `partial`, dan `warnings` tetap ada; `warnings_i18n` sejajar dan mengandung key serta params. Field `warnings_i18n` tidak dikirim bila kosong.
- `static/js/api.test.js`: tiga test baru untuk `localizedText`, termasuk metadata rusak dan key yang tidak dikenal.
- `static/js/locale.test.js`: test baru memastikan `applyLocale()` memanggil bridge native dan tetap aman bila bridge melempar galat.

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
| `./gradlew assembleRelease --no-daemon` dari `android/` | PASS dengan JDK 17 |

Build Android pertama dengan `java` default Gagal. Mesin memakai JDK 27 dan Kotlin DSL Gradle 8.10.2 menolak versi tersebut dengan `IllegalArgumentException: 27.0.1.1`. Build ulang memakai:

```bash
JAVA_HOME=/usr/lib/jvm/java-17-openjdk PATH=/usr/lib/jvm/java-17-openjdk/bin:$PATH \
  ./gradlew assembleRelease --no-daemon
```

Hasilnya `BUILD SUCCESSFUL`. Warning depresi Android lama (`SOFT_INPUT_ADJUST_RESIZE`, `statusBarColor`, `navigationBarColor`) sudah ada sebelumnya dan tidak ditambah Fase 6.

Baris yang ditambahkan Fase 6 tidak memuat karakter non-ASCII, em dash, maupun en dash.

## Batas fase ini

- APK hasil `assembleRelease` memuat kode Kotlin terbaru, tetapi file `android/app/src/main/jniLibs/arm64-v8a/libzhaamon_server.so` masih binary yang sudah ada di repo. Perubahan JS dan metadata Rust belum tertanam di binary itu. Untuk distribute APK dengan UI terbaru, jalankan `./scripts/build-android.sh` agar binary Rust dibangun ulang, lalu pasang APK hasil build. Fase 6 tidak mengubah aset binary.
- Uji klik manual belum dijalankan. `docs/quality/click-through.md` tetap berstatus BELUM dan tidak diklaim lulus.
- Test router nyata tetap `#[ignore]` karena memerlukan RouterOS sungguhan.
- Field lama di respons API sengaja dipertahankan untuk kompatibilitas APK lama.

## Delivery Gate Fase 6: PASS

- Kriteria PRD terpenuhi: kontrak API teruji dan `./gradlew assembleRelease` lolos.
- Backend tetap kompatibel: tidak ada field lama yang dihapus atau diubah.
- Katalog `id` dan `en` sejajar pada 676 key.
- Semua perintah wajib lolos dengan angka yang berasal dari eksekusi nyata.
- Batas distribusi binary dan uji klik manual dicatat di atas, bukan diklaim selesai.
