<p align="center">
  <a href="README.md">English</a> | <strong>Bahasa Indonesia</strong>
</p>

<p align="center">
  <img src="logo-light.png" alt="Logo ZhaaMon" width="220" />
</p>

<h1 align="center">ZhaaMon</h1>

<p align="center">
  Aplikasi manajemen hotspot MikroTik ringan untuk Android dan desktop.
</p>

ZhaaMon membantu Anda mengelola router, profil hotspot, voucher, binding, queue,
dan monitoring langsung dari perangkat Anda.

## Fitur

- **Manajemen Router** - Tambah, ubah, hapus router MikroTik dengan koneksi aman.
- **RouterOS 6 dan 7** - Deteksi keluarga versi per router; skrip, jadwal, NTP, dan on-login menyesuaikan sintaks ROS6 atau ROS7.
- **Profil Hotspot** - Kelola template limit uptime, masa berlaku, dan kuota voucher di MikroTik.
- **Pembuatan Voucher** - Buat voucher batch dengan limit uptime dan kuota data.
- **Otomasi RouterOS** - Pemeriksaan masa berlaku voucher, pembersihan voucher kedaluwarsa, reboot harian, dan sinkronisasi limit IP binding.
- **Sesi Aktif** - Lihat dan putus sesi pengguna aktif.
- **Manajemen Perangkat** - Kelola hosts, cookies, dan IP bindings.
- **Mode Demo** - Coba seluruh UI tanpa router MikroTik lewat demo RouterOS 6 dan RouterOS 7 (data sementara, tidak disimpan).
- **Desain Responsif** - UI responsif untuk desktop dan mobile.
- **Dua Bahasa** - Bahasa Indonesia dan Inggris di 17 rute, dengan pemilih di topbar dan sheet menu.

Di halaman **Hosts**, nama perangkat diambil dari hostname ARP, DHCP lease aktif,
atau komentar ARP yang cocok dengan IP dan MAC. Klik nama host, atau MAC jika
namanya kosong, untuk membuka formulir **Tambah IP Binding** dengan MAC dan IP
terisi. Jika binding sudah ada, klik membuka formulir **Ubah**.

## Status Rilis

- **Versi**: 0.1.0. Source siap dipublikasikan dengan checklist di
  `docs/PUBLISHING.md`.
- **Desktop**: binary release dapat dibangun dengan `cargo build --release`.
- **Android**: APK debug dapat dipasang untuk pengujian. APK release masih
  unsigned, jadi belum siap untuk distribusi.
- **Google Play**: belum siap. `targetSdk` masih 35, sedangkan Google Play
  mensyaratkan API 36 untuk aplikasi baru dan update sejak 31 Agustus 2026.
  Keystore, AAB, privacy policy, dan aset listing juga belum ada.
- **Batas pengujian**: ikon launcher, pembaca layar, dan sentuhan pada perangkat
  fisik belum diverifikasi. Lihat `docs/quality/final-gate.md`.

## Kebutuhan

- **Rust** 1.89 atau lebih tinggi
- **RouterOS** 6.49.x dan 7.x untuk pengelolaan hotspot melalui API biner. ZhaaMon mendeteksi keluarga versi per router (`ros6`, `ros7`, `ros8plus`) lewat `/system/resource/print`. Perilaku khusus versi diletakkan di adapter service, bukan endpoint/UI terpisah, supaya ROS 8+ bisa ditambah tanpa duplikasi penuh. Saat ini ROS 8+ masih ditolak dengan pesan yang jelas sampai perilakunya diverifikasi. Di halaman NTP Client, pilih **Atur SNTP** untuk mengubah Primary NTP dan Secondary NTP pada v6. Tombol **Pasang ZhaaMon** di halaman Script Router atau Jadwal memilih skrip kedaluwarsa dan cleanup sesuai versi. User API perlu izin baca `system` agar deteksi versi, NTP, profil, setup, dan template script berfungsi.
- **Python** 3.8+ (opsional, hanya untuk `scripts/uji-kill9.sh`)

## Build

### Desktop

```bash
cargo build --release
./target/release/zhaamon-server --bind 127.0.0.1 --port 8788
```

