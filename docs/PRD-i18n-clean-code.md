# PRD: fondasi ZhaaMon Lite, clean code, dan dua bahasa

Status: disetujui pemilik
Tanggal: 2026-11-30
Versi produk saat ini: 0.1.0

Dokumen ini mengikat ruang lingkup sebelum kode ditulis. Perubahan arsitektur yang tidak ada di sini harus dicatat sebagai revisi PRD terlebih dahulu. Arah visual ada di `DESIGN.md` dan mengikat semua pekerjaan frontend. Ringkasan status terkini dan aturan kerja untuk agen AI ada di `AGENTS.md`.

## 1. Masalah

ZhaaMon Lite akan dipakai sebagai fondasi sebelum versi Pro dibangun. Versi Pro nanti menambahkan billing, harga, dan PPPoE. Fondasi saat ini belum siap karena tiga hal.

Pertama, beberapa file Rust terlalu besar dan mencampur banyak domain. `src/handlers/devices.rs` berisi 2.750 baris untuk hosts, cookies, log, IP binding, limit bandwidth, auto-sync, queue monitor, dan IP pool. `src/handlers/system.rs` berisi 1.431 baris untuk scheduler, script, dan installer. `src/mikrotik/mod.rs` berisi 1.229 baris untuk transport, TLS, protokol kabel, error, client, dan status. `src/store/mod.rs` berisi 1.134 baris untuk model, validasi, repositori, dan I/O file. Logika bisnis masih berada di handler, bercampur dengan parsing request dan respons HTTP.

Kedua, frontend belum punya kontrak komponen yang konsisten. Sudah ada `static/js/ui/bits.js`, `dialog.js`, `field.js`, `table.js`, `cards.js`, `list.js`, dan `toast.js`, tetapi pencarian, pengurutan, dan pagination ditulis ulang di `table.js` dan `cards.js`. Pembuatan sidebar, bottom nav, dan sheet "Semua menu" berkumpul di `static/js/nav.js` bersama routing. Tombol aksi dibangun ulang di banyak halaman. Menambah halaman berarti menyalin kode UI, dan perubahan satu perilaku harus dilakukan di beberapa tempat.

Ketiga, belum ada sistem bahasa dan belum ada unit test frontend. Semua teks UI ada langsung di 33 file JavaScript dan `static/index.html`. Teks error, hint, dan sebagian payload JSON ada sebagai literal bahasa Indonesia di Rust. `<html lang="id">` ditulis tetap di `static/index.html:2`. Tidak ada katalog terjemahan, pemilih bahasa, atau runner test JavaScript.

## 2. Bukti kondisi saat ini

| Area | Data | Sumber |
| --- | --- | --- |
| Rust | 16 file, 11.259 baris | `src/**/*.rs` |
| File Rust terbesar | 2.750, 1.431, 1.229, 1.134, 1.086 baris | `devices.rs`, `system.rs`, `mikrotik/mod.rs`, `store/mod.rs`, `profiles.rs` |
| Frontend | 33 file JS, 3.887 baris, 244 baris HTML, 1.292 baris CSS | `static/` |
| String UI | 450 sampai 550 pesan bisa diekstraksi, termasuk duplikat seperti "Muat ulang" di enam file | `static/js/pages/`, `static/js/ui/` |
| Duplikasi UI | pagination dan pencarian ada di `table.js:19-153` dan `cards.js:16-104`, menu dibangun di `nav.js:20-126` | `static/js/` |
| Titik masuk teks UI | `h()` mengubah string menjadi `textContent`, tidak ada `innerHTML` di source | `static/js/dom.js:13-38` |
| Pola simpan preferensi | tema memakai inline script, atribut `<html>`, dan `localStorage['zhaamon-theme']` | `static/index.html:10-19`, `static/js/theme.js:12-27` |
| Token UI sudah ada | `--tap: 44px`, `--radius`, `--radius-sm`, varian `--primary`, `--danger` untuk dua tema | `static/app.css:20-115` |
| Breakpoint CSS | 21 aturan `@media`, dari 420 px sampai 1281 px | `static/app.css` |
| Kode error mesin | `not_found`, `validation`, `conflict`, `router_unavailable`, `router_timeout`, `internal` | `src/error.rs:112-122` |
| Kode error dipakai UI | tidak. frontend menyalin `error` dan `hint` apa adanya | `static/js/api.js:20-34` |
| Teks backend di payload | judul dan detail diagnosis queue, catatan setup, warning status router | `src/handlers/devices.rs:2034-2038`, `src/handlers/system.rs:1235-1247`, `src/mikrotik/mod.rs:704-717` |
| Aset JS di-embed | daftar eksplisit 33 modul di macro `js_modul!`; modul baru yang belum didaftarkan akan 404 di APK | `src/handlers/basic.rs:32-66` |
| Operasi RouterOS | `comm_read`, `comm`, `add`, `set`, `remove`, `count`, `transact_read`, `transact_write` | `src/mikrotik/mod.rs:469-556` |
| Helper session bertumpang tindih | `mt_with_client`, `mt_read_session`, `connect_by_id` langsung | `src/handlers/helpers.rs:126-226` |
| Tes Rust | hanya inline test di 12 file, tidak ada `tests/`, belum ada `lib.rs` | `src/**/*.rs` |
| Tes JavaScript | belum ada runner, belum ada `package.json` di root | hasil pemeriksaan repo |
| Tes sensitif teks | `error.rs:337` memeriksa awalan "gagal baca status", `error.rs:363` memeriksa "corrupt-1" | `src/error.rs` |
| Arah desain UI | `DESIGN.md` berasal dari UI berjalan, diputuskan pemilik dengan dial ENERGY 2 / RHYTHM 2 / MOTION 1 | `DESIGN.md`, `index.html`, `app.css` |
| MCP anti-slop | hanya contrast checker WCAG yang terpasang di sesi ini | `~/.config/opencode/opencode.json` |

