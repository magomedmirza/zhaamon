# Daftar klik manual Fase 5

Tanggal daftar: 2026-11-30
Tanggal pelaksanaan: 2026-12-02

Dokumen ini berisi 36 langkah klik yang sudah dijalankan pada 2026-12-02 di
Chromium headless untuk locale Indonesia dan Inggris. Hasilnya 36 PASS dan 0
FAIL per locale. Bukti ringkas tiap langkah dicatat di bawah. Batas lingkungan
yang tidak bisa digantikan oleh browser headless dicatat jujur di bagian akhir.

## Cara menjalankan

1. Jalankan server dari root repo dengan `cargo run`.
2. Buka `http://127.0.0.1:8788/` di desktop dan di perangkat 360 px.
3. Ulangi setiap langkah dalam bahasa Indonesia dan bahasa Inggris.
4. Perhatikan teks yang masih Bahasa Indonesia saat locale Inggris aktif. Itu gagal bila tidak sengaja dibiarkan oleh converter.
5. Jangan mengubah data router sungguhan saat menguji aksi tulis.

## Pelaksanaan 2026-12-02

- Peramban: Chromium headless 157.0.8103.50, digerakkan `puppeteer-core`.
- Dua server demo terisolasi: port 8799 untuk locale `id` dan 8798 untuk locale
  `en`. Keduanya memakai `ZHAAMON_DATA_DIR` terpisah dan router demo in-memory
  ROS6/ROS7, jadi tidak ada data pengguna sungguhan yang tersentuh.
- Data direktori dibersihkan dan server di-restart sebelum suite penuh. Aksi
  tulis (router, profil, voucher, pengguna, binding, cookie, jadwal, script,
  setup) dijalankan berurutan pada state demo yang bersih.
- Ukuran viewport: 1440x900 untuk langkah desktop, 768 px dan 360 px untuk
  langkah responsif. Langkah 32 memeriksa 17 rute x 3 lebar = 51 kombinasi.
- Langkah 35 memakai emulasi media `forced-colors`; pembaca layar nyata tidak
  tersedia di lingkungan ini.
- Langkah 13, 16, 18, 19, 21, 22, 23, 24, 27, 28, 29, dan 31 memakai toast
  sebagai bukti aksi tulis. Clipboard hanya diperiksa lewat toast "Disalin."
  atau "Copied."; isi papan klip fisik tidak dibaca.
- Langkah 31 benar-benar menekan "Pasang" dan memeriksa laporan pemasangan
  serta status "ZhaaMon siap" setelahnya pada demo.

## Persiapan

| No | Langkah | Yang diamati |
| ---: | --- | --- |
| 1 | Buka halaman pertama kali dengan penyimpanan lokal kosong | `lang` mengikuti `navigator.language`, tombol bahasa menampilkan `ID` atau `EN` |
| 2 | Klik tombol bahasa di topbar | Label berubah, halaman langsung terender ulang tanpa reload |
| 3 | Muat ulang halaman | Bahasa pilihan tetap sama |
| 4 | Buka sheet Semua menu | Dua tombol bahasa memiliki `aria-pressed` yang benar |
| 5 | Klik tombol bahasa di sheet | Sheet tertutup dan seluruh teks berubah |
| 6 | Tekan Escape saat sheet terbuka | Sheet tertutup, fokus kembali wajar |
| 7 | Tab ke tombol bahasa lalu tekan Enter | Bahasa berganti tanpa mouse |
| 8 | Ganti tema terang dan gelap | Tombol bahasa dan sheet tetap terbaca; logo header memakai varian yang sesuai |

## Shell dan navigasi

| No | Rute | Klik yang diuji |
| ---: | --- | --- |
| 9 | Semua | Buka sidebar, lalu bottom nav, lalu sheet. Nama menu memakai bahasa aktif |
| 10 | Semua | Periksa grup menu. Judul grup memakai bahasa aktif |
| 11 | Semua | Periksa judul halaman di topbar sesuai bahasa aktif |
| 12 | Kelola Router | Klik tombol tambah router. Dialog, label field, dan tombol memakai bahasa aktif |
| 13 | Kelola Router | Simpan router uji, lalu hapus. Toast memakai bahasa aktif |
| 14 | Tentang | Buka halaman tentang. Deskripsi, kartu, tautan, dan logo memakai bahasa serta tema aktif |
| 15 | Semua | Periksa tidak ada em dash atau en dash pada teks baru |

