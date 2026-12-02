# Kebijakan Keamanan

## Versi yang didukung

Hanya versi 0.1.x yang menerima perbaikan keamanan saat ini.

## Melaporkan masalah keamanan

Jangan membuka issue publik yang memuat kredensial router, alamat perangkat,
log mentah, atau langkah reproduksi yang dapat disalahgunakan. Gunakan kanal
pelaporan privat yang tersedia di tracker Codeberg `zha/ZhaaMon`. Jika kanal
privat tidak tersedia, hubungi pemelihara secara langsung sebelum membuka issue
publik.

Sertakan versi, platform, langkah reproduksi, dan dampak yang mungkin terjadi.
Jangan menyertakan password RouterOS asli. Ganti dengan nilai uji.

## Model keamanan

- Server hanya listen di loopback `127.0.0.1`. Akses dari komputer lain
  memerlukan tunnel SSH terautentikasi.
- Kredensial router disimpan lokal di `routers.json` dengan mode berkas 0600.
  Isi berkas belum dienkripsi, jadi lindungi akses ke folder data perangkat.
- API-SSL memakai sidik jari SHA-256 sertifikat yang diisi pengguna. Verifikasi
  sidik jari dari sumber tepercaya sebelum menyimpan router.
- Tidak ada telemetri atau pengiriman data ke server pihak ketiga.
- Mode demo menyimpan data di memori dan tidak menulis ke disk.
- Berkas data dan `node_modules` tidak termasuk dalam source release.

## Di luar cakupan

- Keamanan jaringan dan konfigurasi RouterOS milik pengguna.
- Perangkat yang sudah di-root atau sistem operasi yang dimodifikasi.
- Kehilangan data akibat penghapusan folder data oleh pengguna.
- APK release yang belum ditandatangani atau ditandatangani dengan kunci pihak
  lain.