## 3. Tujuan

1. Setiap file `.rs` maksimal 400 baris, termasuk tes, dan hanya berisi satu domain yang jelas.
2. Handler Rust tipis. Logika bisnis yang menyentuh lebih dari satu adapter berada di `src/services/` dan bisa diuji tanpa router fisik.
3. Frontend punya satu set komponen untuk tabel, tombol, navigasi, dialog, field, toast, dan keadaan halaman. Halaman hanya merakit komponen dan memetakan data.
4. Tidak ada duplikasi logika UI untuk pencarian, pengurutan, pagination, pembuatan tombol, atau pembangunan menu.
5. Tampilan dipakai di layar 360 px sampai desktop, dengan target sentuh 44 px, tanpa overflow horizontal, dan dengan dukungan keyboard.
6. Unit test wajib untuk logika baru. Setiap fungsi bercabang punya test untuk jalur normal dan jalur error atau tepi.
7. Aplikasi bisa dipakai penuh dalam bahasa Indonesia dan Inggris, di browser desktop dan WebView Android.
8. Pilihan bahasa tersimpan, mengubah `<html lang>`, dan langsung terpakai tanpa reload.
9. Semua teks UI tetap berada di katalog terjemahan. Teks backend yang ditampilkan ke pengguna memakai kode pesan, dengan fallback teks lama.
10. Perilaku hotspot, format data di disk, dan kontrak API lama tidak berubah.
11. Setiap fase lolos pemeriksaan di bagian 12, termasuk Delivery Gate anti-slop.

## 4. Yang tidak termasuk

- Perubahan logika RouterOS, skema voucher, atau aturan limit selain pemindahan file dan penambahan kode pesan.
- Fitur versi Pro: billing, harga, dan PPPoE. Yang dibuat sekarang hanya batas modul supaya fitur itu nanti masuk di tempat yang jelas.
- Redesain visual, palet baru, ikon baru, atau aset baru. Token warna dan radius yang sudah ada dipakai apa adanya.
- Bahasa ketiga. Katalog disusun supaya bahasa ketiga cukup menambah satu file.
- Terjemahan teks log RouterOS dari skrip `.rsc`. Teks itu dibaca di log perangkat, bukan di UI ZhaaMon, dan tetap bahasa Inggris.
- Perubahan format mesin: `tanggalHari()` tetap menghasilkan `YYYY-MM-DD`, header CSV tetap sesuai format yang sudah ada.

## 5. Keputusan desain

### 5.1 Terjemahan dipegang frontend

Katalog `id` dan `en` hidup di `static/js/i18n/`. Pergantian bahasa bisa langsung merender ulang halaman tanpa reload, biner Android tidak bertambah dependensi, dan backend sudah memiliki kode error yang bisa dipakai sebagai kunci. Backend tetap menghasilkan pesan Indonesia sebagai fallback untuk log dan klien lama. Satu teks hanya memiliki satu sumber terjemahan, di frontend.

### 5.2 Backend mengirim kode pesan, bukan terjemahan

Pesan error dan payload JSON mendapat objek `i18n` baru di samping field lama. Contoh:

```json
{
  "error": "jumlah voucher harus 1-40",
  "code": "validation",
  "hint": "Isi jumlah antara 1 sampai 40.",
  "i18n": { "key": "voucher.count_range", "params": { "min": 1, "max": 40 } }
}
```

Untuk payload sukses:

```json
{
  "title": "FastTrack aktif di firewall",
  "detail": "2 aturan fasttrack-connection aktif.",
  "i18n": { "key": "queue.fasttrack", "params": { "count": 2 } }
}
```

Frontend membaca `i18n.key` bila ada, lalu jatuh ke teks lama bila tidak. Field lama tidak dihapus, sehingga APK lama tetap bekerja. Backend tidak mengirim dua bahasa sekaligus dan tidak membaca `Accept-Language`.

Kode yang sudah ada dipakai ulang. Kode baru: `queue.fasttrack`, `queue.placeholder_target`, `queue.profile_conflict`, `queue.quota_exhausted`, `setup.ntp_unsynced`, `setup.expiry_missing`, `binding.multiple_queues`, `voucher.partial`, dan `status.warning.primary`.

### 5.3 Bahasa awal dan penyimpanan

Bahasa awal diambil dari `navigator.language`. Awalan `id` memilih Indonesia, selain itu memilih Inggris. `localStorage['zhaamon-locale']` mengalahkan deteksi otomatis. Inline script di `static/index.html` menetapkan `lang` dan `data-locale` sebelum halaman digambar, mengikuti pola tema. `static/js/locale.js` dipakai saat runtime untuk mengganti bahasa dan merender ulang rute aktif. WebView Android sudah mengaktifkan `domStorageEnabled`, jadi penyimpanan ini persisten.

### 5.4 Pemilih bahasa

Kontrol ada di topbar dan sheet "Semua menu". Kontrol memakai `<button type="button">` dengan `aria-label` dari katalog, bisa Tab dan Enter, dan memakai `--tap` untuk tinggi minimal 44 px. Tidak ada warna, radius, atau bayangan baru. Detail bentuk, ikon globe yang sudah ada, dan pemeriksaan kepadatan 360 px ada di `DESIGN.md` bagian 7. Tiga pertanyaan pembuka di `DESIGN.md` bagian 11 perlu dijawab sebelum fase 3.

### 5.5 Batas ukuran file Rust

Batas 400 baris per file `.rs`, termasuk blok tes. File dipecah menurut domain, bukan menurut urutan baris. Blok tes dipindah ke `tests.rs` di direktori modul bila membuat file induk melewati batas. Modul dipecah hanya bila ada domain berbeda atau file melewati batas, supaya tidak menjadi atomisasi tanpa alasan.

### 5.6 Pustaka sebelum binary

`src/lib.rs` diekspos agar handler tidak mengimpor `AppState`, `connect_by_id`, `with_retry`, dan `RequestDeadline` dari root binary, serta agar tes integrasi bisa mengimpor aplikasi. `src/main.rs` hanya membaca konfigurasi, membangun state, memasang layer, lalu menjalankan server.

### 5.7 Satu komponen per keputusan UI

Aturan frontend:

- Halaman tidak membuat `<button>`, pencarian, pagination, dialog, toast, atau field sendiri. Semua lewat `static/js/ui/components/`.
- Navigasi dibangun sekali dari registry rute. Sidebar, bottom nav, sheet mobile, dan judul halaman berasal dari registry yang sama.
- Keadaan kosong, memuat, dan error menjadi bagian dari komponen koleksi, bukan ditulis ulang per halaman.
- Logika yang bisa diuji dipisah dari pembuatan DOM ke `static/js/ui/logic/`.
- Bila dua halaman melakukan hal yang sama, kode dipindah ke komponen atau modul logika, bukan disalin.
- Komentar dekoratif seperti banner garis berulang dan komentar yang mengulang kode dihapus saat file disentuh. Komentar protokol, TLS, dan keamanan dipertahankan.

Alasannya, versi Pro akan menambah banyak halaman. Biaya per halaman baru harus tetap rendah dan perilaku dasar harus sama.

### 5.8 Layer service untuk logika bisnis

Rust mendapat `src/services/`. Aturan pemindahan:

- Handler hanya membaca parameter, memanggil service, dan menerjemahkan hasil ke status HTTP atau JSON.
- Service dipakai bila logika menyentuh lebih dari satu adapter, seperti `store` dan `mikrotik`, atau bila ada aturan bisnis yang layak diuji terpisah.
- Service tidak mengimpor tipe Axum. Service mengembalikan tipe domain atau `AppError`.
- Operasi RouterOS dari service memakai trait `RouterOps` sehingga test bisa memakai fake tanpa jaringan.

Ini bukan lapisan penerusan. Tiap service harus punya alasan satu baris sesuai R-31. Daftar alasan ada di bagian 8.

### 5.9 Strategi unit test

