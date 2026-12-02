# Perapian CSS dan simetri komponen

Tanggal: 2026-11-30
Status: perubahan kode selesai, Delivery Gate akhir tetap FAIL

Catatan 2026-12-02: 36 langkah klik sudah dijalankan dan dicatat di
`docs/quality/click-through.md`. Status FAIL di bawah adalah catatan tanggal
dokumen ini; status gate terbaru ada di `docs/quality/final-gate.md`.

Berkas ini bukan fase baru. Ini mencatat pekerjaan perapian setelah Fase 7 dan
sebelum 36 langkah klik manual dijalankan. `docs/quality/final-gate.md` tetap
menjadi ringkasan gate dan tetap FAIL sampai uji manual punya bukti.

## Baseline

- Commit awal `f21b199`, working tree bersih.
- `static/app.css` berisi 1307 baris.
- Arah visual mengikat `DESIGN.md`: ENERGY 2 / RHYTHM 2 / MOTION 1.
- Pemilik memilih ruang lingkup "Rapikan + simetri aman" dan perataan kartu
  Cetak "sejajar atas".
- Urutan aksi voucher dan dua judul halaman Tentang sengaja tidak diubah.
- `docs/quality/click-through.md` masih berisi 36 langkah berstatus BELUM.

## Perubahan

### CSS

- Reset `box-sizing`, `margin`, dan `padding` kini mencakup `::before` dan
  `::after` supaya area sentuh tambahan tidak membawa margin bawaan.
- `.sr-only` tetap memakai `clip` sebagai fallback dan menambah
  `clip-path: inset(50%)`.
- `#locale-toggle` kini punya `flex: 0 0 auto` seperti `#theme-toggle`, sehingga
  kode `ID` dan `EN` tidak menyusut di topbar 360 px.
- Seleksi tema pada logo diseragamkan ke `:root[data-theme="light"]`.
- Selector berulang diringkas: `.card > .toolbar` dan `.card > .table-wrap`
  dihapus karena `.card > div` sudah mencakup keduanya. Prefiks `.modal` pada
  `modal-head h3`, `modal-card select`, dan `modal-foot .btn` dikurangi.
- Deklarasi mati dan usang dihapus: `-moz-appearance`,
  `-webkit-overflow-scrolling`, `.skeleton`, `.stat-box`, `.kv-pair`, fallback
  `--border-strong`, `width: auto` pada checkbox, dan `align-items` ganda pada
  `label.check`.
- `!important` pada `.only-mobile`, `.only-desktop`, dan `.router-pick` dihapus.
  Urutan kaskade sudah cukup. `!important` pada `@media print` dan
  `prefers-reduced-motion` sengaja dipertahankan.
- Transisi `0.15s` diseragamkan pada `.voucher-remove`.
- Aturan `select option` dicoba lebih dulu, tetapi popup native tetap digambar
  WebView dan tidak berubah. Aturan itu dihapus. Pemilih router kini memakai
  panel kustom `.router-menu` yang benar-benar memakai token tema.
- Hitungan toolbar memakai satu kelas `.toolbar-count` dengan ukuran, warna,
  dan `white-space` yang sama seperti gaya inline sebelumnya.
- Area sentuh `.data-copy` dan `.voucher-remove` diperluas sampai 44 px lewat
  pseudo-element. Ukuran tombol yang terlihat tidak diubah.
- Baris voucher massal memberi `min-width: 0` dan `overflow-wrap: anywhere`
  pada sel supaya kode panjang tidak memaksa gulir horizontal.
- Dua kartu formulir Cetak memakai `align-items: start` sesuai pilihan pemilik.
- Pemilih router tidak memakai gradien, `color-mix`, atau bayangan buatan.
  Ia memakai `var(--surface-2)`, `var(--radius-sm)`, dan tinggi 40 px di desktop
  serta 44 px di layar sentuh. Panel kustom memakai `var(--surface)`,
  `var(--shadow)`, dan penanda aksen untuk opsi aktif.
- Chip bahasa tetap satu tombol globe + kode aktif, tetapi lebarnya 52 px agar
  tidak sesak. `DESIGN.md` diperbarui untuk ukuran ini dan untuk panel router.