Buka `http://localhost:8788` di browser. Server menerima koneksi loopback saja.
Untuk akses dari komputer lain, gunakan tunnel SSH terautentikasi dengan
`ssh -L 127.0.0.1:8788:127.0.0.1:8788 user@host-server`, lalu buka alamat yang sama.

### Android

Build APK rilis (unsigned) dengan Gradle. Gunakan JDK 17:

```bash
export JAVA_HOME=/path/to/jdk-17
cd android
./gradlew assembleRelease
```

Hasilnya ada di `android/app/build/outputs/apk/release/app-release-unsigned.apk`.

Untuk APK yang memuat JS dan Rust terbaru, bangun ulang binary lalu APK debug:

```bash
./scripts/build-android.sh          # binary Rust + APK debug
./scripts/build-android.sh --rust   # binary Rust saja
./scripts/build-android.sh --apk    # APK debug saja
```

Skrip menyalin binary ke
`android/app/src/main/jniLibs/arm64-v8a/libzhaamon_server.so` dan otomatis
memakai `~/android-tools/jdk-17*` bila tersedia. Hasil APK ada di
`android/app/build/outputs/apk/debug/app-debug.apk`.

> **JDK:** Gradle 8.10.2 dengan Kotlin DSL gagal pada JDK 27 dengan pesan
> `IllegalArgumentException: 27.0.1.1`. Set `JAVA_HOME` ke JDK 17 bila `java`
> di PATH menunjuk versi yang lebih baru.

### Kompatibilitas APK

- Versi APK mengikuti `Cargo.toml` lewat `android/version.properties` yang
  dihasilkan oleh `scripts/build-android.sh`.
- Minimum Android 7.0 (API 24), target SDK 35, dan hanya `arm64-v8a`. HP 32-bit
  atau x86 tidak didukung.
- APK menjalankan server Rust `libzhaamon_server.so` di dalam aplikasi tanpa
  root dan tanpa Termux. WebView memuat `http://127.0.0.1:8788`, bukan browser
  eksternal. Jembatan `Android.*` dipakai untuk cetak, bagikan, dan simpan CSV.
- UI, katalog bahasa, logo, dan aset lain disematkan saat kompilasi. Setiap
  perubahan JS/CSS/Rust perlu `scripts/build-android.sh` lalu
  `assembleRelease` supaya APK tidak memuat aset lama.
- Pengelolaan hotspot memakai adapter versi: kompatibel RouterOS 6.49.x dan 7.x. RouterOS 8+ sementara ditolak sampai perilakunya diverifikasi. User API perlu izin baca `system` untuk deteksi versi.
- Hasil `assembleRelease` belum ditandatangani. Untuk distribusi, tandatangani
  APK dengan keystore sendiri.

## Bahasa dan i18n

Katalog terjemahan ada di `static/js/i18n/id.js` dan `static/js/i18n/en.js`.
Kedua katalog memiliki 722 key dan placeholder yang sama. Pemilih bahasa ada di
topbar dan sheet **Semua menu**. Pilihan tersimpan di
`localStorage['zhaamon-locale']`; bila kosong, awalan `navigator.language`
menentukan bahasa awal. `<html lang>` dan seluruh rute ikut berubah tanpa reload.

Di APK, pilihan bahasa native tersimpan di SharedPreferences `zhaamon`, key
`locale`. Web UI menyamakannya lewat `Android.setLocale(locale)`. Tanpa pilihan,
bahasa native mengikuti `Locale.getDefault().language`.

Logo UI juga mengikuti tema. `/logo.png` dipakai pada tema gelap dan
`/logo-light.png` pada tema terang. Keduanya dihasilkan dari emblem SVG di
`assets/brand/` oleh `scripts/gen-icons.sh`. Skrip itu memotong ruang kosong di
sekitar emblem agar logo header tidak terlihat kecil: 48 px di topbar desktop,
46 px pada layar sampai 859 px, 44 px pada layar sampai 480 px, dan 112 px di
halaman Tentang. Favicon dan ikon PWA memakai emblem yang sama.

