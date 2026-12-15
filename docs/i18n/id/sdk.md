# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · Bahasa Indonesia · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

SDK TypeScript umum untuk distribusi WebSocket dan rendering lokal oleh WebAssembly (WASM). Paket ESM untuk peramban yang mendukung Node.js 22 atau lebih tinggi dan Module Worker. Memasukkan definisi tipe dan WASM, tanpa ketergantungan npm tambahan saat berjalan.

## Bendung dalam aplikasi

[Muat turun versi terbaru dari GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) dan `shigusa-client.tgz` ditempatkan di lokasi yang sama dengan `package.json` dalam aplikasi. Tidak perlu ekstensi atau instalasi Rust.

```sh
npm install ./shigusa-client.tgz
```

### Membuat paket dari sumber

Rust dan Node.js 22 atau lebih harus disediakan dan dijalankan dari repositori Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

`shigusa-client-0.3.0.tgz` yang dihasilkan akan disalin ke dalam proyek aplikasi dan dipasang di sisi aplikasi. Tidak ada informasi yang tersedia untuk NPM.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

Untuk mengembangkan pada mesin yang sama, `npm ci && npm run build` dapat dijalankan pada sisi SDK dan digunakan sebagai `npm install /path/to/shigusa/sdk/typescript` pada sisi aplikasi. Jika Anda mengubah sumber, silakan bangun ulang SDK.

<a id="wasm"></a>

## Gambar lokal WASM

Salin `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` yang disertakan ke `assets/ito/` aplikasi. Tgz dari SDK tidak berisi materi karakter.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", fps: 30,
});
avatar.onFrame(frame => console.log(frame.frameId, frame.payload.byteLength));
await avatar.connect();
avatar.setMode("demo");
// Call avatar.close() when done.
```

- Jalan relatif ke Node.js adalah direktori kerja standar untuk proses. Anda juga dapat memasukkan URL `file:` dan URL HTTP(S).
- Peramban akan memecahkan URL material berdasarkan halaman yang akan didistribusikan. Untuk distribusi statis, letakkan `dist/` sebagaimana ada dan impor dari `./dist/index.js`. `worker.js` dan `shigusa.wasm` juga harus dikirimkan. WASM di lokasi lain dapat ditentukan dengan `wasmUrl`. Perhatikan batas publik, karena peramban akan mengambil PNG.
- Untuk `assets`, ini akan menentukan direktori di mana `avatar.json` akan berada. Nama direktori yang berakhir dengan ID. Jika lebih dari satu, pilih `assets: { ito: "./assets/ito", other: "./assets/other" }` dan pilih `character` atau `setCharacter()`. Semua elemen akan dimuat saat terhubung, jadi jika besar, atur `timeoutMs`.
- WebSocket dan `url` dihilangkan. Setiap klien memulai satu worker khusus dan mengakhiri pada `close()`. WASM, `threads: 1`, dan `simd: false` tetap. `processCpuPercent` adalah `null`. JPEG menggunakan jpeg-encoder dari Rust, sedangkan versi asli menggunakan libjpeg-turbo, sehingga hasil kompresi berbeda.

## Video dan kontrol

Untuk WebSocket, mulai server. `backend: "websocket"` dapat diabaikan.

```ts
import { ShigusaClient, type VideoFrame } from "@shigusa/client";

const avatar = new ShigusaClient({
  url: "ws://127.0.0.1:8090/ws",
  format: "i420",
  width: 648,
  height: 864,
  fps: 30,
  reconnect: true,
});

avatar.onError(console.error);
avatar.onDisconnect(error => console.warn(error.message));
avatar.onStats(stats => console.log(stats.fps, stats.dropped, avatar.droppedFrames));

const unsubscribe = avatar.onFrame((frame: VideoFrame) => {
  if (frame.format !== "i420") return;
  // Pass the frame to your app. Return the Promise for async work.
  console.log(frame.frameId, frame.timestampUs, frame.width, frame.height, frame.payload.length);
});

const hello = await avatar.connect();
console.log(hello.character, hello.expressions);
avatar.setMode("manual");
avatar.setExpression("smile");
avatar.setParam("headYaw", 1);    // Turn 45° to screen right when supported and enabled.
avatar.setParam("bodyYaw", 0.5);  // Turn the torso 22.5° to screen right.
avatar.setMouthShape("a");