- Judul halaman di topbar memakai `var(--text)` supaya hierarkinya tegas.
- Item sidebar aktif memakai `var(--surface)` dengan garis kiri dan ikon
  `var(--accent-text)`. Radius item, grup, dan kartu kaki sidebar memakai token
  `--radius` dan `--radius-sm`.
- Navigasi bawah memakai teks `var(--text-muted)`, latar aktif
  `var(--surface-2)`, penanda atas `var(--accent-text)`, berat aktif 700, dan
  tinggi 62 px. State tekan memakai `var(--surface-active)`.
- Kartu Users dan Profiles pada lebar maksimal 520 px memakai header grid tiga
  kolom. Users menaruh checkbox, judul, dan status dalam satu baris. Profiles
  yang tidak punya checkbox menaruh judul penuh di baris pertama dan pill di
  baris kedua. Aturan lama `margin-left` pada pill dihapus.
- Pasangan label dan nilai pada `.data-meta` kini sejajar dua kolom di HP.
  Nilai rata kanan, label tetap rata kiri, keduanya memakai `overflow-wrap`
  yang sudah ada.
- Tombol aksi di dalam kartu memakai grid `auto-fit` dengan kolom minimal
  44 px, sehingga empat aksi Users tidak berhimpitan atau terpotong.
- Kartu induk "Temuan pada queue" tetap penuh, tetapi butirnya memakai
  `.finding-list` dengan kolom minimal 360 px dan satu kolom di bawah 640 px.
  Ini mencegah teks dan tombol meregang terlalu lebar di layar besar.
- Ringkasan antrean Cetak kini berada di kartu pratinjau, tepat di atas area
  voucher. Jarak bawahnya menggantikan `margin-top` area lama. Empty state
  antrean memakai `.state` selebar grid lewat `.print-area > .state`.
- Judul "Ambil dari pengguna" dan tombol "Muat pengguna" kini satu baris di
  kepala kartu: judul di kiri, tombol di kanan. Kolom profil memakai satu field
  penuh. Aturan `.print-source` dan `.print-source-action` yang lama dihapus.
- `.form-note` memakai flex row dengan ikon tetap di kiri dan teks di kanan.
  Baris teks yang panjang kini mulai di titik yang sama, tidak kembali ke bawah
  ikon. Perubahan ini juga dipakai catatan serupa di dialog.
- Bottom nav mobile sekarang Beranda, Voucher, Aktif, Pengguna, Lainnya. Log
  tidak lagi di bottom nav dan tetap tersedia di sheet "Semua menu".
- Pemilik memilih konten penuh di desktop. `.page { max-width: none; }` dipakai
  kembali pada `>= 860px` sehingga tidak ada ruang kosong di samping. Ukuran
  sidebar 264 px, topbar 56 px, dan padding `28px 32px 64px` sengaja dikembalikan
  seperti sebelum percobaan perapian desktop.
- Kelas baru hanya memakai nilai yang sudah ada: `.toolbar-count`,
  `.sheet-settings`, `.bulk-actions`, `.bulk-hint`, dan pasangan
  `.kv-label`/`.kv-value` pada `.data-meta`.

### JavaScript

- `cards.js`, `table.js`, dan `log.js` memakai `.toolbar-count` alih-alih gaya
  inline.
- `common.js` memformat waktu log dengan `waktuLengkap(l.date, l.time)`, sama
  seperti jam router pada Dashboard. Halaman Log dan ringkasan log Dashboard
  memakai satu fungsi yang sama.
- `navigation.js` memindahkan gaya sheet ke `.sheet-settings`.
- `users.js` memindahkan gaya aksi massal ke `.bulk-actions` dan `.bulk-hint`.
  Kelas tanpa aturan `.toolbar-filters-users` dihapus.
- `vouchers.js` memakai `.btn ghost sm`, bukan `.btn ghost small`, sehingga
  varian tombol sama dengan toolbar, cards, dan pager.
- Mode single pada `vouchers.js` tidak merender field Quantity yang nonaktif.
  Jumlah voucher ditetapkan 1 lewat `jumlahVoucher()`, dipakai baik pada label
  tombol maupun payload. Mode bulk tetap memakai input jumlah.
