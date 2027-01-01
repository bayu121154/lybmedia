<div align="center">

<img src="public/logo.png" width="112" alt="Logo LYBMEDIA">

# LYBMEDIA

**Your Music, Your Experience.**

Pemutar media lokal untuk Windows dan Android, tanpa akun dan dirancang tanpa telemetri.

![Windows](https://img.shields.io/badge/Windows-audio%20%26%20video-0078D4)
![Android](https://img.shields.io/badge/Android-audio-3DDC84)
![Lisensi](https://img.shields.io/badge/lisensi-GPL--3.0--or--later-8b5cf6)
![Status](https://img.shields.io/badge/status-dalam%20pengembangan-f59e0b)

[Dukung di Saweria](https://saweria.co/LybTech121154)

</div>

---

## ✨ Fitur

| | Windows | Android |
|---|---|---|
| Pemutaran | Audio dan video (libmpv) | MP3, M4A/AAC, FLAC, WAV, OGG, Opus |
| Tampilan | Modern dan Kartu (Kaca, Vinyl, Minimal) | Kartu (Kaca, Vinyl, Minimal) |
| Equalizer | 10 band | 10 band dengan preset simpanan |
| Koleksi | Library, favorit, playlist M3U/PLS | Playlist, "Buka dengan" |
| Lainnya | Visualizer, lirik, subtitle | Notifikasi media, putar di latar belakang |

## 📦 Status

Proyek ini **masih dikembangkan** dan belum punya rilis publik resmi. Sebagian fitur belum diuji menyeluruh; daftarnya ada di [catatan pengembangan](docs/CATATAN.md).

- Installer Windows belum ditandatangani, jadi SmartScreen bisa menampilkan peringatan.
- APK Android masih versi *debug*. Diuji di Android 11, minimal Android 7.0.

## 🛠️ Build

Lewat GitHub Actions: **Build Windows** menerbitkan installer di halaman Releases, **Build Android** menghasilkan APK sebagai artifact.

Untuk pengembangan antarmuka Windows, jalankan `npm ci` lalu `npm run dev`. Pratinjau di browser hanya menampilkan antarmuka, bukan aplikasi penuh.

## 🧩 Teknologi

Tauri 2 · Rust · Svelte · TypeScript · libmpv · SQLite · Kotlin · AndroidX Media3

## 🤖 Transparansi penggunaan AI

LYBMEDIA dibuat oleh **Bayu Adji Setiawan** dengan bantuan AI:

- **Claude Sonnet 5.6** (Anthropic)
- **GPT Astra** (OpenAI)

Sebagian besar kode dan dokumentasi disusun dengan bantuan AI. Arah produk, keputusan desain, dan pengujian di perangkat dilakukan oleh pengembang. Kode hasil AI bisa mengandung kesalahan, jadi laporan masalah sangat diterima lewat **Issues**.

## 📄 Lisensi

[GPL-3.0-or-later](LICENSE), tanpa garansi. Komponen pihak ketiga tercantum di [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).