// Call this when leaving the room.
function stop() {
  unsubscribe();
  avatar.close();
}
```

### Wajah dan bagian atas tubuhnya .

Dalam mode manual, `headYaw` dan `bodyYaw` dapat ditentukan secara terpisah. Di sebelah kiri adalah `-1`, di sebelah kanan adalah `0`, dan di sebelah kiri adalah `1`. Setiap nilai didasarkan pada sisi depannya. Contohnya, untuk mengembalikan tubuh ke kanan dan wajah kembali ke depan. `avatar.setParam("headYaw", 0)` Panggil dia. Selain itu, ia juga memiliki kemampuan untuk mengedipkan mata secara otomatis, ekspresi wajah, ekspresi wajah, dan lip-sync dengan `mouthOpen`.

`hello.hasPaintedViews` menunjukkan apakah ada bahan yang tersedia untuk 45 derajat kiri dan kanan. Jadi , karakternya . `hello.view.painted` Ini adalah keadaan awal . `true` Sudut maksimumnya adalah 45 derajat. Jika tidak, `painted: true` akan tetap `false`, dengan batas atas wajah maksimum 21°. Perubahan ini dapat dilihat pada setiap karakter. Pada `hello.params.find(p => p.id === "headYaw")?.maxDegrees`, batas atas dapat diperoleh dalam derajat. Server lama akan mengabaikan bidang ini. Dalam mode ini, kontrol akan dilakukan secara otomatis.

`avatar.setView({ painted: false })` akan mengubah semua karakter menjadi gambar biasa. Jumlah ini lebih kecil dari 10% dari total populasi (seperti yang ditunjukkan oleh tabel di bawah). Di dalamnya terdapat 1000 buah benda dan 1000 buah objek, yang ditempatkan pada posisi `bodyYaw`-`maxDegrees`. `onHello` akan menerima batas atas setelah berpindah. Kembali ke gambar standar `painted: true`. Jika `preset` dinyatakan dan `painted` diabaikan, maka nilai awal akan dikembalikan untuk setiap karakter, jadi tetapkan sebagai `avatar.setView({ preset: "face", painted: false })` untuk melanjutkan menggambar seperti biasa.

Ketika `painted` diaktifkan dan `hello.hasPaintedViews === true` diaktifkan, `full`, `portrait`, dan `face` dapat menggunakan gambar asli yang berhadapan dan 45 derajat ke kiri dan ke kanan. `layers-v1`, yang lebih tua, menggabungkan basis wajah dan tubuh secara terpisah. WASM, `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png`, dan `parts/turn_torso_right.png` juga dapat didistribusikan.

`keyed-v1` dari karakter baru yang dihasilkan dengan memilih 45 derajat ke kiri dan ke kanan, menggunakan `parts/turn_head.png`, `parts/turn_torso_left.png`, dan `parts/turn_torso_right.png` untuk mengambil wajah miring ke kiri dan ke kanan. WASM Jadi, kami akan mengirimkan tiga foto ini. `avatar.json` - Apa yang terjadi? `headTurn` Tetaplah di sana.

「いと」 yang disertakan akan menggunakan gambar khusus. Ia juga menggunakan gambar-gambar asli untuk jalan-jalan dan perjalanannya. Untuk memudahkan pelaksanaan latihan ini, para peserta diwajibkan untuk mengenakan pakaian yang sesuai dengan bentuk tubuhnya, seperti celana panjang, celana pendek, dan sepatu yang sesuai dengan bentuk tubuhnya. Pergerakan ke depan adalah arah kamera. Jika Anda mengganti tampilan bagian, bagian depan akan digambar dengan deformasi yang mempertahankan batas atas sudut. Untuk WASM, masukkan `preview.png`, `parts/turn_left.png`, dan `parts/turn_right.png`, dan untuk `ito-v2`, masukkan `parts/turn_full_left.png` dan `parts/turn_full_right.png`.

### Kepemilikan dan Waktu Frame

- `frame.payload` adalah `Uint8Array` kecuali untuk header AVF1. Semua data yang dikumpulkan akan disimpan dalam format yang sama. Perlakukan sebagai hanya baca. `payload.buffer` juga berisi header.
- Memerlukan offset awal 0 API Anda tidak akan pernah tahu siapa yang memilikinya . `frame.copyPayload()` Gunakan. Pada I420, Y, U, dan V tidak terpisahkan, dan panjangnya adalah `width * height * 3 / 2`. Ini adalah gambar tunggal yang dapat didekodi secara terpisah di JPEG.
- `frameId` dan `timestampUs` adalah `bigint` . Perangkat lunak ini dapat digunakan untuk memulai dan menghentikan proses, mengubah konfigurasi, dan melakukan perubahan pada sistem. Waktu adalah jam yang meningkat secara monoton (µs) ketika server atau worker mulai menggambar. Ulangi kriteria perbedaan pada saat menyambung kembali.
- Konversi WebRTC ke frame video, manajemen trek, sinkronisasi dengan audio, dan pemrosesan interlacing diimplementasikan oleh aplikasi yang mengimpor SDK. Ukuran video akan diambil dari setiap bingkai.
- Jika Anda menerimanya di WebSocket sebelumnya, Anda hanya dapat mengimpor `parseAvf1(packet)`. Contohnya adalah `ArrayBuffer`, `Uint8Array`, dan Node.js. Kirim pengecualian untuk tajuk atau ukuran yang tidak sah.

## Koneksi dan Notifikasi

| API | Berjalanlah. |
| --- | --- |
| `new ShigusaClient(options?)` | URL default adalah `ws://127.0.0.1:8090/ws` 。 Format yang diprioritaskan adalah `format`, pertanyaan URL, dan server default JPEG. Apa pun yang Anda inginkan. `character` Menggunakan gambar dan video untuk menunjukan tingkat kesulitan. |
| `await connect()` | Pada tahun 2013, ia merilis album perdananya yang berjudul `Hello`, yang dirilis pada tanggal 20 November 2013. Pengguna juga dapat mengirimkan foto-foto sebelum dan sesudahnya. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Berbagai pembaruan. Perubahan bentuk dan ukuran yang diharapkan. Namun, tidak ada jaminan bahwa FPS, kualitas, dan lain-lain akan dikonfirmasi oleh AVF1. |
| `await setCharacter(id)` | Setelah memilih, tunggu hello dan video. `Hello` Kembalilah. Setelah itu, ia tidak lagi mengirimkan surat-surat dan kembali ke kehidupan biasa. |
| `connected` / `hello` | Informasi yang diperoleh dari sumber-sumber yang telah disebutkan sebelumnya. Hal ini tidak berarti bahwa semua operasi dapat dilakukan dengan cara yang sama. |
| `onHello` / `onStats` / `onWalk` | Data yang dikumpulkan oleh sistem ini akan dianalisis setiap 10 detik dan dipublikasikan. Selanjutnya, ia juga merilis sebuah album kompilasi berjudul Hello! |
| `onFrame` | Ia memanggilnya dengan sebutan "Freddy". Pada saat yang sama, Rihanna merilis single terbarunya yang berjudul "One More Time". |
| `droppedFrames` | Berbagai perbaikan dilakukan selama proses pengembangan. Initialization per connection by the total of all subscriptions. Kota ini memiliki kode pos `stats.dropped`. |
| `onError` / `onDisconnect` | Pemeriksaan dan pelaporan kesalahan yang tidak disengaja. Kegagalan untuk menghubungkan atau mengubah konfigurasi akan mengakibatkan penolakan Promise pada awal panggilan. |
| `close()` | Pemeriksaan dan perbaikan dilakukan secara berkala. Untuk menghubungkan kembali secara manual, instansi yang sama dapat digunakan. |

