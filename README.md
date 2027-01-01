 <div align="center">

<img src="public/logo.png" width="112" alt="Logo LYBMEDIA">

# LYBMEDIA

**Your Music, Your Experience.**

Pemutar media lokal untuk Windows dan Android, tanpa akun dan dirancang tanpa telemetri.

![Windows](https://img.shields.io/badge/Windows-Audio%20%26%20Video-0078D4)
![Android](https://img.shields.io/badge/Android-Audio-3DDC84)
![Rust](https://img.shields.io/badge/Rust-Powered-orange)
![Lisensi](https://img.shields.io/badge/license-GPL--3.0--or--later-8b5cf6)
![Status](https://img.shields.io/badge/status-in%20development-f59e0b)

[**Download Windows**](https://github.com/USERNAME/LYBMEDIA/releases/latest) · [**Download Android**](https://github.com/USERNAME/LYBMEDIA/releases/latest) · [Dukung di Saweria](https://saweria.co/LybTech121154)

</div>

---

## 📥 Download LYBMEDIA

Dapatkan LYBMEDIA untuk perangkat Windows maupun Android.

| Platform | Download | Format |
|---|---|---|
| 🖥️ Windows | [Download Windows](https://github.com/USERNAME/LYBMEDIA/releases/latest) | `.exe` / `.msi` |
| 📱 Android | [Download Android](https://github.com/USERNAME/LYBMEDIA/releases/latest) | `.apk` |

**Catatan:**
- Windows: Unduh installer sesuai arsitektur perangkat.
- Android: Aktifkan izin instalasi dari sumber tidak dikenal jika diperlukan.
- Pastikan mengunduh versi terbaru dari halaman Releases.
- Installer Windows saat ini belum memiliki tanda tangan digital.

---

## 💻 System Requirements

### Windows

| Komponen | Minimum | Rekomendasi |
|---|---|---|
| OS | Windows 10 (1803 atau lebih baru) | Windows 10 / 11 |
| Arsitektur | 64-bit (x64) | 64-bit (x64) |
| Processor | Dual-core | Dual-core atau lebih tinggi |
| RAM | 2 GB | 4 GB atau lebih |
| Storage | 200 MB ruang kosong | 500 MB atau lebih |
| Media | Audio dan video | Audio dan video |

### Android

| Komponen | Minimum | Rekomendasi |
|---|---|---|
| OS | Android 7.0 (Nougat) | Android 10 atau lebih baru |
| API Level | API 24 | API 29+ |
| RAM | 2 GB | 4 GB atau lebih |
| Storage | 100 MB ruang kosong | 200 MB atau lebih |
| Arsitektur | Sesuai dukungan APK | Sesuai dukungan APK |

*Catatan: Spesifikasi RAM dan penyimpanan merupakan perkiraan kebutuhan praktis, bukan hasil pengujian batas minimum. Kompatibilitas arsitektur Android mengikuti konfigurasi APK yang diterbitkan.*

---

## ✨ Features

| Fitur | Windows | Android |
|---|---|---|
| Pemutaran | Audio dan video (libmpv) | MP3, M4A/AAC, FLAC, WAV, OGG, Opus |
| Tampilan | Modern, Glass, Vinyl, Minimal | Glass, Vinyl, Minimal |
| Equalizer | 10 band | 10 band dengan preset tersimpan |
| Koleksi | Library, favorit, playlist M3U/PLS | Playlist, Open With |
| Visualizer | ✓ | Dalam pengembangan |
| Lirik | ✓ | Dalam pengembangan |
| Subtitle | ✓ | - |
| Background Playback | - | ✓ |
| Media Notification | - | ✓ |

---

## 📦 Project Status

LYBMEDIA masih dalam tahap pengembangan aktif.

Beberapa fitur mungkin belum stabil atau belum melalui pengujian menyeluruh.

- Installer Windows belum ditandatangani secara digital sehingga Windows SmartScreen mungkin menampilkan peringatan.
- APK Android saat ini masih menggunakan versi debug.
- Kompatibilitas perangkat dan performa pemutaran dapat berbeda-beda.
- Daftar perkembangan dan fitur yang sedang dikerjakan dapat dilihat di [Catatan Pengembangan](docs/CATATAN.md).

---

## 🛠️ Build & Development

Build aplikasi dilakukan melalui GitHub Actions.

- **Build Windows:** Menghasilkan installer dan menerbitkannya di halaman Releases.
- **Build Android:** Menghasilkan APK sebagai GitHub Actions Artifact.

Untuk menjalankan pengembangan antarmuka Windows:

```bash
npm ci
npm run dev
```

**Catatan:** Pratinjau melalui browser hanya menampilkan antarmuka aplikasi, bukan keseluruhan fungsi aplikasi desktop.

---

## 🧩 Technology Stack

- **Rust** – Core application
- **Tauri 2** – Desktop application framework
- **Svelte** – User interface
- **TypeScript** – Application logic
- **libmpv** – Audio and video playback
- **SQLite** – Local database
- **Kotlin** – Android implementation
- **AndroidX Media3** – Android media playback

---

## 🤖 AI Transparency

LYBMEDIA dikembangkan oleh **Bayu Adji Setiawan** dengan bantuan teknologi AI:

- Claude Sonnet 5.6 – Anthropic
- GPT Astra – OpenAI

Sebagian besar kode dan dokumentasi disusun dengan bantuan AI. Arah pengembangan, keputusan desain, serta pengujian pada perangkat tetap dilakukan oleh pengembang.

Kode yang dihasilkan AI dapat mengandung kesalahan. Laporan bug, saran, dan kontribusi sangat diterima melalui GitHub Issues.

---

## ❤️ Support Development

Jika kamu menyukai LYBMEDIA dan ingin mendukung pengembangannya, kamu bisa memberikan dukungan melalui Saweria.

<div align="center">

[**☕ Support via Saweria**](https://saweria.co/LybTech121154)

Every support means a lot. Thank you!

</div>

---

## 📄 License

LYBMEDIA didistribusikan menggunakan lisensi [GPL-3.0-or-later](LICENSE).

Tanpa garansi. Komponen pihak ketiga tercantum di [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

---

<div align="center">

**LYBMEDIA — Your Music, Your Experience.**

Made with ❤️ by Bayu Adji Setiawan

</div>