- `print.js` memindahkan `print-queue-info` ke kartu pratinjau, tepat di atas
  area cetak, dan memakai `emptyState` bila antrean kosong. Tombol "Muat
  pengguna" dipindah ke kepala kartu sumber, sejajar dengan judul. Urutan empat
  tombol aksi dan aturan `@media print` tidak diubah.
- `profiles.js` memberi kelas `.kv-label` dan `.kv-value` pada `dt` dan `dd`
  yang sudah ada. Struktur `dl` tidak diubah.
- `routers.js` menyimpan `<select id="router-picker">` sebagai kontrak data yang
  tersembunyi, lalu membangun panel `role="listbox"` dari `state.routers`.
  Pilihan panel memperbarui `select` dan memicu event `change` yang sama seperti
  kontrol native.
- `app.js` memasang perilaku panel sekali saat boot dan menyamakan ulang label
  serta panel setelah perubahan bahasa.
- `routes.js` memindahkan `active` ke sebelum `users` dan menandainya untuk
  bottom nav. `log` tetap di sidebar dan sheet, tetapi tidak di bottom nav.
- `components/navigation.js` menaruh Cetak, Host, dan IP Binding di bagian
  "Navigasi cepat" pada sheet mobile. Entri yang sama tidak diulang di grup.
- `dialog.js` menerima opsi `closeOnBackdrop`. Sheet "Semua menu" memakainya
  supaya klik tidak sengaja di luar kartu tidak menutup menu.
- `queues.js` memakai `makeCards` dan struktur `data-card` seperti Users dan
  Profiles. Tabel tujuh kolom diganti kartu dengan `data-meta`, `pill`, dan
  `rowActions`. Tombol muat ulang ganda dihapus karena toolbar kartu sudah
  memilikinya.
- Limit simple queue tidak lagi tampil sebagai `3M/3M` yang bisa dibaca sebagai
  KB/MB/GB. `format.js` mengubah laju RouterOS menjadi Kbps/Mbps/Gbps, dan
  `queues.js` menampilkannya sebagai "Turun ... / naik ..." di subjudul kartu,
  baris Limit, dan rincian. Nilai RouterOS asli tetap ada di atribut `title`.
- Rincian queue memakai `kvItem` di dalam `.kv`, bukan tabel ad hoc. Judul
  temuan memakai metadata `i18n` dari backend dengan fallback ke teks lama.
- `binding.js` memakai `makeCards` untuk Cookies. Tabel enam kolom diganti
  `data-card` dengan `data-sub` untuk host, `pill` untuk server, `data-meta`
  untuk MAC/server/TTL, dan satu tombol hapus per kartu. Aksi hapus semua
  tetap di page head.
- Daftar temuan memakai `card`, `emptyState`, dan `data-card` di dalam
  `.finding-list`. Kartu induk tetap penuh, sedangkan butir temuan memakai
  lebar terkendali. Severity ditunjukkan `pill`, dan setiap temuan punya satu
  tombol perbaikan.

### Backend

- `LogRow` kini punya field `date` di samping `time`, `topics`, dan `message`.
  Field lama tetap ada, jadi kontrak API tidak putus.
- `hotspot_log()` membaca `/system/clock/print` untuk mengambil tahun router.
  Waktu log RouterOS `nov/30 04:11:26` diubah menjadi `nov/30/2026` plus
  `04:11:26`, lalu `waktuLengkap()` menampilkan `30 Nov 2026 04:11:26`.
- Bila jam router gagal dibaca, tanggal log dibiarkan apa adanya. Bentuk lain
  (`2026-11-30`, `11/30/2026`, jam saja, atau `-`) tidak diubah.
- Log demo memakai `date` kosong karena hanya berisi jam.

### File yang tersentuh