Setiap `on…(listener)` mengembalikan fungsi unsubscribe. Langganan akan dilanjutkan setelah terhubung kembali. Tidak ada perbaikan yang dilakukan pada aplikasi yang sudah berjalan.

Perubahan-perubahan yang terjadi pada karakter dan karakter yang dipilih akan mempengaruhi karakter yang dipilih. Nilai standar `timeoutMs` adalah 5.000 ms. Tutup sambungan yang tidak dikonfirmasi ketika waktu habis. Sebuah video dapat memiliki lebar dan tinggi 64-2048, frame rate 1-120 fps, threads 1-32, maxError 0-4, jpegQuality 1-100, dan simd true/false.

`reconnect: true` akan mencoba lagi setelah sukses pertama kalinya, dengan waktu tunggu yang dilipat ganda dari 250 ms hingga maksimal 5 detik jika terputus tanpa diduga. Defaultnya dimatikan. Kembalikan sebuah kesalahan ke aplikasi ketika sambungan pertama gagal. Setelah itu, mereka kembali ke studio untuk mengerjakan album dan rekaman baru yang akan dirilis pada tahun berikutnya. Tidak ada yang dapat mengganti atau memperbaiki posisi, waktu, dan arah dari sebuah objek.

## Operasi

Gunakan setelah koneksi selesai. ID yang tidak sah atau nilai numerik di luar rentang akan menyebabkan eksepsi sebelum dikirim. Server tidak mengembalikan jawaban untuk setiap operasi yang berhasil.

