# Catatan pengembangan LYBMEDIA

Satu-satunya catatan proyek: status, jejak versi, cara build, dan rencana.

## Status
- Windows: v0.26.0, EQ di Kartu sudah dibuat tapi belum dites
- Android: 0.3.0, fitur Buka dengan sudah dibuat tapi belum dites

## Keputusan
- Video tetap di jendela terpisah, tidak digabung ke jendela utama
- Halaman About Windows dan Android boleh beda gaya dulu, diseragamkan nanti

## Sudah dites
- Windows: putar/jeda/seek/volume, pilih banyak lagu, lanjut otomatis, shuffle, repeat, drag and drop, shortcut keyboard, video, tampilan Kartu 3 gaya, jendela Kartu tanpa bingkai, visualizer
- Android: pemutar native (MP3, M4A, FLAC, WAV, OGG, Opus), notifikasi media, EQ 10 band + preset simpanan, playlist, panel Tentang

## Belum dites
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
Android:
- 0.1.0 Versi awal (WebView, MP3 saja)
- 0.2.0 Pemutar native, notifikasi, EQ preset, tombol kembali
- 0.3.0 Halaman Tentang + Saweria, tanda preset EQ, cover vinyl sesuai tema, Buka dengan file audio

## Build
- Windows: Actions > Build Windows. Naikkan versi dulu; installer terbit di Releases (belum bersertifikat; SmartScreen: More info > Run anyway)
- Android: Actions > Build Android. Artifact lybmedia-apk (debug). Hapus aplikasi lama sebelum memasang
- Development di Codespaces: npm install lalu npm run dev. Preview browser bukan aplikasi Windows. libmpv dimuat saat runtime, workflow mengunduh libmpv-2.dll

## Rencana
- Tes semua yang belum dites
- Windows: halaman About + tombol Saweria
- Gapless/crossfade, jendela playlist terpisah
- Auto-update (menunggu rilis publik), versi portable
- Installer menyertakan LICENSE dan THIRD-PARTY-NOTICES
- Sebelum repo dibuat public: cek email yang dipakai di riwayat commit