- Rust: `#[cfg(test)]` untuk unit, `tests/` untuk integrasi lewat `lib.rs`.
- JavaScript: `node:test` dan `node:assert` bawaan Node. `package.json` baru di root berisi `"type": "module"` dan script `test`, `check:i18n`, `check:size`, `check:assets`. Tidak ada dependency runtime baru.
- Test JavaScript menargetkan modul logika murni: katalog dan interpolasi, pagination, sorting, formatter, validasi field, dan status koleksi.
- Pembuktian DOM tetap lewat daftar klik manual per rute di `docs/quality/click-through.md`. Bila ternyata diperlukan assertion DOM otomatis, `jsdom` ditambahkan sebagai devDependency, bukan runtime.
- Target dinyatakan sebagai perilaku, bukan persentase coverage yang belum diukur.

### 5.10 Responsive sebagai kontrak

Token spacing, radius, dan `--tap` sudah ada di `static/app.css:20-115` dan dipakai apa adanya. State layout dan daftar breakpoints ada di `DESIGN.md` bagian 5. 21 aturan `@media` yang tersebar didokumentasikan dalam satu tabel breakpoints sebelum diubah, lalu disatukan hanya bila perilakunya identik. Matriks pemeriksaan: 360, 390, 420, 520, 640, 720, 860, 1024, dan 1440 px. Kriteria: tidak ada overflow horizontal, teks tidak keluar dari kontainer, tombol minimal 44 px, layout benar pada zoom 200 persen, dan kedua tema tetap berfungsi.

### 5.11 Aset JS harus sinkron dengan server

`src/handlers/basic.rs:32-66` memuat daftar eksplisit modul JS lewat `include_str!`. Setiap file baru di `static/js/` wajib didaftarkan di `js_modul!`. Bila tidak, modul itu 404 di APK walaupun lolos di browser develop. Dibuat `scripts/check-embedded-js.sh` yang membandingkan daftar file `static/js/**/*.js` dengan daftar di `basic.rs` dan gagal bila ada selisih. Script ini hanya membaca, tidak menulis source.

## 6. Struktur target Rust

```
src/
  lib.rs
  main.rs              baca argumen, jalankan server
  config.rs            konstanta timeout, CLI, RequestDeadline
  state.rs             AppState
  routes.rs            tabel rute Axum
  middleware.rs        local_request, deadline
  retry.rs             with_retry, connect_by_id
  error/
    mod.rs model.rs http.rs convert.rs extractor.rs
  services/
    mod.rs routers.rs profiles.rs vouchers.rs bindings.rs
    limit_sync.rs setup.rs ntp.rs
  handlers/
    basic.rs helpers.rs routers.rs
    profiles/
      mod.rs profile.rs expiry_template.rs vouchers.rs
    users.rs
    devices/
      mod.rs hosts.rs cookies.rs log.rs pools.rs
      bindings/{mod.rs,rules.rs,handlers.rs,mutate.rs}
      limit_sync.rs queue_monitor.rs
    system/
      mod.rs scheduler.rs scripts.rs templates.rs
      setup/{mod.rs,status.rs,install.rs,demo.rs}
    ntp.rs
    demo/mod.rs
  mikrotik/
    mod.rs stream.rs codec.rs error.rs client.rs status.rs record.rs
  store/
    mod.rs model.rs error.rs router_repo.rs profile_meta_repo.rs
    files.rs validation.rs atomic.rs
tests/
  api_contract.rs
```

Struktur ini indikatif. Nama final mengikuti domain yang ditemukan saat pemecahan dan tetap tunduk pada batas 400 baris.

## 7. Struktur dan kontrak komponen frontend

```
static/js/
  i18n/{index.js,id.js,en.js}
  locale.js                bootstrap runtime, pemilih bahasa, render ulang rute
  ui/
    components/
      button.js            button, iconButton, linkButton
      navigation.js        sidebar, bottom nav, sheet mobile
      collection.js        pemilik state search, sort, page, status
      table.js             renderer tabel dari state collection
      cards.js             renderer kartu dari state collection
      dialog.js            showModal, confirmDialog, openForm
      field.js             model field, validasi tampilan
      toast.js             toast dan wrapper async
      page.js              pageHead, statCard, kvItem, stateBlock
    logic/
      collection-logic.js  filter, sort, page murni
      field-logic.js       validasi murni
      i18n-logic.js        interpolasi dan plural murni
  routes.js                registry satu-satunya untuk menu dan halaman
```

Kontrak komponen yang harus dipenuhi:

| Komponen | Fungsi ekspor | Perilaku wajib |
| --- | --- | --- |
| `button.js` | `button(opts)`, `iconButton(opts)`, `linkButton(opts)` | Menghasilkan `<button type="button">` atau `<a href>` nyata. Varian `primary`, `ghost`, `danger`, `icon`. `disabled` memakai atribut native. `ariaLabel` wajib untuk icon-only. Tidak ada tombol tanpa aksi. |
| `navigation.js` | `buildNavigation(routes, mounts)`, `openMenuSheet()` | Sidebar, bottom nav, sheet, dan `aria-current` berasal dari satu array rute. Tidak boleh ada daftar menu kedua. Grup satu item tampil sebagai item biasa, mengikuti perilaku `nav.js:23-47`. |
| `collection.js` | `makeCollection(opts)` | State: `rows`, `query`, `sortKey`, `sortDir`, `page`, `perPage`, `status`. Status: `idle`, `loading`, `error`, `empty`, `ready`. API: `setLoading()`, `setRows()`, `setError()`, `setQuery()`, `setSort()`, `setPage()`, `getState()`. Paginasi diterapkan setelah sort. `setRows()` mengembalikan halaman ke pertama. |
| `table.js` | `renderTable(view, columns)` | Hanya menggambar header, baris, dan pager dari `view`. Tidak menyimpan state pagination sendiri. Header sortable tetap punya `aria-sort`, `tabindex`, dan respons Enter atau Space seperti `table.js:86-99`. |
| `cards.js` | `renderCards(view, renderCard)` | Sama seperti tabel, tapi bentuk kartu untuk layar sempit. Tidak boleh punya pagination terpisah. |
| `dialog.js` | `showModal`, `confirmDialog`, `confirmDo`, `openInfo`, `openForm` | Dialog tertutup dengan Escape, fokus masuk ke dialog, tombol tutup punya nama aksesibel. Error form memakai `role="alert"`. |
| `field.js` | `field(model)`, `FormGrid` | Label terhubung ke input, placeholder bukan pengganti label, hint dan error sebagai teks, bukan warna saja. Validasi ada di `field-logic.js`. |
| `toast.js` | `toast`, `act` | Pesan dari katalog atau dari kode error backend. Fallback ke teks mentah bila kode tidak dikenal. |
| `page.js` | `pageHead`, `statCard`, `kvItem`, `stateBlock` | Keadaan kosong, memuat, dan error punya satu tampilan. `bits.js` menjadi re-export selama migrasi, lalu dihapus. |

Selama migrasi, modul lama boleh menjadi re-export ke modul baru supaya tidak ada perubahan besar sekaligus. Re-export dihapus di akhir fase 4.

Katalog memakai pola key `domain.layar.elemen`, contoh `nav.dashboard`, `vouchers.form.count`, `queue.fasttrack.title`. Interpolasi memakai `{nama}`. Plural memakai dua key, `key.one` dan `key.other`, dipilih `tCount(key, n)`. `t()` mengembalikan string polos yang masuk lewat `textContent`, jadi tidak ada HTML dari terjemahan. Urutan fallback: locale aktif, Indonesia, lalu key itu sendiri. `check:i18n` harus membuat fallback ini tidak pernah terpakai di kondisi normal.

## 8. Kontrak dan tanggung jawab service Rust

Trait yang dipakai service, mengikuti tanda tangan `mikrotik::Client` yang ada:

```rust
pub trait RouterOps {
    async fn read(&mut self, path: &str, params: &[(&str, &str)]) -> Result<Vec<Record>, MtError>;
    async fn write(&mut self, path: &str, params: &[(&str, &str)]) -> Result<(), MtError>;
    async fn add(&mut self, path: &str, params: &[(&str, &str)]) -> Result<String, MtError>;
    async fn set(&mut self, path: &str, id: &str, params: &[(&str, &str)]) -> Result<(), MtError>;
    async fn remove(&mut self, path: &str, id: &str) -> Result<(), MtError>;
    async fn count(&mut self, path: &str) -> Result<u64, MtError>;
}
```

`read` membungkus `comm_read`, `write` membungkus `comm`. `transact_read` dan `transact_write` tetap dipakai untuk skrip dan log yang memerlukan kalimat mentah. Implementasi nyata untuk `Client` ada di `mikrotik`, implementasi `FakeRouter` ada di modul test. `FakeRouter` mencatat urutan panggilan dan mengembalikan `Record` dari peta yang disiapkan test.