| Metode | Spesifikasi dan penggunaan |
| --- | --- |
| `setMode("manual")` | `pointer` (Ditetapkan), `manual`, `demo` 。 Ketika seorang pemain memegang tombol, ia akan dihadapkan pada sebuah layar yang menunjukkan arah tangannya. |
| `setPointer(0.3, -0.2)` | X dan Y masing-masing bernilai −1 dan 1. Tepat di atas kanan. |
| `setView({ preset: "portrait" })` | `full` (seluruh tubuh), `portrait` (potret), `face` (wajah). Saat ini, rangkaian kereta api yang dioperasikan adalah `portrait`. Pemilihan kembali akan mengembalikan pengaturan halus. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Menyesuaikan sudut gambar yang dipilih ke standar. 2000-01: 4 kali, 2 gol, 2 assist, 2 assist. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Memperbarui sistem operasi secara berkala. Manual juga berfungsi. |
| `setExpression("smile")` | 01 `hello.expressions`. ^ (Inggris) |
| `setMouthShape("rest")` | 01 `hello.mouthShapes`. ^ (Inggris) Dalam hal ini, bentuk dan bentuk muka yang diinginkan akan dipilih terlebih dahulu. |
| `setParam("mouthOpen", 0.5)` | Menggunakan ID dan rentang `hello.params`. Untuk menggantinya, hanya perlu membuka kunci. |
| `setPart("hair_back", false)` | `hello.parts` adalah ID dan nilai yang dinyatakan sebagai benar atau salah. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Jika `hello.canWalkInPlace` atau `hello.canWalk` benar, maka walk, stop, dan reset dapat digunakan. Untuk mengendalikan dan mengatur gerakan kaki dan kaki depan, diperlukan `hello.canWalk`. Kecepatan 0,5-1,8 m/detik. |
| `reset()` | Melakukan perencanaan dan pelaksanaan pembangunan jalan dan jembatan. The settings of view, mode, part display, and automatic action are maintained. |

## Pengembangan dan pengujian

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

Sebuah server real-time akan memilih karakter yang ada di koneksi dalam sesi tersebut. Jangan gunakan penghasil API.

`test:parity` adalah ukuran output yang berbeda dengan tiga sudut gambar, dibandingkan dengan byte I420 dari pose manual. `bench` mengukur WASM, dan `SHIGUSA_URL` mengukur versi asli. Anda harus mendaftarkan 「いと」 yang disertakan ke server dengan ID aslinya. Untuk memastikan peramban, jalankan `uv run ../../tools/verification/wasm.py` setelah `uv run --with playwright playwright install chromium`.

<a id="measurements"></a>

### Contoh :

Linux x64, Core i9-14900KF, Node.js 24.22.1, disertakan 「いと」, full body, demo, 648 × 864, 30 fps, drawing 1 thread, JPEG quality 85. Ini adalah rata- rata sekitar 3 detik, tidak termasuk periode setelah booting. Waktu pemrosesan adalah jumlah waktu yang dibutuhkan untuk mengubah, menggambar, dan mengenkoding, tidak termasuk proses transfer atau aplikasi.

| Runtime | I420 | JPEG |
| --- | ---: | ---: |
| Asli (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Pada Chromium 158 pada mesin yang sama, I420 dari WASM adalah 9.14 ms (30.2 fps) dan JPEG adalah 12.55 ms (30.0 fps) sekitar satu detik setelah pemanasan. Jumlah ini bervariasi tergantung pada CPU, peramban, bahan, dan jumlah eksekusi simultan.