Backend tetap mengirim teks Bahasa Indonesia sebagai fallback. Respons galat
menambahkan `i18n: {key, params}`. Payload sukses tertentu menambahkan
`warnings_i18n` atau `catatan_i18n` yang sejajar indeksnya dengan `warnings`
atau `catatan`. Klien lama tetap menerima field teks lama seperti sebelumnya.

## Konfigurasi

### Variabel Lingkungan

- `ZHAAMON_DATA_DIR` - Lokasi folder data (default: `~/.local/share/zhaamon`)
- `XDG_DATA_HOME` - Fallback jika `ZHAAMON_DATA_DIR` tidak set

### Opsi CLI

```bash
./target/release/zhaamon-server \
  --bind 127.0.0.1 \
  --port 8788 \
  --request-timeout 180 \
  --attempt-timeout 20
```

## Penyimpanan Data

Server menyimpan berkas berikut di perangkat:

- `routers.json` - Daftar router (kredensial, koneksi)
- `profile-meta.json` - Metadata cadangan untuk profil lama
- `server.log` - Log aplikasi (Android)

Folder data:
- **Desktop**: `~/.local/share/zhaamon`
- **Android**: `/data/data/zhaamon.zhaa.web.id/files/`

## Profil dan Voucher Hotspot

- **Limit uptime** adalah total waktu online. Saat membuat batch, ZhaaMon membaca template satu kali dan mengirim `limit-uptime` serta `limit-bytes-*` pada setiap perintah tambah user hotspot.
- **Masa berlaku** dihitung sejak login pertama dan terus berjalan saat user offline. Jika diisi, skrip `on-login` mencatat waktu kedaluwarsa dalam komentar user berformat `ZHAAEXP=<waktu>`. Skrip mengisi komentar yang kosong dan mempertahankan penanda yang sudah ada.
- **Template voucher** disimpan pada baris komentar `# ZhaaMon profile v1 ...` di awal `on-login` profil MikroTik. Formulir profil dan generator membaca template yang sama lewat setiap IP yang menuju MikroTik tersebut.

Untuk profil lama, buka **Profil Pengguna** dari entri router yang masih memiliki
metadata lokal, periksa limit uptime, kuota, dan masa berlaku, lalu simpan profil.
Gunakan **Kelola Router -> Hubungkan profil** jika metadata lokal lama perlu
dibaca dari alamat lain sebelum profil disimpan. Jika aplikasi menampilkan
**Perlu disimpan**, lengkapi template sebelum membuat voucher.

## Script dan Jadwal RouterOS

Di **Sistem -> NTP Client**, tambahkan alamat server NTP, aktifkan klien, lalu
muat ulang hingga status **Sinkron** sebelum voucher pertama dipakai. Server
statis dapat diubah atau dihapus. Server dinamis, misalnya dari DHCP, tampil
untuk pemeriksaan. Isi **Masa berlaku voucher** di **Profil Pengguna** jika paket perlu
kedaluwarsa berdasarkan waktu kalender. Klik **Pasang ZhaaMon** dari halaman
**Jadwal** atau **Script Router** untuk memasang otomasi berikut.

| Script | Jadwal | Tindakan |
| --- | --- | --- |
| `ZhaaMon-Voucher-Expiry` | Tiap 1 menit | Menonaktifkan voucher dengan penanda `ZHAAEXP` yang valid dan telah lewat, lalu memutus sesi aktifnya. |
| `ZhaaMon-Cleanup-Disabled` | Tiap 7 hari pukul 00:00 | Menghapus voucher nonaktif dengan penanda `ZHAAEXP` yang valid dan telah lewat. |
| `ZhaaMon-Auto-Reboot` | Setiap hari pukul 04:00 | Me-reboot router. |
| `ZhaaMon-Binding-Limit-Sync` | Awalnya tiap 1 menit, bisa diubah di **Sistem -> Jadwal** | Memperbarui target queue saat IP berubah dan menghapus queue bertag MAC ZhaaMon jika binding-nya sudah dihapus. |

Di **IP Binding**, gunakan **Jalankan auto-sync sekarang** untuk menjalankan
script yang terpasang sekali dengan tetap memakai isi script dan interval jadwal router.