- `AGENTS.md`
- `DESIGN.md`
- `README.md`
- `src/handlers/demo/logs.rs`
- `src/handlers/devices/log.rs`
- `static/index.html`
- `static/app.css`
- `static/js/app.js`
- `static/js/pages/common.js`
- `static/js/format.js`
- `static/js/format.test.js`
- `static/js/i18n/en.js`
- `static/js/i18n/id.js`
- `static/js/routes.js`
- `static/js/routes.test.js`
- `static/js/ui/dialog.js`
- `static/js/pages/binding.js`
- `static/js/routers.js`
- `static/js/pages/log.js`
- `static/js/pages/print.js`
- `static/js/pages/profiles.js`
- `static/js/pages/queues.js`
- `static/js/pages/users.js`
- `static/js/pages/vouchers.js`
- `static/js/ui/components/cards.js`
- `static/js/ui/components/navigation.js`
- `static/js/ui/components/table.js`

## Anti-slop dan kontras

Tidak ada warna, font, ikon, radius, bayangan, gradien, token, atau aset baru.
Tidak ada animasi loop, glassmorphism baru, atau urutan aksi yang diubah.
Pasangan warna yang tersentuh diuji dengan MCP anti-slop contrast checker:

| Pasangan | Rasio | Hasil |
| --- | --- | --- |
| `#A7B0BE` pada `#1F2937` | 6.71:1 | PASS |
| `#4B5563` pada `#FFFFFF` | 7.56:1 | PASS |
| `#A3ACBB` pada `#1F2937` | 6.41:1 | PASS |
| `#5F6875` pada `#FFFFFF` | 5.64:1 | PASS |
| `#F9FAFB` pada `#1F2937` | 14.05:1 | PASS |
| `#111827` pada `#FFFFFF` | 17.74:1 | PASS |
| `#FCA5A5` pada `#1F2937` | 7.73:1 | PASS |
| `#B91C1C` pada `#FFFFFF` | 6.47:1 | PASS |
| `#06281C` pada `#34D399` | 8.23:1 | PASS |
| `#022015` pada `#10B981` | 6.79:1 | PASS |
| `#F9FAFB` pada `#374151` | 9.86:1 | PASS |
| `#111827` pada `#F3F4F6` | 16.12:1 | PASS |
| `#F9FAFB` pada `#4B5563` | 7.23:1 | PASS |
| `#111827` pada `#E5E7EB` | 14.33:1 | PASS |
| `#A3ACBB` pada `#374151` | 4.50:1 | PASS |
| `#5F6875` pada `#F3F4F6` | 5.12:1 | PASS |
| `#A7B0BE` pada `#111827` | 8.11:1 | PASS |
| `#4B5563` pada `#F3F4F6` | 6.87:1 | PASS |
| `#A7B0BE` pada `#171F2E` | 7.55:1 | PASS |
| `#4B5563` pada `#F9FAFB` | 7.23:1 | PASS |
| `#4ADE80` pada `#1F2937` | 8.42:1 | PASS |
| `#046C4E` pada `#FFFFFF` | 6.44:1 | PASS |
| `#4ADE80` pada `#171F2E` | 9.48:1 | PASS |
| `#046C4E` pada `#F9FAFB` | 6.16:1 | PASS |
| `#F9FAFB` pada `#111827` | 16.98:1 | PASS |
| `#111827` pada `#F3F4F6` | 16.12:1 | PASS |
| `#A7B0BE` pada `#1F2937` | 6.71:1 | PASS |
| `#4B5563` pada `#FFFFFF` | 7.56:1 | PASS |