| Service | Alasan satu baris | Test minimum |
| --- | --- | --- |
| `routers.rs` | Menyatukan pemilihan router, status cache 5 detik, dan invalidasi cache | cache TTL, id tidak ada, deteksi versi 6 dan 7 |
| `profiles.rs` | Menggabungkan profil RouterOS dengan metadata lokal dan template expired | metadata kosong, template v6, template v7 |
| `vouchers.rs` | Mengatur pembuatan batch, batas jumlah, dan laporan kegagalan sebagian | jumlah di luar rentang, berhenti di tengah, kode belum terkonfirmasi |
| `bindings.rs` | Menjaga aturan MAC, target IP, dan tag queue agar konsisten | MAC invalid, queue ganda, target placeholder |
| `limit_sync.rs` | Menentukan versi skrip dan langkah pemasangan ulang auto-sync | idempoten, beda versi, script v6 |
| `setup.rs` | Menjalankan langkah pemasangan ZhaaMon dari tabel, bukan cabang berulang | urutan langkah, NTP belum sinkron, catatan kosong |
| `ntp.rs` | Memilih jalur SNTP v6 atau v7 dan memvalidasi alamat server | alamat invalid, field khusus v6, field v7 |

Aturan handler: boleh ada validasi bentuk request, lalu satu panggilan service, lalu pemetaan `AppResult` ke respons. Percabangan aturan bisnis di handler menjadi tanda service belum dipindah.

`mt_with_client`, `mt_read_session`, dan `connect_by_id` yang tumpang tindih disatukan menjadi satu jalur: service menerima koneksi dari helper, retry hanya untuk operasi baca, tulis tanpa retry seperti perilaku saat ini.

## 9. Rencana dan kriteria per fase

| Fase | Isi | Kriteria selesai | Bukti yang disimpan |
| --- | --- | --- | --- |
| 0 | PRD ini dan konfirmasi keputusan | Dokumen disetujui | `docs/PRD-i18n-clean-code.md` |
| 1 | `lib.rs`, pecah `main.rs` dan `error.rs`, `package.json`, runner test, tiga script check | `cargo test`, `cargo fmt --check`, `npm test`, `check:i18n`, dan `check:assets` lolos. `check:size` mencatat baseline FAIL untuk file besar dan baru lolos di fase 2 | `docs/quality/phase-1.md` berisi baseline clippy dan daftar file besar |
| 2 | Pecah `devices.rs`, `system.rs`, `profiles.rs`, `mikrotik/mod.rs`, `store/mod.rs`, pindah logika ke service dengan `RouterOps` | Tes lama hijau, service punya test fake, tidak ada file di atas 400 baris, clippy tanpa warning baru | `docs/quality/phase-2.md` |
| 3 | Konsolidasi komponen frontend dan logika DOM-free, navigasi dari satu registry | Test logika UI lolos, tidak ada pagination atau tombol duplikat, matriks responsive lolos | `docs/quality/phase-3.md` dan screenshot sebelum sesudah |
| 4 | Katalog i18n, bootstrap `lang`, pemilih bahasa, formatter, kode `i18n` di API | `check:i18n` lolos, keyboard dan dua tema teruji, kontrak API teruji | `docs/quality/phase-4.md` |
| 5 | Migrasi string dalam empat batch layar | Tiap batch lolos cek literal tersisa dan daftar klik manual | `docs/quality/click-through.md` |
| 6 | Lengkapi kode pesan backend dan string Kotlin | Kontrak API teruji, `./gradlew assembleRelease` lolos | `docs/quality/phase-6.md` |
| 7 | Perbarui README dan Delivery Gate akhir | Dokumen sesuai perilaku, gate PASS semua blok | `docs/quality/final-gate.md` |

Batch fase 5:

1. shell, navigasi, halaman tentang, router,
2. profil, voucher, cetak,
3. pengguna, host, IP binding, queue, log aktif,
4. NTP, jadwal, script, setup ZhaaMon, dashboard.

## 10. Rencana test

### 10.1 Rust

- Unit test tetap dekat modul untuk aturan murni: versi RouterOS, parser `ZHAAEXP`, tag queue, codec panjang, validasi store.
- Test service memakai `FakeRouter`. Tidak ada test yang membuka koneksi kecuali yang sudah ber-tag `#[ignore]`.
- Test integrasi di `tests/api_contract.rs` memakai `tower::ServiceExt::oneshot` untuk mengecek status, body JSON, field `i18n`, dan fallback teks lama. `tower` dengan fitur `util` ditambahkan sebagai dev-dependency.
- Test lama yang memeriksa substring Indonesia dipertahankan sampai fase 6, lalu diubah memeriksa kode bila kode tersedia. Alasan perubahan dicatat di `docs/quality/phase-6.md`.

### 10.2 JavaScript

