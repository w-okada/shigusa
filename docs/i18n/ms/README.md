# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · Bahasa Melayu · [বাংলা](../bn/README.md)

**Berikan ejen AI awak muka.**

Shigusa adalah pelayan video ringan yang menghidupkan avatar 2D dari ilustrasi tunggal. Pembantu suara anda boleh bergerak bibirnya sebagai ia bercakap dan mengubah ekspresi sebagai ia mendengar.

**Satu pelayan boleh strim sesi berbilang menggunakan hanya CPU.** Setiap sambungan WebSocket mengawal avatarnya sendiri. Pengguna yang berbeza boleh bercakap dengan watak yang sama atau watak yang berbeza pada masa yang sama.

Aplikasi anda menerima video dihasilkan melalui WebSocket. Guna **JPEG** untuk paparan pelayar atau **I420** untuk input video WebRTC.

[Muat turun](#download) · [Mulakan pelayan](#start) · [Panduan Pengguna](guide.md) · [Cipta aksara](#create) · [TypeScript SDK](#developers)

![Pelihat Shigusa menunjukkan empat aksara dan kawalan untuk ungkapan dan pergerakan kepala](../../viewer.png)

## Apa yang awak boleh bina?

| Gunakan kes | Bagaimana ia berfungsi |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Penerima atau guru bahasa AI | Sepadankan mulut avatar dengan ucapan dan hantar audio dan video kepada pemanggil melalui WebRTC. |
| Panduan Laman Sesawang | Papar kerangka JPEG masuk dalam pelayar. Shigusa mengendalikan aset dan render pada pelayan. |
| Perbualan antara ejen AI | Buka satu WebSocket bagi setiap aksara. Animkan mulut pembicara dan putar pendengar ke arah pembicara. |

## Bagaimana strim berfungsi

Cipta aksara sekali dari ilustrasi atau prompt teks. Semasa strim, renderer Rust berjalan pada CPU tanpa panggilan GPU atau generatif AI.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** memampatkan bingkai untuk mengurangkan lebar jalur. Ini adalah piawai dalam pelihat pelayar.
- **I420** menghantar video tak dimampatkan. Hantarkan bingkai secara langsung ke sumber video WebRTC serasi tanpa dekodan JPEG atau penukaran warna. Untuk hasil terbaik, jalankan bot dan Shigusa pada mesin yang sama untuk menjaga laluan jalurlebar tinggi setempat.

Bot menyegerakkan video dengan audio dan strim kedua-duanya kepada pemanggil melalui klien WebRTC seperti LiveKit SDK.

### Penggunaan CPU dengan empat sesi serentak

Pada Core i9-14900KF , semua empat sambungan menyokong **sekitar 30 fps pada 648 × 864** dengan demo untuk 「いと」 . Jadual menunjukkan penggunaan purata pelayan CPU di seluruh empat sambungan.

| Format | 45° bertukar dihidupkan | Dilumpuhkan (had 21°) | Pengurangan CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | CPU logik 1.10 | CPU logik 0.84 | 24% |
| I420 | CPU logik 1.09 | CPU logik 0.96 | 12% |

Aktifkan putaran 45° untuk pergerakan yang lebih luas. Untuk kebanyakan perbualan menghadap depan, lumpuhkan mereka untuk mengurangkan penggunaan CPU. [Keadaan ujian dan keputusan sesi tunggal](development.md#benchmarks)

<a id="download"></a>

## Muat turun

Mulakan dengan mana-mana aksara terkumpul 13. Tiada alat pembangunan atau kekunci API diperlukan.

Muat turun binaan terkini untuk komputer anda. Untuk repositori peribadi, log masuk ke akaun GitHub dengan akses.

| Komputer | Muat turun |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (Seri M) | [Apple Silicon untuk Mac][macos-arm64] |
| Mac （ Intel ） | [Versi Intel untuk Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (bit ARM 64) | [Linux ARM64][linux-arm64] |

Anda boleh semak jenis Mac anda dengan memilih "Tentang Mac Ini" dari menu Apple di kiri atas skrin.

[Keluaran GitHub](https://github.com/w-okada/shigusa/releases) juga menyediakan versi terdahulu dan fail `SHA256SUMS` untuk mengesahkan muat turun.

<a id="start"></a>

## Mulakan pelayan

Untuk menggunakan [Docker](../../docker.md), jalankan `docker compose up --build` dalam direktori akar repositori dan buka alamat dalam langkah 3.

1. Ekstrak arkib (`.zip` pada Windows, `.tar.gz` pada Mac dan Linux). Cari folder yang mengandungi `assets` dan `shigusa` (`shigusa.exe` pada Windows).
2. Buka terminal di lokasi itu dan jalankan salah satu arahan berikut.
3. Biarkan terminal terbuka. Lawati [http://127.0.0.1:8090/](http://127.0.0.1:8090/) dalam pelayar anda. Anda harus melihat 「いと」.

**Windows ( PowerShell )**

Taip `powershell` dalam bar alamat Pelungsur Fail dan tekan Enter.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac dan Linux**

Dalam Terminal, taip `cd` diikuti dengan ruang. Seret folder yang diekstrak ke terminal dan tekan Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Untuk keluar, tekan **Ctrl+C** dalam terminal. Lain kali, mulakan dengan langkah 2.

## Cuba kawalan

Pilih **Demo** untuk melihat aksara dalam perbualan. Pilih **Ikut penuding** untuk beralih semula ke kawalan tetikus. Guna menu bahasa di atas untuk menukar antaramuka.

| Target | Tindakan |
| -------------------------- | --------------------------------------------------------------------------------- |
| Ungkapan | Pilih ungkapan atau klik aksara untuk ungkapan rawak yang berlangsung kira-kira tiga saat. |
| Zum masuk | Pilih Wajah di bawah Bingkaian atau gunakan roda tetikus. |
| Alih imej | Seret dengan butang tetikus kanan. Pilih Potret untuk set semula paparan. |
| Jalan | Pilih Penuh badan, kemudian Jalankan di tempat atau Jalankan ke hadapan (langkah 6). |
| Papar beberapa aksara | Pilih Tambah paparan dan pilih nama di atas setiap jubin. |

[Prapapar dan kawalan aksara](guide.md) · [Simpan dan muatkan aksara](guide.md#transfer) · [Penyelesaian Masalah](guide.md#troubleshooting)

<a id="create"></a>

## Cipta aksara

[Tetapkan alat penjanaan](guide.md#setup) , pilih Cipta dan berikan imej atau teks. **Penjanaan menghantar imej dan teks ke Google dan dikenakan caj Gemini API.**

Guna [Periksa dan perbaiki](guide.md#inspect) untuk periksa kebisingan dan putaran. Simpan salinan yang diperbaiki sambil menyimpan asal.

<a id="developers"></a>

## Untuk pemaju

Kawal avatar dari Node.js atau pelayar menggunakan TypeScript SDK. Contoh ini disambungkan ke pelayan Shigusa yang berjalan dan menerima kerangka I420 dari avatar tersenyum.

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

Anda juga boleh renderkan secara setempat dengan WebAssembly ( WASM ) menggunakan SDK yang sama tanpa menjalankan pelayan.

- [Bina dari sumber](development.md#build) · [Pakejkan rilis](development.md#packaging)
- [Muat turun TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [Panduan SDK](sdk.md)
- [WebSocket dan WASM](development.md#typescript) · [Format bingkai video](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
