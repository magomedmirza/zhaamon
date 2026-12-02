# Komponen form, kartu, dan modal

Tanggal: 2026-12-01

## Baseline

- Field formulir sudah punya `Field`, `FormGrid`, dan `openForm`, tetapi halaman
  voucher dan cetak masih menyusun `input`/`select` sendiri.
- Operator mengetik durasi seperti `6h` dan pasangan laju seperti `10M/10M`
  dengan tangan. Tidak ada validator durasi atau laju di frontend.
- `openForm` belum menjalankan `validasiForm`. Sebagian modal menyusun
  `.modal-card` sendiri.
- Kontainer halaman dibatasi `max-width: 1180px`. Beberapa halaman masih
  punya blok tanpa kartu.
- Modal form memakai dua kolom sempit, hint diberi tinggi minimum buatan, dan
  field ganjil dipaksa selebar dua kolom. Kontrol durasi/laju ikut berdesakan
  di kolom tersebut.

## Perubahan

- `static/js/ui/field.js` kini punya `buildFieldControls()` dan `controlValue()`.
  Semua field, termasuk form voucher dan cetak, berasal dari satu spesifikasi.
- Kontrol durasi merakit angka + satuan menjadi string RouterOS. Kontrol laju
  menampilkan unduh/unggah lalu menyimpan `upload/download`. Keduanya memakai
  pratinjau nilai dan tidak meminta pengguna mengetik satuan manual.
- `start_time` memakai input `time`, `start_date` memakai input `date`.
- `openForm()` memakai `modalCard()` dan menjalankan `validasiForm()` sebelum
  mengirim data. Sheet "Semua menu" juga memakai `modalCard()`.
- `wrapPageCards()` merapikan anak halaman yang belum memakai kartu tanpa
  menggandakan kartu yang sudah ada.
- `max-width` halaman desktop naik menjadi `1600px`; modal dasar naik menjadi
  `680px` dan modal form menjadi `840px`. Style kontrol majemuk ditambahkan ke
  `static/app.css`.
- Katalog id/en bertambah menjadi 696 key per bahasa. Semua teks baru memakai
  `t()` dengan placeholder yang sejajar.

## Perapian tata letak modal

- `openForm()` memberi kelas `form-modal` pada kartu dialog. Modal form kini
  lebih lebar, memakai kepala dan kaki tetap, serta menggulirkan hanya isi.
- Field ditampilkan sebagai kartu kecil di atas latar sekunder. Jarak antar
  field memakai kisi yang sama, tanpa `min-height` buatan pada hint.
- Field ganjil tidak lagi dipaksa selebar dua kolom. Kontrol durasi dan laju
  justru selalu memakai satu baris penuh supaya pasangan angka dan satuan tidak
  berantakan.
- Field profil pada modal tambah/ubah pengguna dan field address pool pada
  modal tambah/ubah profil memakai `wide: true` agar select tidak tampil
  setengah lebar di desktop.
- Laju menampilkan unduh/unggah dalam dua kolom sejajar. Pratinjau nilai
  memakai chip tersembunyi saat kosong.

## Terjemahan modal profil

- Label yang masih berbahasa Inggris di katalog ID diterjemahkan: `Address pool`,
  `Idle timeout`, `Parent queue`, `Rate limit`, `Shared users`, `Limit Bytes`,
  `Limit Uptime`, `wall-clock`, dan `digenerate`.
- Istilah teknis yang memang nilai RouterOS tetap dipertahankan, seperti
  `none`, `limit-uptime`, `MikroTik`, `RouterOS`, dan `ZHAAEXP`.
- Tombol "isi dari" dan toast validasi tidak lagi menuliskan nama field secara
  hardcode. Keduanya memakai placeholder `{field}` yang diisi dari katalog.
- Test katalog di `static/js/i18n/profile-catalog.test.js` menjaga agar istilah
  Inggris tidak kembali ke modal profil Bahasa Indonesia.

## Perbaikan runtime

- `wrapPageCards()` tidak lagi memanggil `replaceWith` dengan kartu yang sudah
  berisi node yang sedang diganti. Pola itu memicu `HierarchyRequestError`.
- Kartu pembungkus kini disisipkan lebih dulu, lalu node aslinya dipindahkan ke
  dalam kartu.
- Regresi diuji di `static/js/ui/components/page.test.js` dengan DOM tiruan.

## Hasil perintah

- `cargo fmt --check`: PASS
- `cargo test`: PASS, 111 lulus, 2 diabaikan, 5 test kontrak lulus
- `cargo clippy --all-targets`: PASS
- `npm test`: PASS, 94 test
- `npm run check`: PASS (`check:assets`, `check:i18n`, `check:size`, `check:icons`)
- `git diff --check`: PASS
- `./scripts/build-android.sh`: PASS, binary Rust arm64 dan APK debug dibangun ulang
- `./gradlew assembleRelease`: PASS dengan JDK 17

## Delivery Gate

FAIL. Perbaikan ini hanya menyentuh frontend dan dokumentasi. 36 langkah di
`docs/quality/click-through.md` masih belum dijalankan. Build Android sudah
dibangun ulang setelah perubahan JS/CSS, tetapi uji klik manual tetap menjadi
syarat sebelum gate akhir PASS.

## Rilis

Checkpoint git sudah dibuat. Binary Rust untuk Android sudah dibangun ulang
setelah perapian tata letak, perbaikan `wrapPageCards()`, terjemahan modal
profil, dan perbaikan lebar field select pada modal pengguna/profil. APK release ada di
`android/app/build/outputs/apk/release/app-release-unsigned.apk` dengan SHA-256
`a1375f16a9fc71e1c4555fdf766232d2508f297e105e564742dafc1810834a01`.
Gradle dijalankan dengan `GRADLE_USER_HOME=/home/zhaa/.gradle` dan
`JAVA_TOOL_OPTIONS=-Duser.home=/home/zhaa` karena sesi build berjalan sebagai
root sementara home pengguna adalah `/home/zhaa`.
