# Skrip RouterOS ZhaaMon

Folder ini berisi skrip RouterOS (`.rsc`) yang dikirim ZhaaMon ke perangkat.
File di sini **bukan** kode Rust. Server meng-embed isinya lewat
`include_str!` di `src/routeros.rs`, lalu memasangnya sebagai
`/system script` atau potongan `on-login` profil hotspot.

| Berkas | Kegunaan |
| --- | --- |
| `clock-v6.rsc` | Jam epoch pengganti `:timestamp` untuk RouterOS 6 pada `on-login`. |
| `limit-sync-v1.rsc` | Skema sync limit awal; tag queue berisi ID binding. |
| `limit-sync-v2.rsc` | Versi yang menerima ID binding dan MAC, tetapi regex `$` belum di-escape. Dipertahankan hanya untuk deteksi upgrade. |
| `limit-sync-v3.rsc` | Perbaikan escape `\$`, belum membersihkan queue yatim. |
| `limit-sync.rsc` | Skema aktif, termasuk pembersihan queue tanpa IP binding. |

## Aturan

- Setiap berkas baru harus ditambahkan ke `src/routeros.rs`; unit test akan
  gagal jika ada `.rsc` yang belum terdaftar.
- `limit-sync-v2.rsc` sengaja disimpan apa adanya karena dipakai untuk mengenali
  instalasi lama yang masih bermasalah. Jangan perbaiki file itu; perbaikan
  dilakukan di skema aktif.
- Teks skrip memakai ASCII dan diakhiri newline.

## Uji

```bash
cargo test routeros
```

Test memeriksa daftar berkas, kesamaan isi dengan yang di-embed, format
(ASCII, newline, tanpa tab), keseimbangan kurung/kutip, kompatibilitas
`clock-v6.rsc` dengan RouterOS 6, dan invarian versi sync limit.