Queue limit memakai komentar `ZhaaMon-Binding:<MAC>`, misalnya
`ZhaaMon-Binding:AA:BB:CC:00:01:30`. Untuk queue lama dengan tag ID seperti
`ZhaaMon-Binding:*2`, pilih **Aktifkan dukungan tag MAC** jika tombol itu muncul,
lalu buka **Atur limit** pada binding terkait dan simpan ulang. ZhaaMon mengubah
komentar pada queue yang sama jika targetnya cocok. Jika ada konflik, periksa
queue terkait di MikroTik sebelum melanjutkan. Untuk script kustom, pastikan
script tersebut membaca tag berbasis MAC sebelum mengganti komentar queue.

Jika muncul **Perbaiki script auto-sync**, gunakan tombol itu untuk memperbaiki
sintaks script MAC standar yang terpasang. Setelah perbaikan, jalankan script
dengan **Jalankan auto-sync sekarang**.

Jika script lama sudah mendukung MAC, pilih **Aktifkan pembersihan queue** untuk
memperbarui isinya sambil mempertahankan interval scheduler. Pembersihan memakai
tag `ZhaaMon-Binding:<MAC>` yang ditulis ZhaaMon. Queue bertag ID lama seperti
`ZhaaMon-Binding:*2` perlu dimigrasikan lewat **Atur limit** agar ikut dibersihkan.

Halaman **Hotspot -> Queues** menampilkan seluruh simple queue dan mendeteksi empat
penyebab limit terasa "jebol": target masih placeholder `192.0.2.1/32`, aturan
`fasttrack-connection` yang aktif, profil/voucher yang masih memakai `rate-limit`
saat queue binding aktif, serta kuota bytes/uptime yang habis tetapi sesi masih
terhubung. Target placeholder bisa diperbaiki lewat **Jalankan auto-sync**;
sesi yang kuotanya habis bisa diputus dari halaman ini. Dua gejala lainnya
memakai panduan karena menyangkut konfigurasi router/profil. Tindakan perbaikan
tidak mengubah script atau jadwal yang sudah terpasang.

Pemeriksaan kedaluwarsa dan cleanup berjalan hanya saat NTP sinkron. Pada
RouterOS 6, skrip memakai `last-update-from` sebagai cadangan status sinkron dan
menghitung UTC dari `/system clock get` karena `:timestamp` tidak tersedia.
Pada RouterOS 7, skrip memakai `:timestamp` langsung. Format `start-date` jadwal
juga disesuaikan: `dec/31/2026` untuk ROS6 dan `2026-12-31` untuk ROS7. Gunakan
**Pasang ulang** untuk menerapkan versi terbaru pada script dan jadwal yang sudah
terpasang. Opsi ini mengganti penyesuaian pada script dan jadwal ZhaaMon yang
dikelola aplikasi. Simpan ulang profil untuk memperbarui skrip `on-login` bawaan
ZhaaMon.

## Endpoint API

Endpoint yang membaca atau mengubah konfigurasi RouterOS memakai router yang dipilih.

Respons galat memiliki `error`, `code`, opsional `hint`, dan `i18n` berupa
`{key, params}`. Respons status router, setup ZhaaMon, dan auto-sync limit juga
dapat memiliki `warnings_i18n` atau `catatan_i18n`. Field array ini sejajar
dengan array teks lama. UI memakai key bila dikenal, lalu jatuh ke teks lama bila
key tidak tersedia.

### Router
- `GET /api/routers` - List semua router
- `POST /api/routers` - Tambah router baru
- `PUT /api/routers/{id}` - Update router
- `DELETE /api/routers/{id}` - Hapus router
- `POST /api/routers/{id}/status` - Status router

### Profil
- `GET /api/routers/{id}/hotspot/profiles` - List profil
- `POST /api/routers/{id}/hotspot/profiles` - Tambah profil
- `POST /api/routers/{id}/hotspot/profiles/{pid}` - Update profil
- `DELETE /api/routers/{id}/hotspot/profiles/{pid}` - Hapus profil

### Voucher
- `POST /api/routers/{id}/hotspot/vouchers` - Buat voucher batch

