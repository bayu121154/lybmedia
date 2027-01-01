# Catatan pengembangan LYBMEDIA

Satu-satunya catatan proyek: status, jejak versi, cara build, dan rencana.

## Status
- Windows: v0.28.0, tombol update aktif; pasang update dan EQ di Kartu belum dites
- Android: 0.3.0, fitur Buka dengan sudah dibuat tapi belum dites

## Keputusan
- Video tetap di jendela terpisah, tidak digabung ke jendela utama
- Halaman About Windows dan Android boleh beda gaya dulu, diseragamkan nanti

## Sudah dites
- Android: pasang LYBMEDIA.apk dari Releases; back dua kali ke latar belakang, musik tetap jalan
- Windows: Open with (aplikasi tertutup dan terbuka, audio dan video)
- Windows: Check for updates di 0.27.0 (tampil "Sudah versi terbaru")
- Windows: tombol Saweria membuka link dengan benar
- Windows: putar/jeda/seek/volume, pilih banyak lagu, lanjut otomatis, shuffle, repeat, drag and drop, shortcut keyboard, video, tampilan Kartu 3 gaya, jendela Kartu tanpa bingkai, visualizer
- Android: pemutar native (MP3, M4A, FLAC, WAV, OGG, Opus), notifikasi media, EQ 10 band + preset simpanan, playlist, panel Tentang

## Belum dites
- Windows: pasang update dari 0.27.0 ke 0.28.0
- Windows: EQ di Kartu, berbagai format audio dan video, menu tray, tombol media keyboard, fitur 0.12-0.21 (resume, antrean tersimpan, EQ Modern, ReplayGain)
- Android: Buka dengan file audio, cover asli vs vinyl di notifikasi, suara saat ganti tema

## Masalah dikenal
- Visualizer Windows ikut menangkap suara aplikasi lain dan hanya mengikuti perangkat output default

## Jejak versi
Windows:
- 0.23.0 Visualizer dengan pilihan bentuk
- 0.24.0 Tampilan Kartu (Kaca, Vinyl, Minimal) + playlist
- 0.25.0 Jendela Kartu tanpa bingkai, kotak hitam hilang
- 0.26.0 EQ di Kartu + daftar lisensi pihak ketiga
- 0.27.0 Tombol update di dalam aplikasi
- 0.28.0 Rilis uji update otomatis; APK LYBMEDIA.apk ikut di Releases
Android:
- 0.1.0 Versi awal (WebView, MP3 saja)
- 0.2.0 Pemutar native, notifikasi, EQ preset, tombol kembali
- 0.3.0 Halaman Tentang + Saweria, tanda preset EQ, cover vinyl sesuai tema, Buka dengan file audio

## Build
- Windows: naikkan versi, lalu Actions > Build Windows. Installer dan latest.json terbit di Releases (belum bersertifikat; SmartScreen: More info > Run anyway)
- Android: setelah Windows hijau, Actions > Build Android. LYBMEDIA.apk (debug) masuk ke rilis yang sama. Jika gagal menimpa versi lama, hapus dulu aplikasinya
- Development di Codespaces: npm install lalu npm run dev. Preview browser bukan aplikasi Windows. libmpv dimuat saat runtime, workflow mengunduh libmpv-2.dll

## Rencana
- Tes semua yang belum dites
- Gapless/crossfade, jendela playlist terpisah
- APK release dengan keystore tetap
- Versi portable
- Cadangkan private key updater dan password-nya
- Cek LICENSE, THIRD-PARTY-NOTICES, dan LIBMPV-VERSION.txt ikut terpasang di rilis berikutnya
- Cek email di riwayat commit (repo sudah public)
