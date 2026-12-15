# Panduan Pengembangan Shigusa

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · Bahasa Indonesia · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[Jalankan dan Muat Turun](README.md) · [Panduan Operasi](guide.md) · [SDK](#typescript) · [Generasi](#create) · [Distribusi](#packaging) · [Verifikasi](#tests)

<a id="build"></a>

## Mulakan dari sumber

Jalankan dari root proyek.

Diverifikasi pada Rust 1.96. Build ini memerlukan CMake dan kompiler C untuk mengkompilasi libjpeg- turbo. Pada × 86 / × 86-64, pemasangan NASM sebelum build akan mengaktifkan optimalisasi SIMD JPEG. Kunci Python dan API tidak diperlukan jika Anda hanya ingin menggerakkan karakter yang disertakan.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Buka [http://localhost:8090/](http://localhost:8090/). Pada awalnya ia mengikuti jejak ayahnya. "Demo" memungkinkan Anda untuk melakukan percakapan, dan "Manual" memungkinkan Anda untuk mencoba parameter. Untuk mengubah pernapasan secara manual, matikan "Pernapasan".

## Konfigurasi proyek

Shigusa adalah sebuah sistem distribusi yang membuat avatar 2D dari gambar atau teks dan menjalankannya di browser. Ada dua cara untuk menjalankan mesin rendering Rust di server dan mengirimkannya ke WebSocket, atau menjalankannya sebagai WebAssembly (WASM) dalam browser atau worker Node.js. Peramban ini dikonfigurasikan secara default untuk JPEG (kualitas 85). Anda juga dapat memilih I420 RAW yang tidak terkompresi untuk pemrosesan video.

| Direktori | Konten |
| --- | --- |
| [core/](../../../core/) | Pustaka Umum `shigusa-core` 。 Material, animasi, menggambar, manipulasi, I420 dan AVF1 |
| [wasm/](../../../wasm/) | Jalankan dengan Worker SDK `shigusa-wasm` 。 JPEG dikompresi dengan Rust . |
| [server/](../../../server/) | Berkas yang dapat dijalankan untuk Rust, `shigusa`, pemirsa, bahan karakter, tes menggambar |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 Anda dapat menerima video dan mengendalikan avatar dari aplikasi ini . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python Paket `shigusa_gen`. Membuat, memeriksa, mengubah material |
| [tools/verification/](../../../tools/verification/) | Periksa streaming dan peramban. |
| [docs/sdk.html](../../sdk.html?lang=id) | TypeScript SMK PGRI Kec. Prosedur impor, contoh pelaksanaan, referensi API |
| `work/` | Data dan Log Produksi. Buat pada saat berjalan, tidak termasuk dalam pengelolaan Git |

## Tampilan dan Material

Pengendalian "Orientasi Wajah dan Tubuh" akan beralih ke mode manual. Di bagian depan, di sebelah kiri dan kanan, terdapat dua buah pintu yang masing-masing dapat diakses oleh dua orang. Pada bagian depan dan belakang, sudut yang dapat digerakkan adalah 45 derajat, sedangkan pada bagian belakang dan depan hanya 21 derajat. Ia juga dapat menggunakan gerakan tangan, wajah, dan wajah. Jika beberapa orang memiliki sudut maksimum wajah yang berbeda, ini akan menampilkan persentase dari batas atas masing-masing.

Pada saat pertama kali terhubung, sudut layar dan ketika bertukar karakter dalam tampilan satu pemain **Potret** - Ya, itu. "Sudut" memungkinkan Anda untuk mengatur **Seluruh tubuh, potret, wajah.**. Pemilihan kontestan tidak berubah. "Pengaturan sudut dan parameter" memungkinkan Anda untuk mengatur besaran dan posisi, dan menetapkan kembali pengaturan jika Anda memilih sudut yang sama lagi.

**Gunakan gambar 45 derajat.** hanya diaktifkan pada karakter yang sesuai. Jika tidak ada bahan, matikan dan warnanya menjadi kelabu. Dalam beberapa kasus, para pemilih dapat memilih siapa saja yang mereka inginkan untuk menjadi wakil mereka. Untuk menggantinya, ia menggunakan gambar-gambar yang sudah ada di seluruh dunia. Ketinggian rata-rata di atas permukaan laut adalah 1.900 m, dan ketinggian maksimum mencapai 2.700 m. Kecepatan dan kecepatan yang dihasilkan oleh mesin ini dapat berubah-ubah tergantung pada kondisi dan kondisi jalan, dan dapat mencapai 100-200 km/jam. Jika Anda mengubah sudut layar, kotak ini tetap diaktifkan.

Ketika rambut dipotong, rambut di bagian depan kepala akan dipotong dan rambut di bagian belakang kepala akan dipotong, sehingga rambut di bagian depan kepala akan terpisah dari rambut di bagian belakang kepala. Short hair and cat ears are excluded. Kombinasi dari kedua faktor ini menghasilkan nilai standar 0,45 dan 「いと」 = 0,43. `tuning.classicYawHeight` (0-1) dari `avatar.json` hanya dapat disesuaikan ketika dimatikan. Dengan cara ini, mata dan hidung akan bergerak lebih kecil saat wajah digerakkan. Jika dihilangkan, `tuning.yawHeight` yang dinyatakan akan diprioritaskan di atas default.

Pada 「いと」, ketika diaktifkan, gambar depan dan kiri akan ditambahkan pada setiap sudut gambar untuk seluruh tubuh, potret, dan wajah. Ia juga menggunakan gambar-gambar asli untuk jalan-jalan dan perjalanannya. Untuk memudahkan pelaksanaan latihan ini, para peserta diwajibkan untuk mengenakan pakaian yang sesuai dengan bentuk tubuhnya, seperti celana panjang, celana pendek, dan sepatu yang sesuai dengan bentuk tubuhnya. Pergerakan ke depan adalah arah kamera. Jika Anda mengganti tampilan bagian, bagian depan akan digambar dengan deformasi yang mempertahankan batas atas sudut.

「いと」 menggambarkan titik-titik yang terpisah dan `avatar.json` menggunakan `"portraitRig": "ito-v2"`. Silakan distribusikan `preview.png` asli bersama dengan `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png`, dan `parts/turn_full_right.png`. Format lama `ito-v1` juga dapat dimuat dengan gambar tradisional. Ia juga termasuk ke dalam kelompok karakter ZIP. Jika Anda memulai pemandangan dengan karakter yang sesuai, jumlah thread akan ditetapkan ke maksimum 4, tergantung pada jumlah inti logika server.

Orang yang memiliki telinga kiri dan kanan sebagai bagian terpisah di atas kepalanya akan secara otomatis ditentukan dari posisi dan ukuran telinganya saat membaca. Untuk membedakannya dengan kucing lain, telinga kucing dapat dipotong atau dipotong-potong. Seringkali, orang yang tersenyum dan tertawa akan merasa sedih, marah, dan tidak nyaman. Ketika "goncangan" dimatikan, getaran telinga dan kadang-kadang bunyi yang terdengar di telinga akan berhenti. Telinganya yang terbuat dari rambut tidak dapat bergerak.

### Jalan kaki dan posisi .

- Seluruh tubuhnya dihiasi dengan lukisan-lukisan yang menggambarkan bagian-bagian tubuhnya, baik kaki kiri maupun kanan, atau gambar-gambar yang menggambarkan bagian-bagian tubuhnya. Yang terakhir memperkirakan posisi kaki dari celah transparan di bawah kaki dengan bahan yang mengandung `fixedFromY`. Jika tidak ada pakaian yang bisa dipakai, maka harus memakai celana panjang.
- Ketika diputar, layar akan berputar ke kiri dan ke kanan sesuai dengan arah putaran. "Kaki kanan" berarti kaki yang ditarik ke depan, dan "kaki kiri" berarti kaki yang ditarik ke belakang.
- Perjalanan ini terus berlanjut sampai ia berhenti. Ketika Anda menekan tombol "Forward" (6 langkah), Anda akan berjalan ke depan dari sudut yang sedikit ditarik dan berhenti secara otomatis. Tekan lagi untuk mulai dari awal. Kecepatannya berkisar antara 0,5 sampai 1,8 kali.
- Perjalanan dapat diatur dengan slider antara "standar" dan "lembut". Keduanya dapat dihubungkan dengan tombol di bagian atas. Nilai awal untuk layar adalah "Lembut". Mengangkat kaki ke atas, mengangkat lengan ke bawah dan mengangkat tangan ke atas. Kecepatan yang dicapai dapat berubah-ubah tergantung pada jarak yang ditempuh, dan juga dapat berubah-ubah seiring berjalannya waktu.
- "Stop" menghentikan berjalan pada kedalaman saat ini dan kembali ke posisi kaki yang ditetapkan secara manual. "Return to Stand" juga memulai pengaturan kaki dan kembali ke posisi sebelumnya.

Perubahan posisi wajah terbalik dapat digunakan pada `keyed-v1`. Nilai ini dinyatakan dalam piksel pada gambar standar 768 X920.

### ID karakter yang digabungkan

Di dalamnya terdapat 13 buah server. Ini adalah tampilan awal . 「いと」 - Ya, itu. "Peran" dapat berubah dari karakter.

| Karakter (Pralihat) | Nama Direktori dan ID Karakter |
| --- | --- |
| [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png) | `generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5` |
| [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png) | `generated-6d36be2adea96a535540fdea0addd696` |
| [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png) | `generated-8c655b4b616ca31983bf7d0c5443fa26` |
| [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png) | `generated-44d7429358c55794764c442b7c56cd37` |
| [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png) | `generated-17be3b954b50f36ad1a198a20680e7a1` |
| [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png) | `generated-97671de03e9408916c41be3103369c9a` |
| [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png) | `generated-ca37b73be730e5b8a231a684c68e6013` |
| [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) | `generated-f6209d46bce6a9ab8260322de4aaaf9c` |
| [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png) | `generated-7c8503dc9f0c833af4ead0ddbd481cfe` |
| [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png) | `generated-6025b19ec0ea79089234d1925f9d366f` |
| [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png) | `generated-dece78369b246b11fad03a511aab6443` |
| [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png) | `generated-462cbe1076b70d96e3c6abeb35ce5645` |
| [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) | `generated-792e629f2e67dd18f5c0cab674e661b2` |

### Pengiriman dan Penerimaan Karakter ZIP

ZIP berisi `avatar.json`, gambar bagian referensi, dan pratinjau. Karakter yang dimuat akan disimpan ke `imported-…/` dalam direktori material dan dapat digunakan kembali setelah booting.

 `GET /api/characters/<id>` dapat menerima ZIP dan `POST /api/characters` dapat mengirimkan ZIP. `Content-Type` saat dikirim adalah `application/zip`. Jika berhasil , HTTP 201 dan yang baru . `id`, `name` Kembali ke JSON. Untuk LAN, keduanya memberikan kode untuk dihasilkan dalam header `X-Avatar-Code`.

<a id="typescript"></a>

### Gunakan dari aplikasi TypeScript

Anda dapat mengimpor Node.js 22 atau lebih dari aplikasi peramban atau [TypeScript SDK](sdk.md). Untuk contoh dan cara menggunakan setiap metode, buka [Panduan SDK TypeScript](../../sdk.html?lang=id) dalam peramban. Jika Anda menggunakan [SDK yang Didistribusikan](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), jalankan `npm install ./shigusa-client.tgz` di direktori aplikasi. Untuk membuat SDK dari sumber, pastikan Anda memiliki Rust dan Node.js 22 atau lebih, dan jalankan perintah berikut di root repositori.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

`shigusa-client-<version>.tgz` yang dihasilkan akan disalin ke aplikasi dan `npm install ./shigusa-client-*.tgz` akan dijalankan di sisi aplikasi. Dengan server yang sedang dijalankan, Anda dapat menggunakan ESM sebagai berikut.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({ format: "i420", width: 648, height: 864, fps: 30 });
avatar.onFrame(frame => {
  console.log(frame.frameId, frame.timestampUs, frame.payload.byteLength);
});
await avatar.connect();
avatar.setView({ preset: "portrait" });
avatar.setMode("manual");
avatar.setExpression("smile");
// Call avatar.close() when the app exits.
```

Nilai default untuk `backend` adalah `"websocket"`. Untuk menggambar dengan tangan Anda, ganti konstruktor di atas seperti berikut. Silakan salin direktori bahan (`avatar.json` dan `parts/`) ke aplikasi.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM memungkinkan pengguna untuk menggunakan API yang sama untuk video dan operasi tanpa perlu memulai server Shigusa. Lihat juga [Spesifikasi bahan dan prosedur pengukuran.](sdk.md#wasm). Transformasi, transmisi, dan sinkronisasi suara ke LiveKit akan diimplementasikan di sisi aplikasi. Jika hanya video yang akan dikirim dengan offset awal 0, gunakan `frame.copyPayload()`. Lihat juga [Struktur Bingkai AVF1](#avf1).

### Format distribusi dan kualitas JPEG

Di bawah "Transfer Format" di "Configuration", Anda dapat mengganti antara JPEG dan I420 RAW untuk setiap koneksi. JPEG dapat mengatur kualitas dari 1 sampai 100. Jika jumlahnya lebih sedikit, biasanya akan dikurangi. Pengguna dapat mengaksesnya dengan mengklik tombol "View" dan "Receive" di bagian atas layar. JPEG akan menampilkan Canvas 2D, dan I420 RAW akan menampilkan WebGL.

Klien eksternal akan terhubung ke `ws://localhost:8090/ws`. Untuk menerima I420 RAW dari pesan biner pertama, pilih `ws://localhost:8090/ws?format=i420` di sisi bot. `hello.config` pada saat terhubung akan diisi dengan `format` dan `jpegQuality`. Setelah terhubung, Anda masih dapat mengirimkan salah satu dari pesan teks berikut.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

WebSocket dan WASM memiliki sudut pandang awal yang sama dengan `portrait`. Dalam perintah `snapshot` juga, jika `--preset` diabaikan, maka gambar akan menjadi potret. Sudut pada WebSocket ditentukan oleh `{"type":"view","preset":"face"}`. `full` (seluruh tubuh), `portrait` (potret), dan `face` (wajah). Lihat juga [Tetapkan sudut dan pengaturan halus dengan SDK](../../sdk.html?lang=id#framing).

<a id="avf1"></a>

#### Struktur Bingkai AVF1

Setiap pesan biner WebSocket berisi [header AVF1 Shigusa](../../../core/src/frame.rs) dan satu frame video. Semua angka berupa bilangan bulat tanpa tanda dan nilai multibita menggunakan urutan little-endian. **Format ini tidak kompatibel dengan header lama berukuran 16 bita.** Muat ulang penampil setelah memperbarui server. Klien eksternal harus mengganti `compression` dengan `format`.

| Posisi byte | Medan | Konten |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` adalah I420 RAW, `1` adalah JPEG. |
| 5 | HeaderSize | Jumlah Kepala Keluarga. Sekarang `32`. |
| 6〜7 | Flags | Wilayah Permukiman. Sekarang `0`. |
| 8〜9 | Width | Lebar (piksel) |
| 10〜11 | Height | Tinggi (pixel) |
| 12〜15 | DataSize | Byte data video, tidak termasuk header |
| 16〜23 | FrameId | Nomor bingkai per sambungan, dimulai dari 1 |
| 24〜31 | TimestampUs | Nilai dalam mikrodetik dari jam yang meningkat secara monoton pada awal menggambar |

Pengguna dapat memilih antara `HeaderSize >= 32`, `HeaderSize + DataSize == messageLength`, dan `HeaderSize`. Perubahan format dan resolusi dapat terjadi segera setelah frame yang sedang dikirim diterima. Periksa header setiap kali. I420 disusun secara tidak terpisahkan dalam bidang Y, U, dan V, dengan lebar x tinggi x 3/2 byte. JPEG adalah sebuah gambar yang dapat didekodekan sendiri.

- `FrameId` akan dikodekan sebelum masuk ke tunggu pengiriman. Perubahan format, resolusi, dan karakter akan terus berlanjut. Sebuah bingkai yang pecah akan kehilangan nomornya dan kembali ke 1 jika terhubung kembali.
- `TimestampUs` diukur dari titik awal yang sama dalam proses, `CLOCK_MONOTONIC` pada sistem Unix, dan lain-lain. Ini berbeda dengan waktu UNIX yang digunakan untuk menunjukkan tanggal dan waktu. Perbandingan waktu dengan terminal yang menggunakan jam yang berbeda memerlukan standarisasi. JavaScript dapat membaca kedua nilai 64-bit di `DataView.getBigUint64(offset, true)`.
- Server akan menyimpan maksimal dua video yang menunggu untuk dikirim, dan jika penuh, akan menghapus yang tertua. Ketika memperbarui informasi karakter (`hello`), gambar-gambar lama yang menunggu akan dihapus. Penyelenggaraan dan pelaksanaan kegiatan dilaksanakan secara terpisah. Penjelajah akan meninggalkan gambar terbaru untuk digambar.
- Dalam statistik, `dropped` adalah jumlah frame yang dihapus oleh server selama periode penghitungan, dan `encodeMs` adalah waktu rata-rata pembuatan frame termasuk header. "Interval pencetakan" dari pemirsa adalah perbedaan waktu antara dua frame yang diterima terakhir dibagi dengan perbedaan nomor.

<a id="benchmarks"></a>

### Muatan distribusi multi sesi

Shigusa mengendalikan pergerakan avatar dan pengaturan gambar untuk setiap koneksi WebSocket. Jika Anda memilih karakter yang sama, gambar akan digambarkan secara terpisah untuk setiap koneksi.

Linux x64, Intel Core i9-14900KF, Shigusa v0.3.0 diukur dengan build rilis. Penggunaan CPU dalam tabel ini adalah waktu CPU dari semua proses server di seluruh sesi dibagi dengan waktu yang telah berlalu. 1.0 sama dengan tetap menggunakan satu CPU logika.

| Format Keluaran | Sambungan Simultan | 45 derajat ke kiri dan ke kanan. | Mati (maksimum 21 derajat) | Tingkat pengurangan beban ketika mati |
| --- | ---: | ---: | ---: | ---: |
| JPEG (Kualitas 85) | 1 | 0,39 poin . | 0.28 detik | Sekitar 29 persen. |
| JPEG (Kualitas 85) | 4 | 1.10 poin . | 0,84 poin . | Sekitar 24 persen. |
| I420 | 1 | 0.37 poin | 0.26 poin | Sekitar 30 persen. |
| I420 | 4 | 1.09 poin . | 0.96 poin . | Sekitar 12 persen. |

Demo 「いと」 diputar pada setiap sambungan dalam mode potret, 648 × 864, 30 fps, drawing 1 thread. Sudut adalah batas atas dari arah wajah. Pada saat demonstrasi, wajahnya berubah. TypeScript SDK dapat dimatikan dengan `avatar.setView({ painted: false })`.

Node.js dihubungkan ke WebSocket dari mesin yang sama, menunggu 3 detik setelah semua koneksi tersambung, dan mengukur selama 15 detik untuk setiap kondisi. Pada saat itu, setiap 30 menit ada satu episode baru yang ditayangkan, dan tidak ada episode baru yang ditayangkan. Pengurangan dihitung dari penggunaan CPU sebelum memutar.

Tidak termasuk pemrosesan pihak penerima, produksi suara, dan beban distribusi WebRTC. Pengisian yang sebenarnya akan bervariasi tergantung pada CPU, karakter, gerakan, resolusi, dan jumlah thread.

## Konfigurasi Server

<a id="lan"></a>

### Buka di Terminal Lain

Pada dasarnya, semua antarmuka IPv4 akan mendengarkan. Jika nomor 8090 sedang digunakan oleh layanan lain, mulai dengan `server/` seperti berikut.

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

Buka URL sisi LAN (misalnya `http://192.168.0.3:8091/`) yang ditampilkan dalam log boot dari terminal di LAN yang sama. Jika ada lebih dari satu alamat IP, log akan menampilkan alamat rute default. WebSocket juga menggunakan host dan port yang sama. Masing-masing saluran memiliki program dan acaranya sendiri.

Untuk membatasi menunggu, berikan `--host` alamat IP LAN atau `127.0.0.1` lokal. Gunakan dalam jaringan yang dapat dipercaya karena tidak ada otentikasi atau enkripsi untuk streaming video. Di luar jaringan LAN, pengguna dapat menggunakan VPN atau koneksi SSH. Jika Anda dapat terhubung ke server dengan SSH, jalankan `ssh -N -L 18091:127.0.0.1:8091 user@host` di terminal Anda dan buka `http://127.0.0.1:18091/` saat terhubung.

### Mulai sebagai layanan pengguna Linux

Pada `server/`, perintah berikut akan memulai systemd sebagai layanan sementara `shigusa.service`. Jalankan dengan port 8091 kosong.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

Jalur ini dioperasikan oleh `systemctl --user stop shigusa.service`. Tidak ada layanan sementara yang dikonfigurasi untuk dimulai secara otomatis. Jika Anda ingin memindahkan proyek, hentikan sebelum memindahkan dan ulangi langkah di atas di tempat yang Anda pindahkan.

### Gambar statis dan pengukuran .

Jalankan di `server/`. Jika `--character` diabaikan, maka awal daftar akan digunakan. Jika Anda menggunakan karakter lain, Anda dapat memasukkan nama direktori di bawah `assets/` ke `--character`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (wajah) dan `bodyYaw` (bagian atas tubuh) adalah `-1` di sebelah kiri, `0` di depan, dan `1` di sebelah kanan. Jika dibandingkan dengan 45 derajat, maka 45 derajat adalah sudut yang lebih besar, dan 22,5 derajat adalah sudut yang lebih kecil. `tuning.yawDegrees` dari `avatar.json` memungkinkan Anda untuk menetapkan sudut maksimum wajah antara 0 dan 45 derajat. Untuk bahan depan saja, batas atas wajah adalah yang lebih kecil dari pengaturan ini dan 21 derajat.

Pada tahun 2013, ia meraih penghargaan sebagai Aktor Terbaik dalam sebuah film drama Korea untuk perannya dalam film `assets/test/`. Server akan dijalankan kembali setelah ditambahkan. Setiap sub-perintah memiliki opsi yang dapat dilihat di `--help`.

<a id="create"></a>

## Membuat karakter

Mulai sekarang, jalankan di lokasi proyek. Diperlukan Python 3.11 atau lebih baru dan uv.

### Membuat dari pemirsa (berbayar)

Deteksi `tools/shigusa-gen` dari proyek saat server dimulai. Anda dapat menggunakan perintah boot normal. `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets` digunakan untuk memulai dari direktori kerja sendiri. Generasi memerlukan Python 3.11 atau lebih baru, uv, server-side `GEMINI_API_KEY` atau `GOOGLE_API_KEY`. `.env` di bawah proyek akan dimuat setiap kali diciptakan.

1. Di bawah "Person" pilih "+Create" dan beri nama karakter dan jenisnya. Karakter baru diciptakan dalam 2K 9:16, dan makhluk-makhluk diciptakan dalam 2K 3:4. Untuk menggunakan gambar 45 derajat dengan karakter, pilih "Generate also 45-degree drawing material" (Menciptakan juga bahan untuk gambar 45 derajat). Keadaan awal adalah off.
2. Pemilihan atau pengunduhan gambar dengan "Dari Gambar" atau "Dari Permintaan" untuk memilih gaya, penampilan, dll. Gambar statis dapat dalam format PNG, JPEG, atau WebP (10 MiB, sisi panjang 8192 px, hingga 24 megapiksel) dan teks dapat dalam format 2000 karakter. Gambar akan dikonversi ke PNG dengan sisi panjang kurang dari 2048 piksel, dengan orientasi yang diperbaiki dan data meta yang dihapus.
3. Jika Anda membuka URL loopback seperti `http://127.0.0.1:8091/` di server, kode tidak diperlukan. Untuk membuat dan melanjutkan dari alamat LAN, masukkan kode untuk membuat `work/generation/access-code.txt` yang akan dibuat secara otomatis oleh server. Kunci API tidak akan dimasukkan ke dalam peramban. Karena HTTP tidak menenkripsi konten komunikasi, gunakannya untuk transfer LAN atau SSH yang dapat dipercaya.
4. Untuk memulai proses pembuatan, tekan tombol "Start" dan pilih "Production". Menggunakan Gemini API untuk membuat master dan mengekstrak bagian dari satu gambar. Input dan material dikirim ke Google, dan percobaan ulang dikenakan biaya. Film ini dirilis dalam dua versi, dengan 19 episode dan tanpa 20 episode. 45° kiri dan 45° kanan masing-masing meningkat tiga kali, masing-masing menjadi 22 dan 23. Penggunaannya akan tercatat di `usage.json` direktori kerja.
5. Produksi juga terus berlanjut. "Parts Extracted" akan menampilkan gambar-gambar kecil dari rambut dan mata yang telah diuji, serta nama-nama yang disusun dalam urutan baru. Karena banyaknya bagian-bagian yang dihasilkan, maka jumlah bagian yang dihasilkan juga berbeda-beda. Menutup dialog tidak akan menghentikan proses. Dengan browser dan URL yang sama, Anda dapat melihat jumlah proses yang telah selesai, nama bagian yang sedang diproses, dan jumlah percobaan setelah memuat ulang. Setelah selesai, tekan tombol "Tampilkan Karakter" untuk menggantinya. Koneksi lain akan tetap ditampilkan.
6. Jika tidak berhasil, klik "Selanjutnya" untuk melanjutkan ke materi yang telah disimpan. Bagian-bagian yang hilang akan diperiksa ulang secara lokal dari kandidat-kandidat sebelumnya dan menggunakan kembali gambar-gambar yang berhasil. Pemeriksaan ini gratis. Jika tidak ada kandidat yang tersedia, biaya API akan dikenakan untuk menghasilkan gambar baru.

Jika Anda memilih 45 derajat kiri dan kanan, setelah semua elemen yang diperlukan untuk bagian depan telah dikumpulkan, wajah miring kiri dan kanan akan digabungkan menjadi satu gambar, termasuk rambut, mata, dan mulut. API akan menambahkan `painted=true` ke pertanyaan pada awal (hanya `preset=human`, default adalah `false`).

Anda memilih 45 derajat , Anda membuat karakter baru . 「てん」 「ろく」 「こと」 「ジン」 Sama seperti itu. `"portraitRig": "keyed-v1"` Gunakan. Mendapatkan secara otomatis titik-titik mata, hidung, mulut, dagu, dan rambut dari bagian depan dan wajah miring dan menyimpannya di `avatar.json` `headTurn`. Perhitungan dan periksa deformasi dilakukan di server, tanpa panggilan API tambahan. Jika tidak ada kesulitan atau kesulitan yang dialami, cobalah untuk memulai ulang proses pengisian. Setelah itu, periksa kembali ke arah yang sama dan periksa kembali ke arah yang sama.

Untuk migrasi, gunakan ZIP yang berisi `parts/turn_head.png` dan `parts/turn_torso_left.png` dan `parts/turn_torso_right.png` di sebelah kiri dan kanan. `layers-v1` yang ada juga dapat dimuat. 「こと」 dan 「ジン」 memiliki telinga kucing yang dapat digerakkan secara terpisah oleh `earL` dan `earR`.

Proses ini dilakukan secara bertahap, satu per satu. Materi, masukan, log, dan hasil tes tetap di `work/generation/generated-…/`. Karakter-karakternya sudah ada . `server/assets/generated-…/` Setiap pengguna dapat memilih server mana yang akan digunakan. Tidak ada kode sumber, gambar, atau teks yang dipublikasikan.

[Aku akan memeriksanya dan memperbaiki.](guide.md#inspect)

### Gunakan Lapisan yang Disembunyikan (tanpa biaya)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` adalah setting untuk menutupi leher dan pakaian sesuai dengan bentuk kerah "Akari". `--sleeve-seams 308 652` memisahkan lengan kiri dan lengan kanan yang digambarkan pada tubuh, mencegah mereka ditampilkan dalam lapisan ganda dengan lengan. Nilai-nilai ini tidak akan ditransfer ke bahan lain, dan hanya digunakan jika diperlukan.

Contoh ini dapat digunakan jika Anda memiliki `work/akari/`. Hasil konversi akan dihasilkan ke `work/akari-preview/` untuk melindungi konten yang telah disesuaikan. `work/akari/` adalah data kerja lokal. Pengguna dapat memilih untuk menyimpan semua atau sebagian data yang ditransfer. Pada saat itu, hanya menggunakan bahan-bahan yang sudah diproses. Hasilnya adalah `report.json`, dan hasilnya adalah `preview/`. Konversi akan memperbarui berkas output dengan nama yang sama.

### Generasi Baru (Dibayar)

Apa yang Anda inginkan dari saya? `--preset human --image-size 2K --aspect-ratio 9:16` - Ya, itu. Sebuah lukisan yang menggambarkan seluruh tubuhnya dari depan. Pada bagian atas, hanya terdapat pakaian dan sepatu yang tidak terlihat. Pada pukul 09.00, para peserta diminta untuk mengisi formulir pendaftaran yang telah disediakan oleh panitia, dan setelah itu akan dilaksanakan pengumuman pemenang. Jika Anda ingin menampilkan seluruh tubuh, gunakan "seluruh tubuh" dari Viewer atau `setView({ preset: "full" })` dari SDK. Perbedaan ini dapat didefinisikan secara terpisah.

Jika Anda ingin membuat bagian atas dari karakter konvensional, masukkan `--aspect-ratio 1:1`. Jika Anda menggunakan kembali master persegi yang telah disimpan, proporsi standar akan dipilih secara otomatis dan diubah menjadi 960 × 1280 seperti biasa. Jika Anda mengubah konfigurasi, gunakan direktori kerja baru untuk menghindari campur tangan pada bagian yang sudah ada.

Tetapkan kunci Gemini API ke variabel lingkungan `GEMINI_API_KEY` atau `GOOGLE_API_KEY`. Jika diset ke `.env` root, ini akan dimuat sebagai berikut. Hapus `--env-file .env` jika diset langsung ke variabel lingkungan. Gambar dan instruksi akan dikirim ke API Google. Periksa [Tarif](https://ai.google.dev/gemini-api/docs/pricing) dan [API Penciptaan Gambar](https://ai.google.dev/gemini-api/docs/image-generation) terlebih dahulu. Percobaan ini juga dinilai menguntungkan.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Pada pukul 09.00 WIB, 16 orang yang tergabung dalam kelompok ini akan diminta untuk mengisi formulir pendaftaran yang disediakan di halaman utama situs. Jika Anda ingin menggabungkan penciptaan baru dengan penciptaan yang sudah ada, masukkan `generate` ke `--steps master,parts,variants,turns,check`. `--painted` juga diperlukan untuk konversi.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Jika terjadi kegagalan, perintah yang sama akan dijalankan lagi. Gambar-gambar yang ada akan diabaikan, dan bagian-bagian yang hilang akan diperiksa kembali untuk calon `attempts/`, kecuali gambar yang lebih tua dari sumber ekstraksi. Jika Anda ingin membuat gambar lain, Anda harus menentukan direktori kerja yang berbeda. `--force` akan menciptakan kembali output yang ada dari proses yang dipilih, tanpa memeriksa ulang kandidat. `--only` mengecilkan lapisan ekstraksi, sehingga `--steps` juga digunakan untuk mempertahankan lapisan induk.

<a id="packaging"></a>

## Membuat Distribusi

[release.json](../../../release.json) di bawah repositori mengendalikan karakter yang disertakan dengan versi produk dan server.

- Setelah Anda memperbarui `version`, `--sync` di bawah ini akan menyensor versi Rust, TypeScript SDK, Python generator tool, berkas kunci, dan contoh pemasangan. Versi AVF1 dan versi format materi dikelola secara terpisah.
- Untuk `characters`, nama direktori yang tepat di bawah `server/assets/` akan ditampilkan. Silakan tambahkan bagian `avatar.json`, `preview.png`, dan referensi PNG dari distribusi Anda ke Git. Materi lokal yang tidak termasuk dalam konfigurasi akan ditampilkan di akhir daftar dan tidak akan masuk ke dalam distribusi.
- Jika Anda membangun ulang server, urutan baru akan ditunjukkan. Tgz dari TypeScript SDK berisi WASM, dan bahan-bahannya dinyatakan secara terpisah.

Linux Contohnya adalah × 86.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

Nama arsip adalah `shigusa-v<version>-<platform>.tar.gz` (Windows adalah `.zip`). Versi dapat ditemukan di `shigusa --version`, header viewer, dan `hello.version` dari SDK.

### Distribusikan ke GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml) melakukan build dan tes dengan push, pull request, dan manual execution. Sebuah rilis hanya akan dibuat jika Anda mendorong tag `vX.Y.Z` yang sesuai dengan versi `release.json`.

1. Memperbarui versi `release.json` dan menjalankan `python3 tools/release.py --sync`. Periksa perbedaan, commit perubahan, dan push ke `master`.
2. Perintah berikut akan dijalankan pada commit yang akan didistribusikan. Jika Anda ingin mengirimkan pesan, masukkan alamat email Anda.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [Daftar Pembangunan](https://github.com/w-okada/shigusa/actions/workflows/build.yml) akan memeriksa keberhasilan pekerjaan `release` dan membuka [Versi terbaru](https://github.com/w-okada/shigusa/releases/latest).

Setelah semua lima jenis server dan SDK melewati tes, hasil dari build yang sama akan terdaftar dengan nama berkas tetap. README `releases/latest/download/…` Tidak ada versi terbaru yang dirilis, dan tidak ada versi baru yang akan dirilis. Setiap rilis juga berisi `SHA256SUMS` yang mencatat 6 berkas SHA-256.

<a id="tests"></a>

## Aku akan memeriksa.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Berikutnya, jalankan dengan server lokal dijalankan. Semua tes otomatis tidak memanggil API penciptaan.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Jika Anda menggunakan Chromium yang sudah ada, Anda dapat menetapkan jalan ke berkas yang dapat dieksekusi ke `CHROMIUM`. Gambar operasi akan dikeluarkan ke `work/browser/`. Untuk memperbarui gambar dasar, `server/` akan menjalankan `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` setelah mengkonfirmasi perubahan yang diinginkan.