Jika batch berhenti setelah sebagian voucher dibuat atau hasil penambahan
terakhir belum pasti, respons memuat `ok: false`, `requested`, `count`,
`vouchers` yang sudah dikonfirmasi, dan `failure`. Jika ada
`failure.unconfirmed_code`, periksa kode tersebut di router sebelum mengulang.

### Pengguna
- `GET /api/routers/{id}/hotspot/users` - List user terdaftar
- `GET /api/routers/{id}/hotspot/active` - List sesi aktif
- `POST /api/routers/{id}/hotspot/users` - Tambah user
- `DELETE /api/routers/{id}/hotspot/users/{uid}` - Hapus user

### Queue
- `GET /api/routers/{id}/queues` - Daftar simple queue, ringkasan, dan temuan penyebab limit tidak berlaku (baca saja)

### Sistem
- `GET /api/routers/{id}/system/ntp-client` - Status klien dan daftar server NTP
- `PUT /api/routers/{id}/system/ntp-client` - Aktifkan atau nonaktifkan klien NTP
- `POST /api/routers/{id}/system/ntp-client/servers` - Tambah server NTP statis
- `PUT /api/routers/{id}/system/ntp-client/servers/{sid}` - Ubah alamat atau status server statis
- `DELETE /api/routers/{id}/system/ntp-client/servers/{sid}` - Hapus server statis
- `GET /api/system/voucher-expiry-template` - Ambil template script kedaluwarsa yang juga dipakai installer
- `GET /api/routers/{id}/system/scripts` - List script
- `POST /api/routers/{id}/system/scripts/{sid}/run` - Run script manual
- `GET /api/routers/{id}/system/scheduler` - List jadwal
- `POST /api/routers/{id}/system/setup-zhaamon` - Setup skema kadaluarsa otomatis

## Pengujian

