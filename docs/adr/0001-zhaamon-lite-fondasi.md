# ZhaaMon Lite sebagai fondasi yang stabil

Status: Accepted
Tanggal: 2026-12-03

## Konteks

ZhaaMon 0.1.0 adalah versi Lite. Versi Pro direncanakan menambahkan RADIUS,
billing, harga, PPPoE, dan fitur lain. Lite harus tetap kecil, stabil, dan bisa
dirilis sendiri, termasuk untuk router kelas hAP lite dan APK Android ARM64.
Tanpa batas yang tegas, fitur Pro akan masuk ke domain Lite dan memperbesar
permukaan uji serta mengubah data atau API Lite.

## Keputusan

1. `main` adalah Lite. Lingkup Lite adalah fitur yang sudah ada: hotspot,
   voucher, profil, pengguna, sesi aktif, host, cookie, IP binding, queue, log,
   NTP, jadwal, script, dan pengelolaan router. RADIUS, billing, harga, PPPoE,
   dan fitur Pro lain tidak termasuk Lite.
2. Pro adalah domain baru, bukan salinan Lite. Kode Pro masuk ke modul baru
   (handler, service, halaman, dan katalog i18n tambahan) dan memakai komponen
   serta kontrak yang sudah ada. Lite tidak boleh bercabang di dalam handler
   hanya untuk Pro.
3. Identitas Lite tetap: `applicationId zhaamon.zhaa.web.id`, nama ZhaaMon,
   rute, dan kontrak API Lite. Perubahan yang memutus data atau API Lite
   memerlukan ADR baru dan rencana migrasi.
4. Data Lite tetap di `routers.json` dan `profile-meta.json`. Data Pro disimpan
   di berkas terpisah dengan versi skema sendiri. Lite tidak boleh menulis,
   menghapus, atau menimpa berkas Pro. Jika suatu saat field Pro harus masuk ke
   berkas Lite, field asing wajib dipertahankan saat round-trip dan diuji.
5. API Lite tetap kompatibel. Metadata baru hanya ditambahkan di samping field
   lama. Endpoint Pro memakai namespace domain sendiri dan tidak mengubah
   respons endpoint Lite. `/api/info` boleh bertambah `edition` dan
   `capabilities` saat Pro dimulai.
6. UI Lite memakai `static/js/routes.js` yang sudah ada. Halaman Pro mendaftar
   sebagai entri baru dengan penanda capability dan tidak muncul di navigasi
   Lite. Modul JS baru wajib terdaftar di `js_modul!`.
7. Rilis Lite berdiri sendiri. Versi, changelog, dan artefak Lite tidak
   menunggu Pro. Source Lite tetap MIT. Jika Pro tertutup, kode Pro tidak boleh
   di-commit ke repo ini.
8. Bentuk distribusi Pro (aplikasi terpisah atau fitur yang dibuka di aplikasi
   yang sama) tidak diputuskan di ADR ini. Keputusan itu dibuat saat Pro
   dimulai dan dicatat di ADR terpisah.

## Alternatif yang ditolak

- **Fork Lite menjadi repo Pro sejak sekarang.** Ditolak karena 17 rute,
  katalog i18n, test, adapter RouterOS, dan jembatan Android akan bercabang
  dan sulit diselaraskan.
- **Menambahkan fitur Pro langsung ke domain Lite.** Ditolak karena memperbesar
  binary dan permukaan uji Lite, serta mengubah data atau API Lite untuk
  kebutuhan yang belum tentu dipakai.
- **Menentukan arsitektur Pro sekarang.** Ditolak karena scope Pro belum final
  dan keputusan distribusi belum diambil. Yang dibutuhkan Lite hanya batas yang
  menjaga fondasinya.

## Konsekuensi

- Fitur Pro tidak boleh dikerjakan dengan menyunting handler, halaman, atau
  skema data Lite secara langsung.
- Perubahan pada kode bersama harus lolos seluruh test Lite, termasuk test
  ukuran file, i18n, dan kontrak API.
- Diperlukan test migrasi yang membuktikan Lite tidak menghapus data Pro.
- Lite dapat dirilis dan diuji tanpa menunggu fitur Pro.
- Jika Pro membutuhkan perubahan yang mengubah perilaku Lite, perubahan itu
  harus dicatat sebagai ADR baru sebelum dikerjakan.