Semua pasangan lulus batas 4.5:1 untuk teks normal. Tata letak kartu Users,
Profiles, Queues, dan Cookies hanya mengubah struktur dan posisi, bukan warna, jadi
tidak ada pasangan warna baru yang diuji. Tidak ada klaim visual dari browser
karena lingkungan ini tidak punya browser, headless browser, atau `jsdom`.
Verifikasi yang dilakukan adalah pemeriksaan struktur DOM lewat stub, bukan
pemeriksaan visual atau klik manual.

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 111 unit lulus, 5 integrasi lulus, 0 gagal, 2 ignored |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 83 lulus, 0 gagal, termasuk `routes.test.js` dan `format.test.js` |
| `npm run check:assets` | PASS, semua modul JS produksi terdaftar di `js_modul!` |
| `npm run check:i18n` | PASS, 678 key `id` dan 678 key `en` sejajar, literal UI bersih |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris |
| `node --check` pada berkas JS yang tersentuh | PASS |
| `git diff --check` | PASS |
| Karakter non-ASCII pada baris baru | PASS, 0 karakter |
| `./scripts/build-android.sh` | PASS, JDK 17 otomatis, binary Rust dan APK debug dibangun ulang |
| `JAVA_HOME=$HOME/android-tools/jdk-17.0.20.1+1 ./gradlew assembleRelease` | PASS, APK release diperbarui |
| `curl` ke `/app.css` dan `/` pada `127.0.0.1:8788` | PASS, panel `.router-menu` dan `.router-trigger` sudah tersaji |
| Harap DOM stub untuk `pageQueues()` | PASS, 2 kartu queue, 2 temuan sebagai `data-card` di `.finding-list`, tanpa `warn-box`/`hint`/`table`, limit memakai Kbps/Mbps/Gbps dan nilai RouterOS di `title` |
| Harap DOM stub untuk `pageCookies()` | PASS, 2 kartu cookie, tanpa tabel, masing-masing 3 `kv-item` dan satu tombol hapus |
| Harap DOM stub untuk `pageVouchers('single')` | PASS, tidak ada `v-count`, tidak ada teks Quantity/Jumlah, 5 field, payload `count: 1` |
| Harap DOM stub navigasi mobile | PASS, bottom nav Beranda/Voucher/Aktif/Pengguna/Lainnya, sheet punya Cetak/Host/IP Binding tanpa duplikat, klik luar tidak menutup |
| `curl` + grep aturan `.form-note` | PASS, ikon dan teks sejajar memakai flex pada `127.0.0.1:8788` |
| Harap DOM stub untuk `pagePrint()` | PASS, empty state berkatalog, ringkasan di atas area cetak, tombol muat di kepala kartu, kolom/garis potong/hapus berfungsi |
| Harap DOM stub untuk `logLine()` | PASS, `nov/30/2026 04:11:26` tampil sebagai `30 Nov 2026 04:11:26`, jam saja tetap utuh |
| `curl` + `sha256sum` pada `/js/pages/queues.js`, `/js/pages/common.js`, dan `/app.css` | PASS, aset yang tersaji sama persis dengan berkas sumber |

`static/app.css` menjadi 1359 baris setelah seluruh perapian, termasuk panel
pilihan router kustom, `.finding-list`, `.print-area > .state`, kepala kartu
sumber Cetak, catatan `.form-note` yang sejajar, dan
`.page { max-width: none; }` pada desktop. Sejak commit
`a4e8f18`, perubahan menambah 127 baris dan menghapus 100 baris di `queues.js`,
menambah 36 baris di `format.js`, menambah 38 baris di `format.test.js`,
menambah 29 baris dan menghapus 9 baris di `binding.js`, menambah 10 baris dan
menghapus 8 baris di `vouchers.js`, menambah 11 baris dan menghapus 10 baris di
`print.js`, menambah 2 baris dan menghapus 1 baris di `common.js`, menambah 108
baris dan menghapus 5 baris di `log.rs`, menambah 5 baris di `demo/logs.rs`,
menambah 23 baris dan menghapus 8 baris di `app.css`, menambah 2 baris di
masing-masing `i18n/id.js` dan `i18n/en.js`, menambah 2 baris dan menghapus
2 baris di `routes.js`, menambah 5 baris di `routes.test.js`, menambah 14 baris
dan menghapus 1 baris di `components/navigation.js`, serta menambah 2 baris dan
menghapus 2 baris di `dialog.js`.
CSS dan JS disematkan saat kompilasi Rust, jadi binary dan APK sudah dibangun
ulang setelah perubahan.

## Delivery Gate

Gate struktural dan otomatis untuk perapian ini PASS. Gate akhir tetap FAIL.
Alasannya sama seperti di `docs/quality/final-gate.md`: 36 langkah di
`docs/quality/click-through.md` belum dijalankan dan belum diberi bukti.
Jangan menulis PASS untuk responsif, fokus keyboard, perilaku sheet, tema,
atau target sentuh di perangkat sebelum pemilik mengisi hasil klik manual.
Setelah itu, ulangi semua perintah di atas dan perbarui `final-gate.md`.