Jalankan pemeriksaan sebelum menyatakan perubahan selesai:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets
npm test
npm run check:assets
npm run check:i18n
npm run check:size
npm run check:icons
git diff --check   # bila memakai git
```

Jalankan `npm install` sekali sebelum `npm run check:icons` atau `npm run icons:build`.
Kedua perintah itu memakai `lucide-static` dari `node_modules` untuk menyusun
sprite ikon di `static/index.html`. Aplikasi sendiri tidak memuat paket itu.
Kredit dan lisensi ikon ada di `THIRD_PARTY_NOTICES.md`.

`cargo test` menjalankan 119 test unit dan 8 test integrasi, termasuk
`tests/demo_features` yang menelusuri alur baca/tulis semua fitur pada demo
RouterOS 6 dan RouterOS 7. Dua test router fisik tetap ignored. `npm test`
menjalankan 95 test JavaScript tanpa dependency runtime. `node --check` juga
dijalankan pada semua berkas `static/js/*.js`.

Daftar 36 langkah klik manual ada di `docs/quality/click-through.md`. Semua
langkah dijalankan pada 2026-12-02 di Chromium headless untuk locale ID dan EN
dengan server demo terisolasi; hasilnya 36/36 PASS per locale. Ikon launcher
pada perangkat Android fisik dan pembaca layar nyata tidak tersedia di
lingkungan ini, jadi keduanya dicatat terbuka dan tidak diklaim. Bukti otomatis
tiap fase ada di `docs/quality/phase-1.md` sampai `docs/quality/phase-6.md`
beserta bukti pasca-Fase 7. Status gate akhir ada di
`docs/quality/final-gate.md`. Bukti sistem ikon ada di
`docs/quality/icon-system.md`. Bukti warna primary dan sidebar ada di
`docs/quality/sidebar-primary.md`.

## Pengembangan

### Struktur Proyek

```
src/
  |-- lib.rs               - Module root
  |-- main.rs              - Args, state, routes, server
  |-- handlers/            - HTTP handlers, split per domain
  |   |-- routers.rs
  |   |-- demo/, devices/, ntp/, profiles/, system/, users/
  |   `-- basic.rs         - Embedded JS module registry
  |-- services/            - Business logic and RouterOps contract
  |   |-- router_ops.rs
  |   |-- fake_router.rs   - Tests without a connection
  |   `-- tests.rs
  |-- mikrotik/            - RouterOS API client and status parsing
  |-- store/               - Local JSON storage
  |-- error/               - Error model and HTTP mapping
  `-- routes.rs            - Route wiring

static/
  |-- index.html           - UI entry point
  |-- app.css              - Styling (dark/light theme)
  |-- bridge.js            - WebView and Android bridge fallback
  `-- js/
      |-- app.js           - Frontend bootstrap
      |-- api.js           - HTTP client and i18n fallback
      |-- routes.js        - Single route registry
      |-- locale.js        - Locale state and shell sync
      |-- nav.js, state.js, dom.js, format.js, theme.js
      |-- i18n/            - id.js, en.js, index.js
      |-- pages/           - One module per route
      |-- ui/
      |   |-- components/  - Shared buttons, list, dialog, toast
      |   `-- logic/       - DOM-free UI logic
      `-- *.test.js        - node:test unit tests

scripts/
  |-- icons.mjs           - Generator dan pemeriksa sprite ikon Lucide
  `-- build-android.sh    - Build binary Rust untuk APK

android/
  |-- app/
  |   `-- src/main/kotlin/zhaamon/zhaa/web/id/MainActivity.kt
  `-- build.gradle.kts
```

### Profil Build

```toml
[profile.release]
strip = true
lto = true
opt-level = "z"
codegen-units = 1
```

Binary size: sekitar 3.2 MB (release build dengan profil di atas)

## Keamanan

- Kredensial router hanya disimpan lokal di device. Berkas `routers.json`
  memakai mode 0600, tetapi isinya belum dienkripsi, jadi lindungi akses ke
  folder data perangkat. Laporan keamanan mengikuti `SECURITY.md`.
- API-SSL (port 8729) memerlukan sidik jari SHA-256 sertifikat router. Ambil
  sidik jari dari salinan sertifikat yang berasal dari sumber tepercaya.
  Untuk sertifikat PEM, jalankan `openssl x509 -in router.pem -noout -fingerprint -sha256`
  dan salin nilai setelah tanda `=` ke formulir router. Isi sidik jari untuk
  konfigurasi TLS lama dan perbarui nilainya saat sertifikat diganti.
- Atomic file writes mencegah data corruption
- Input validation pada semua endpoint

## Performa

- Connection timeout: 12 detik
- Read timeout: 20 detik (adjustable)
- Write timeout: 20 detik
- Request timeout: 180 detik
- Percobaan ulang otomatis untuk operasi baca (2x)
- Cache router status (5 detik TTL)

## Pemecahan Masalah

### Koneksi gagal ke router

- Cek IP & port router (default: 8728)
- Pastikan API RouterOS enabled di router
- Verifikasi kredensial username/password
- Cek firewall/AP isolation jika menggunakan WiFi

### Data tidak tersimpan

- Untuk profil lama yang terlihat kosong dari IP baru, buka entri dengan metadata lama dan simpan profil di MikroTik.
- Untuk masalah konfigurasi lokal, periksa izin folder data, ruang disk, dan log server.

### Voucher belum kedaluwarsa

- Periksa nilai **Masa berlaku voucher**, status NTP, dan jadwal `ZhaaMon-Voucher-Expiry`.
- Setelah login pertama, lihat komentar user untuk memastikan `ZHAAEXP=` terisi dengan waktu yang valid. Komentar yang sudah berisi teks membuat skrip pencatat waktu melewati user itu.
- Lihat log RouterOS melalui halaman **Log Hotspot** atau `/log print`.

## Lisensi

MIT License. Teks lengkap ada di `LICENSE`. Bebas digunakan, dimodifikasi, dan
didistribusikan dengan tetap menyertakan pemberitahuan hak cipta.

## Kontribusi

Fork repository, buat branch, commit changes, dan buat pull request.

## Versi

- **Versi**: 0.1.0 (sumber: `Cargo.toml`)
- **Build**: Lite Version
- **Updated**: 2026-12-03
- **Changelog**: `CHANGELOG.md`
- **Publish**: `docs/PUBLISHING.md`
- **Gate**: lihat `docs/quality/final-gate.md`

---

**Developed with care for hotspot administrators**
