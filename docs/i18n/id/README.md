# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · Bahasa Indonesia · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**Beri agen AImu wajah.**

Shigusa adalah server video ringan yang menganimasikan avatar 2D dari ilustrasi tunggal. Asisten suara Anda dapat menggerakkan bibirnya saat berbicara dan mengubah ekspresi saat mendengarkan.

**Satu server dapat mengalirkan beberapa sesi menggunakan hanya CPU .** Setiap koneksi WebSocket mengendalikan avatarnya sendiri. Pengguna yang berbeda dapat berbicara dengan karakter yang sama atau karakter yang berbeda pada saat yang sama.

Aplikasi Anda menerima video yang dirender melalui WebSocket . Gunakan **JPEG** untuk tampilan browser atau **I420** untuk input video WebRTC.

[Muat turun](#download) · [Mulai server](#start) · [Panduan pengguna](guide.md) · [Buat karakter](#create) · [TypeScript SDK](#developers)

![Penonton Shigusa menunjukkan empat karakter dan kontrol untuk ekspresi dan gerakan kepala](../../viewer.png)

## Apa yang bisa kau bangun?

| Gunakan kasus | Bagaimana cara kerjanya |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI resepsionis atau tutor bahasa | Sesuai dengan mulut avatar untuk berbicara dan mengirim audio dan video ke pemanggil melalui WebRTC. |
| Situs web resmi | Tampilkan bingkai JPEG masuk di browser. Shigusa menangani aset dan rendering di server. |
| Percakapan antara agen AI | Buka satu WebSocket per karakter. Animasikan mulut pembicara dan putar pendengar ke arah pembicara. |

## Bagaimana streaming bekerja

Buat karakter sekali dari ilustrasi atau prompt teks. Selama streaming, renderer Rust berjalan di CPU tanpa panggilan GPU atau generatif AI.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** mengompres frame untuk mengurangi bandwidth. Ini adalah default dalam pemirsa peramban.
- **I420** mengirim video tak terkompresi. Serahkan frame secara langsung ke sumber video WebRTC yang kompatibel tanpa dekoding JPEG atau konversi warna. Untuk hasil terbaik, jalankan bot dan Shigusa pada mesin yang sama untuk menjaga lalu lintas bandwidth tinggi lokal.

Bot ini menyinkronkan video dengan audio dan mengalirkannya ke pemanggil melalui klien WebRTC seperti LiveKit SDK .

### Penggunaan CPU dengan empat sesi simultan

Pada Core i9-14900KF , semua empat sambungan mempertahankan **sekitar 30 fps pada 648 × 864** dengan demo untuk 「いと」 . Tabel menunjukkan rata-rata penggunaan server CPU di seluruh empat koneksi.

| Format | 45° menjadi aktif | Dimatikan (batas 21°) | Pengurangan CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | CPU logis 1.10 | CPU logis 0.84 | 24% |
| I420 | CPU logis 1.09 | CPU logis 0.96 | 12% |

Aktifkan putaran 45° untuk pergerakan yang lebih luas. Untuk percakapan yang sebagian besar menghadap depan, matikan mereka untuk mengurangi penggunaan CPU. [Kondisi uji dan hasil sesi tunggal](development.md#benchmarks)

<a id="download"></a>

## Muat turun

Mulai dengan salah satu karakter 13 yang terbundel. Tidak ada perangkat pengembangan atau kunci API yang diperlukan.

Muat turun build terbaru untuk komputer Anda. Untuk repositori pribadi, masuk ke akun GitHub dengan akses.

| Komputer | Muat turun |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (M Series) | [Apple Silicon untuk Mac][macos-arm64] |
| Mac （ Intel ） | [Versi Intel untuk Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 bit) | [Linux ARM64][linux-arm64] |

Anda dapat memeriksa tipe Mac Anda dengan memilih "Tentang Mac Ini" dari menu Apple di kiri atas layar.

[Rilis GitHub](https://github.com/w-okada/shigusa/releases) juga menyediakan versi sebelumnya dan berkas `SHA256SUMS` untuk memverifikasi download.

<a id="start"></a>

## Mulai server

Untuk menggunakan [Docker](../../docker.md), jalankan `docker compose up --build` di direktori utama repositori, lalu buka alamat pada langkah 3.

1. Ekstrak arsip (`.zip` pada Windows, `.tar.gz` pada Mac dan Linux). Cari folder yang berisi `assets` dan `shigusa` ( `shigusa.exe` pada Windows ).
2. Buka terminal di lokasi tersebut dan jalankan salah satu perintah berikut.
3. Jaga terminal terbuka. Kunjungi [http://127.0.0.1:8090/](http://127.0.0.1:8090/) di browser Anda. Anda harus melihat 「いと」 .

**Windows ( PowerShell )**

Ketik `powershell` di bar alamat File Explorer dan tekan Enter.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac dan Linux**

Di Terminal, ketik `cd` diikuti dengan ruang. Seret folder yang diekstrak ke terminal dan tekan Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Untuk keluar, tekan **Ctrl+C** di terminal. Selanjutnya, mulai dengan langkah 2.

## Coba kontrolnya.

Pilih **Demo** untuk melihat karakter dalam percakapan. Pilih **Ikuti Penunjuk** untuk beralih kembali ke kontrol tetikus. Gunakan menu bahasa di atas untuk mengubah antarmuka.

| Target | Aksi |
| -------------------------- | --------------------------------------------------------------------------------- |
| Ubah ekspresi | Pilih sebuah ekspresi atau klik karakter untuk ekspresi acak yang berlangsung sekitar tiga detik. |
| Perbesar | Pilih Wajah di bawah Bingkai atau gunakan roda tetikus. |
| Pindah gambar | Seret dengan tombol kanan tetikus. Pilih Portret untuk menetapkan kembali tampilan. |
| Jalan. | Pilih Full body, lalu Jalankan di tempat atau Jalankan ke depan (langkah 6). |
| Tampilkan beberapa karakter | Pilih Tambahkan tampilan dan pilih nama di atas setiap ubin. |

[Pralihat dan kontrol karakter](guide.md) · [Simpan dan muat karakter](guide.md#transfer) · [Penyelesaian Masalah](guide.md#troubleshooting)

<a id="create"></a>

## Buat karakter

[Atur alat penciptaan](guide.md#setup) , pilih Cipta dan berikan gambar atau teks. **Generasi mengirimkan gambar dan teks ke Google dan dikenakan biaya Gemini API.**

Gunakan [Periksa dan perbaiki](guide.md#inspect) untuk memeriksa kebisingan dan putaran. Simpan salinan yang diperbaiki sementara menyimpan aslinya.

<a id="developers"></a>

## Untuk pengembang

Mengendalikan avatar dari Node.js atau browser menggunakan TypeScript SDK . Contoh ini terhubung ke server Shigusa yang berjalan dan menerima frame I420 dari avatar tersenyum.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({
  url: "ws://127.0.0.1:8090/ws",
  format: "i420",
  width: 648, height: 864, fps: 30,
});

avatar.onFrame(frame => {
  // frame.payload contains one I420 frame.
  console.log(frame.width, frame.height, frame.payload.byteLength);
});

await avatar.connect();
avatar.setMode("manual");
avatar.setExpression("smile");
// Call avatar.close() when the call ends.
```

Anda juga dapat merender secara lokal dengan WebAssembly ( WASM ) menggunakan SDK yang sama tanpa menjalankan server.

- [Bangun dari sumber](development.md#build) · [Packing a release](development.md#packaging)
- [Unduh TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [Panduan SDK](sdk.md)
- [WebSocket dan WASM](development.md#typescript) · [Format bingkai video](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