## Batch 2

| No | Rute | Klik yang diuji |
| ---: | --- | --- |
| 16 | Profil Pengguna | Tambah profil, ubah profil, hapus profil. Toast dan konfirmasi memakai bahasa aktif |
| 17 | Profil Pengguna | Buka field limit. Label, hint, dan placeholder memakai bahasa aktif |
| 18 | Buat Voucher | Isi jumlah, pilih sandi, lalu buat voucher. Pesan sebagian gagal memakai bahasa aktif |
| 19 | Buat Voucher Massal | Coba jumlah di bawah minimum dan di atas maksimum. Pesan validasi memakai bahasa aktif |
| 20 | Cetak Voucher | Siapkan cetak, salin kode, salin semua. Label dan toast memakai bahasa aktif |

## Batch 3

| No | Rute | Klik yang diuji |
| ---: | --- | --- |
| 21 | Pengguna | Cari, urutkan, halaman berikutnya, tambah, ubah, hapus. Semua kontrol memakai bahasa aktif |
| 22 | Pengguna Aktif | Putus sesi dan hapus host. Toast dan konfirmasi memakai bahasa aktif |
| 23 | IP Binding | Tambah binding, aktifkan dukungan tag MAC, jalankan auto-sync. Hint memakai bahasa aktif |
| 24 | Cookies | Buka halaman cookies. Teks kosong dan aksi memakai bahasa aktif |
| 25 | Queues | Jalankan auto-sync, buka profil, buka panduan, dan periksa empat status queue |
| 26 | Log Hotspot | Cari dan halaman berikutnya. Label kolom dan keadaan kosong memakai bahasa aktif |

## Batch 4

| No | Rute | Klik yang diuji |
| ---: | --- | --- |
| 27 | NTP Client | Simpan pengaturan dan periksa peringatan belum sinkron |
| 28 | Jadwal | Tambah, ubah, hapus jadwal. Toast dan konfirmasi memakai bahasa aktif |
| 29 | Script Router | Tambah, ubah, hapus script. Teks panjang dan konfirmasi memakai bahasa aktif |
| 30 | Dashboard | Periksa kartu, angka, dan label grafik memakai bahasa aktif |
| 31 | Panel setup ZhaaMon | Buka panel, jalankan pemeriksaan, dan periksa peringatan skema memakai bahasa aktif |

## Responsif dan akses

| No | Langkah | Yang diamati |
| ---: | --- | --- |
| 32 | Buka 360 px, 768 px, dan desktop | Tidak ada gulir horizontal |
| 33 | Buka semua 17 rute pada 360 px | Tombol minimal 44 px, sheet tidak menutup konten penting |
| 34 | Tab melalui satu halaman penuh | Setiap kontrol memiliki nama aksesibel dan urutan fokus wajar |
| 35 | Aktifkan kontras tinggi atau pembaca layar bila tersedia | Tombol bahasa dan sheet masih memiliki label yang benar |
| 36 | Ganti bahasa saat dialog terbuka | Teks dialog ikut berubah atau dialog tertutup dengan aman |

## Hasil per bagian

| Bagian | Tanggal | Hasil | Catatan |
| --- | --- | --- | --- |
| Persiapan | 2026-12-02 | PASS 8/8 | ID dan EN; locale awal, tombol, muat ulang, sheet, Escape, Tab+Enter, tema |
| Shell dan navigasi | 2026-12-02 | PASS 7/7 | ID dan EN; 17 label sidebar, 4 bottom nav, 17 sheet, 17 judul topbar |
| Batch 2 | 2026-12-02 | PASS 5/5 | ID dan EN; profil, voucher tunggal/massal, cetak |
| Batch 3 | 2026-12-02 | PASS 6/6 | ID dan EN; pengguna, sesi aktif, binding, cookies, queues, log |
| Batch 4 | 2026-12-02 | PASS 5/5 | ID dan EN; NTP, jadwal, script, dashboard, setup |
| Responsif dan akses | 2026-12-02 | PASS 5/5 | ID dan EN; 51 kombinasi lebar, target 44 px, Tab, forced-colors, dialog |

## Bukti per langkah

Kolom ID dan EN berisi ringkasan yang diamati pada run masing-masing. Semua
baris berstatus PASS. Teks yang dikutip memakai bahasa locale yang sedang aktif.