| File test | Kasus |
| --- | --- |
| `i18n/index.test.js` | key tidak ada jatuh ke Indonesia lalu ke key, interpolasi `{nama}`, `tCount` untuk `id` dan `en`, placeholder tidak terisi |
| `i18n/catalog.test.js` | key `id` dan `en` sama, placeholder sama, tidak ada key ganda |
| `ui/logic/collection-logic.test.js` | sort naik turun, filter, halaman terakhir menyusut setelah data berkurang, `perPage = 0`, data kosong |
| `ui/logic/field-logic.test.js` | wajib isi, rentang angka, alamat IP, MAC, tautan label ke input |
| `format.test.js` | rupiah IDR pada dua locale, tanggal bulan Indonesia dan Inggris, `tanggalHari()` tetap `YYYY-MM-DD` |
| `api.test.js` | `errText` memakai `i18n.key`, fallback ke `error`, fallback ke teks generik |
| `locale.test.js` | deteksi `id-ID`, `en-US`, dan bahasa lain, prioritas localStorage |

`npm test` menjalankan semua file `*.test.js` di bawah `static/js/` dengan `node --test`.

### 10.3 Script pemeriksa

| Script | Kegagalan yang dideteksi |
| --- | --- |
| `scripts/check-rust-size.sh` | file `.rs` di atas 400 baris. Output mencantumkan path dan jumlah baris, exit 1 |
| `scripts/check-i18n.mjs` | key tidak sejajar, placeholder berbeda, literal UI panjang yang masih tertulis di luar katalog. Daftar pengecualian teknis ada di `scripts/allow-duplicates.json` |
| `scripts/check-embedded-js.sh` | file JS yang belum terdaftar di `js_modul!`, atau entri `js_modul!` yang	filenya sudah tidak ada |

Semua script hanya membaca. Tidak ada script yang menulis atau menambal source, sesuai R-33.

## 11. Kaitan dengan versi Pro

Yang dimaksud service di sini adalah modul `src/services/` untuk aturan bisnis ZhaaMon, bukan proses terpisah atau layanan Kubernetes.

- Halaman billing dan PPPoE nanti masuk sebagai modul halaman baru yang mendaftar ke `routes.js`, bukan dengan menyunting `nav.js`.
- Aturan harga dan tagihan nanti masuk sebagai service baru yang memakai kontrak yang sudah ada, bukan cabang baru di handler.
- Profil dan binding tetap berada di domain masing-masing, supaya variasi PPPoE tidak mengubah format voucher Lite.
- Kontrak komponen frontend dipakai ulang oleh halaman Pro tanpa menyalin tabel atau pager.

Tidak ada abstraksi umum yang dibuat spekulatif sekarang. Setiap batas baru harus punya kegunaan satu baris.

## 12. Kriteria selesai global