| No | Bukti locale ID | Bukti locale EN |
| ---: | --- | --- |
| 1 | `en-US` menjadi `en`/`EN`; `id-ID` menjadi `id`/`ID` | sama, urutan terbalik |
| 2 | `id` menjadi `en`; judul Dashboard; tanpa reload | `en` menjadi `id`; judul Dashboard; tanpa reload |
| 3 | pilihan tersimpan `en`/`EN` | pilihan tersimpan `id`/`ID` |
| 4 | `aria-pressed`: id false, en true | `aria-pressed`: id true, en false |
| 5 | sheet tertutup; `id`; judul Dashboard | sheet tertutup; `en`; judul Dashboard |
| 6 | tertutup; fokus kembali ke tombol "Lainnya" | tertutup; fokus kembali ke tombol "More" |
| 7 | Tab mencapai `#locale-toggle`; `id` menjadi `en` | Tab mencapai `#locale-toggle`; `en` menjadi `id` |
| 8 | tema terang memakai logo terang 44 px; tema gelap memakai logo gelap 44 px; label EN | tema terang memakai logo terang 44 px; tema gelap memakai logo gelap 44 px; label ID |
| 9 | sidebar 17 label, bottom nav 4, sheet 17 label cocok | sama, label Inggris |
| 10 | grup Voucher, Hotspot, Sistem; grup satu-rute tanpa judul | grup Voucher, Hotspot, System; grup satu-rute tanpa judul |
| 11 | 17 judul topbar cocok dengan rute | 17 judul topbar cocok dengan rute |
| 12 | judul dialog + 7 label + 3 tombol cocok | judul dialog + 7 label + 3 tombol cocok |
| 13 | tambah "Router ditambahkan."; hapus "Router dihapus." | tambah "Router was added."; hapus "Router was removed." |
| 14 | deskripsi, 4 tautan, logo 84 px tema terang | deskripsi, 4 tautan, logo 84 px tema terang |
| 15 | 17 rute bersih dari em dash dan en dash | 17 rute bersih dari em dash dan en dash |
| 16 | "Profil ditambahkan.", "Profil diperbarui.", "Profil dihapus." | "Profile was added.", "Profile was updated.", "Profile was removed." |
| 17 | label, hint, tombol unduh, dan satuan limit cocok | label, hint, tombol unduh, dan satuan limit cocok |
| 18 | voucher dibuat; salin "Disalin."; sebagian gagal "0 voucher berhasil dibuat, 1 gagal." | voucher dibuat; salin "Copied."; sebagian gagal "0 vouchers were created, 1 failed." |
| 19 | "Jumlah (maks 40) minimal 1.", "Jumlah (maks 40) maksimal 40."; 2 voucher; "Salin semua" menjadi "Disalin." | "Quantity (max 40) minimum 1.", "Quantity (max 40) maximum 40."; 2 voucher; "Copy all" menjadi "Copied." |
| 20 | 2 kartu cetak; 3 label; `window.print` 1 kali; "Kosongkan" menampilkan keadaan kosong | 2 kartu cetak; 3 label; `window.print` 1 kali; "Clear" menampilkan keadaan kosong |
| 21 | cari 1 kartu; 3 kontrol urut; tambah/ubah/hapus pengguna; pager 1/3 menjadi 2/3 | cari 1 kartu; 3 kontrol urut; tambah/ubah/hapus pengguna; pager 1/3 menjadi 2/3 |
| 22 | "Sesi diputus."; "Host dihapus." | "Session disconnected."; "Host deleted." |
| 23 | hint tampil; binding uji ditambahkan; "Jalankan auto-sync sekarang" selesai; label tag MAC tampil | hint tampil; binding uji ditambahkan; "Run auto-sync now" selesai; label tag MAC tampil |
| 24 | 3 kartu; label MAC/Server/TTL; "Hapus semua" menjadi "Semua cookie dihapus." lalu "Tidak ada cookie tersimpan." | 3 kartu; label MAC/Server/TTL; "Delete all" menjadi "All cookies deleted." lalu "No stored cookies." |
| 25 | 6 status queue tampil; panduan terbuka dan berisi "Salin perintah" | 6 status queue tampil; panduan terbuka dan berisi "Copy command" |
| 26 | 5 baris; jumlah "5 baris"; muat ulang tetap 5; simulasi kosong "0 baris" + "Belum ada catatan log." | 5 baris; jumlah "5 lines"; muat ulang tetap 5; simulasi kosong "0 lines" + "No log entries yet." |
| 27 | status "Sinkron, Aktif"; Nonaktifkan lalu Aktifkan NTP menghasilkan "Pengaturan NTP disimpan."; simulasi belum sinkron "Menunggu sinkronisasi" | status "Synchronized, Active"; Disable lalu Enable NTP menghasilkan "NTP settings saved."; simulasi belum sinkron "Waiting for synchronization" |
| 28 | tambah, ubah, hapus jadwal uji berhasil | tambah, ubah, hapus jadwal uji berhasil |
| 29 | tambah, ubah, hapus script uji berhasil; teks panjang tampil | tambah, ubah, hapus script uji berhasil; teks panjang tampil |
| 30 | 4 kartu, 5 baris log, label grafik lokal | 4 kartu, 5 baris log, label grafik lokal |
| 31 | status "ZhaaMon belum dipasang"; dialog "Pasang skema ZhaaMon" + Pasang; "Skema ZhaaMon dipasang."; laporan; "ZhaaMon siap" | status "ZhaaMon is not installed"; dialog "Install the ZhaaMon scheme" + Install; "ZhaaMon scheme installed."; laporan; "ZhaaMon ready" |
| 32 | 51 kombinasi rute/lebar tanpa gulir horizontal | 51 kombinasi rute/lebar tanpa gulir horizontal |
| 33 | 17 rute pada 360 px; semua target minimal 44 px efektif termasuk `::after` | 17 rute pada 360 px; semua target minimal 44 px efektif termasuk `::after` |
| 34 | 30 kontrol, semua bernama; urutan contoh: router aktif, ganti tema, ganti bahasa, Dashboard | 30 kontrol, semua bernama; urutan contoh: router aktif, ganti tema, ganti bahasa, Dashboard |
| 35 | `forced-colors` aktif; label "Ganti bahasa, saat ini Indonesia"; sheet Indonesia dan Inggris | `forced-colors` aktif; label "Change language, currently English"; sheet Indonesian dan English |
| 36 | dialog tertutup aman saat bahasa berganti ke EN; fokus kembali ke BODY | dialog tertutup aman saat bahasa berganti ke ID; fokus kembali ke BODY |