Perintah yang dijalankan setiap fase:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets
./scripts/check-rust-size.sh
./scripts/check-embedded-js.sh
npm test
npm run check:i18n
```

Catatan clippy: baseline belum diukur. Fase 1 mencatat jumlah warning yang sudah ada. Kode baru tidak menambah warning.

Kriteria lain:

- Tidak ada file `.rs` di atas 400 baris.
- Setiap service baru punya test dengan `FakeRouter`.
- Tidak ada halaman yang membangun tombol, pencarian, pagination, dialog, toast, atau menu sendiri.
- Tidak ada string UI tetap di luar katalog, kecuali yang ada di `allow-duplicates.json`.
- Katalog `id` dan `en` memiliki key dan placeholder yang sama.
- `<html lang>` berubah saat bahasa diganti dan tetap benar setelah reload.
- Semua 17 rute dirender ulang tanpa reload saat bahasa diganti.
- Matriks responsive di bagian 5.10 lolos tanpa overflow horizontal.
- Semua kontrol bisa dipakai keyboard, punya nama aksesibel, dan target sentuh 44 px.
- Keadaan kosong, memuat, dan error tetap ada di setiap layar data.
- Field `i18n` baru bersifat tambahan. Klien lama tetap menerima `error`, `hint`, `title`, dan `detail` seperti sebelumnya.
- Delivery Gate anti-slop dijalankan per fase sebagai PASS atau FAIL dengan bukti. Pasangan warna baru diuji dengan MCP contrast checker. Tidak ada em dash di teks baru, tidak ada aset baru tanpa konfirmasi, dan tidak ada kontrol yang tidak berfungsi.
- Implementasi frontend mengikuti `DESIGN.md`. Dial dinyatakan eksplisit dan konsisten di semua layar. Tidak ada token warna, radius, atau ikon baru sebelum `DESIGN.md` direvisi.

## 13. Risiko dan penanganan

| Risiko | Penanganan |
| --- | --- |
| Refactor besar merusak perilaku | Satu domain per commit, tes sebelum dan sesudah, tanpa perubahan logika di commit pemecahan |
| Service layer jadi tempat menumpuk logika | Tiap service satu tanggung jawab dan punya test. Service di atas 400 baris dipecah lagi |
| `RouterOps` terlalu luas | Hanya enam operasi yang benar-benar dipakai. Ditambah bila ada kebutuhan nyata |
| Konsolidasi UI mengubah tampilan | Komponen baru memakai DOM dan kelas CSS yang sudah ada, dibandingkan dengan screenshot sebelum sesudah |
| Modul JS baru 404 di APK | `check-embedded-js.sh` dijalankan di setiap fase yang menambah file JS |
| Test JS tanpa DOM tidak menangkap kesalahan render | Daftar klik manual per rute dicatat. `jsdom` dipertimbangkan hanya bila diperlukan |
| Async selesai setelah bahasa diganti | Jalur `_cleanup` di `nav.js:166-169` saat ini tidak pernah dipakai. Diperbaiki, lalu rute aktif dirender ulang saat bahasa berubah |
| Tes teks Indonesia ikut berubah | Di fase 6, assertion diubah ke kode bila kode tersedia, alasannya dicatat |
| String dinamis terlewat | `check:i18n`, tinjau per batch, daftar klik manual |
| Kode pesan backend belum lengkap | Fallback ke teks lama, klien dan server lama tetap kompatibel |
| Ukuran biner naik | Tidak menambah crate Rust. Katalog masuk sebagai aset JS yang sudah di-embed |

## 14. Keputusan yang perlu dikonfirmasi

| Nomor | Keputusan | Rekomendasi |
| --- | --- | --- |
| 1 | String native Kotlin ikut atau tidak | Ikut di fase 6. Splash, dialog keluar, dan pesan simpan di `MainActivity.kt` masih Indonesia |
| 2 | Tempat pemilih bahasa | Topbar dan sheet "Semua menu", mengikuti tombol tema |
| 3 | Bahasa awal bila browser bukan `id` dan bukan `en` | Inggris |
| 4 | Batas 400 baris per file Rust | Disetujui apa adanya |
| 5 | `DESIGN.md` | Tertutup. Arah berasal dari UI berjalan, dial ENERGY 2 / RHYTHM 2 / MOTION 1, pemilih bahasa dan palet disetujui pemilik |
| 6 | Runner test JavaScript | `node:test` bawaan Node, tanpa dependency baru |
| 7 | Bentuk field `i18n` di JSON | Objek `{key, params}` di samping field lama, bukan mengganti `code` |
| 8 | Trait `RouterOps` | Enam operasi sesuai tanda tangan `Client` saat ini |

## 15. Lampiran A: alasan pemecahan file terbesar

| File saat ini | Baris | Domain yang dipisah |
| --- | ---: | --- |
| `handlers/devices.rs` | 2.750 | hosts, cookies, log, aturan binding, handler binding, limit per binding, auto-sync, queue monitor, pool |
| `handlers/system.rs` | 1.431 | scheduler, script, template, status setup, installer, demo setup |
| `handlers/profiles.rs` | 1.086 | CRUD profil, template `on-login`, pembuatan voucher |
| `mikrotik/mod.rs` | 1.229 | transport dan TLS, codec panjang, error, verbs client, status router |
| `store/mod.rs` | 1.134 | model, error, repositori router, repositori metadata profil, I/O file, validasi |
| `main.rs` | 553 | konfigurasi, state, tabel rute, middleware, retry, tests |
| `error.rs` | 374 | model error, konversi HTTP, konversi dari error lain, extractor JSON |

## 16. Lampiran B: urutan penghapusan duplikasi frontend

| Duplikasi saat ini | Lokasi | Tujuan |
| --- | --- | --- |
| Opsi baris per halaman 25/50/100/Semua | `table.js:19`, `cards.js:28-46` | Satu konfigurasi di `collection.js` |
| PagerPrev, pagerNext, info halaman | `table.js:32-49`, `cards.js:72-104` | Satu implementasi di `collection.js`, renderer hanya menggambar |
| `localeCompare(..., 'id')` | `table.js:75`, `cards.js:69` | Satu fungsi sort di `collection-logic.js` dengan locale aktif |
| Tombol "Muat ulang" | `list.js:24`, `cards.js:48`, `routers.js:23`, `ntp-client.js:27`, `queues.js:169`, `log.js:15` | `button.js` plus satu label katalog |
| Menu sidebar, bottom nav, sheet | `nav.js:20-126` | `navigation.js` dari satu `routes` array |
| Keadaan kosong dan error | `table.js:119-125`, `cards.js:135-165`, `list.js:46-50` | `stateBlock` di `page.js` dipakai koleksi |
| Label "Halaman sebelumnya" dan "Halaman selanjutnya" | `table.js:35-46`, `cards.js:97-100` | Dua key katalog yang sama dipakai ulang |