## Catatan dan batas lingkungan

- Langkah 25 pada demo hanya menemukan satu temuan `fasttrack` dengan aksi
  panduan. Tidak ada temuan `sync` atau `buka_profil` alami pada state demo,
  jadi aksi auto-sync diuji di langkah 23 dan aksi panduan diuji di langkah 25.
- Langkah 23 pada demo memakai script auto-sync versi standar, sehingga tombol
  "Aktifkan dukungan tag MAC" tidak muncul alami. Yang diuji adalah tombol
  "Jalankan auto-sync sekarang" dan label dukungan tag MAC. Tombol upgrade
  hanya muncul untuk script lama dan tidak dipaksakan dengan data palsu.
- Langkah 26 memakai simulasi respons kosong untuk memeriksa keadaan kosong,
  karena log demo hanya berisi 5 baris dan ukuran halaman 25. Pagination log
  tidak bisa diuji secara alami pada demo.
- Langkah 27 memakai simulasi status `waiting` untuk memeriksa label peringatan,
  karena NTP demo sudah sinkron. Status asli dan aksi simpan tetap diuji.
- Langkah 33 mengukur target sentuh efektif termasuk area `::after` pada
  Chromium. Ini bukan pengukuran pada perangkat sentuh fisik.
- Langkah 35 memakai emulasi `forced-colors`; pembaca layar nyata, pembesaran
  sistem, dan kontras perangkat tidak tersedia di lingkungan ini.
- Langkah 36 menerima hasil dialog tertutup aman saat locale berganti. Ini
  perilaku yang memang dirancang dan diuji unit di `locale.test.js`.
- Semua langkah dijalankan di Chromium desktop dengan emulasi lebar. Tampilan
  ikon launcher pada perangkat Android fisik dan perilaku perangkat bergerak
  nyata tidak dapat dibuktikan di sini dan tidak diklaim.
- Log mentah suite berupa `run-id-final3.log`, `run-en-final3.log`,
  `gate-id.json`, dan `gate-en.json` di direktori kerja sementara
  `/tmp/opencode/e2e/`. Angka dan kutipan di dokumen ini berasal dari log
  tersebut.
