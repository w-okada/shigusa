# Shigusa Panduan Pembangunan

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · Bahasa Melayu · [বাংলা](../bn/development.md)

[Muat turun](README.md) · [Panduan Operasi](guide.md) · [SDK](#typescript) · [Generasi](#create) · [Distribusi](#packaging) · [Sahkan](#tests)

<a id="build"></a>

## Mulakan dari sumber

Jalankan dari root projek.

Disahkan pada Rust 1. 96. Binaan memerlukan CMake dan pengkompil C untuk mengkompil libjpeg- turbo. Pada × 86 / × 86- 64, memasang NASM sebelum binaan akan mengaktifkan optimasi SIMD JPEG. Kekunci Python dan API tidak diperlukan jika anda hanya mahu alih aksara yang sepadan.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Buka [http://localhost:8090/](http://localhost:8090/). Mula- mula ikut penunjuk. "Demo" membolehkan anda menguji pergerakan perbualan, dan "Manual" membolehkan anda menguji operasi parameter. Matikan "Bernafas" untuk menukar nafas secara manual.

## Konfigurasi Projek

Shigusa adalah sistem pemasangan yang membolehkan anda mencipta avatar 2D dari imej atau teks dan menjalankannya dalam pelayar. Terdapat dua cara untuk menjalankan enjin render Rust: sebagai pelayan dan dibekalkan ke WebSocket, atau sebagai WebAssembly (WASM) dalam pelayar atau pekerja Node.js. Konfigurasi pelayar piawai adalah JPEG (kualiti 85). Anda juga boleh memilih I420 RAW tidak dimampatkan untuk pemprosesan video.

| Direktori | Kandungan |
| --- | --- |
| [core/](../../../core/) | Pustaka Umum `shigusa-core`. Bahan, animasi, lukisan, operasi, I420 dan AVF1 |
| [wasm/](../../../wasm/) | `shigusa-wasm` untuk dilaksanakan dalam Worker SDK. JPEG dimampatkan dengan Rust |
| [server/](../../../server/) | Fail boleh laksana Rust, `shigusa`, pelihat, bahan karakter, ujian lukisan |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 Dapatkan video dan kawalan avatar dari aplikasi |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python, pakej `shigusa_gen`. Cipta, periksa dan ubahsuai bahan |
| [tools/verification/](../../../tools/verification/) | Periksa pelayan dan pelayar |
| [docs/sdk.html](../../sdk.html?lang=ms) | Panduan SDK TypeScript. Prosedur import, contoh laksana, rujukan API |
| `work/` | Menjana data dan log. Cipta pada masa jalankan, diketepikan dari pengurusan Git |

## Paparan dan Bahan

"Orientasi Wajah dan Tubuh" akan beralih ke mod manual. "Ke kiri", "Depan" atau "Ke kanan" akan memutar wajah dan bahagian atas badan bersama- sama, dan anda boleh menyesuaikan sudut masing- masing dengan dua slider. Pemilihan ini membolehkan anda mengalihkan muka sehingga 45 darjah untuk orang yang mempunyai bahan di sebelah kiri dan kanan, dan sehingga 21 darjah untuk orang yang hanya mempunyai bahan di depan. Anda boleh gunakan kelopak mata, wajah dan muka semasa putaran. Jika beberapa orang mempunyai sudut muka maksimum yang berbeza, paparkan nisbah kepada had atas masing- masing.

**Potret** adalah sudut paparan pada sambungan pertama dan ketika menukar watak dalam paparan tunggal. "Sudut" membolehkan anda togol **Penuh, Potret, Wajah**. Resolusi aliran tidak berubah. "Pelarasan sudut dan parameter" membolehkan anda menyesuaikan pembesaran dan kedudukan, dan memilih sudut yang sama sekali lagi akan menetapkan semula penyelarasan.

**Guna lukisan 45 darjah kiri- kanan** diaktifkan pada mulanya hanya untuk aksara yang sepadan. Jika tiada bahan, ia akan dimatikan dan kelabu. Paparan berbilang- orang memaparkan interaksi antara watak yang dipilih, dan tindakan akan dilaksanakan pada semua yang terlibat. Jika dimatikan, semua watak akan beralih ke lukisan tradisional yang menggunakan bahan depan. Maksimum 21 darjah untuk muka manual, dan kira- kira 17. 9 darjah untuk mengikuti penunjuk. Objek mewakili orientasi dengan mengubah lebar dan kedudukannya, dan pelaris menunjukkan tahap penyimpangan dari - 100% hingga 100%. Jika anda togol sudut, ia akan tetap ditandakan.

Apabila dimatikan, rambut depan akan bertindih dengan keriting, dan bagi watak yang mempunyai rambut di sebelah kiri dan kanan yang sampai ke dagu, ia akan mengurangkan jarak antara rambut dan telinga. Rambut pendek dan telinga kucing tidak termasuk. Faktor kedalaman muka adalah 0. 45 sebagai piawai dan 0. 43 untuk 「いと」. `tuning.classicYawHeight` (0- 1) dari `avatar.json` hanya boleh disesuaikan apabila dimatikan. Mengurangkan nilai ini akan mengurangkan pergerakan mata dan hidung apabila wajah digerakkan. Jika dibuang, `tuning.yawHeight` yang dinyatakan akan diutamakan berbanding piawai.

Apabila diaktifkan, 「いと」 akan melengkapkan imej asal depan dan kiri dan kanan pada setiap sudut bagi keseluruhan badan, potret dan muka. Gunakan lukisan asal untuk berjalan dan bergerak. Apabila anda melihat seluruh badan atau zum keluar ke pinggang, ia akan menggunakan lukisan keseluruhan 45 darjah di kiri dan kanan untuk melukis hingga ke hujung skirt, lutut dan tepi kasut, sesuai dengan orientasi badan. Ke arah kamera. Apabila anda menukar paparan bahagian, bahagian depan akan dilukis dengan membengkokkan dan mengekalkan had sudut atas.

Lukisan 「いと」 menggunakan titik sepadan khusus dan `avatar.json` menggunakan `"portraitRig": "ito-v2"`. Sila letakkan `preview.png` asal dan `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png` dan `parts/turn_full_right.png` bersama- sama. `ito-v1` lama juga boleh dimuatkan dengan lukisan tradisional. Dimasukkan dalam ZIP aksara Jika anda memulakan pelihat dengan aksara yang sesuai, bilangan benang akan ditetapkan kepada maksimum 4, bergantung kepada bilangan inti logik pelayan.

Orang yang mempunyai telinga kiri dan kanan sebagai bahagian terpisah di atas kepalanya akan dikira secara automatik berdasarkan kedudukan dan saiz telinga semasa membaca. Aksara yang sepadan dengan "Telinga Kucing" boleh diturunkan atau dinaikkan dengan menggunakan pelarik di sebelah kiri dan kanan "Telinga Kucing". Telinganya naik dengan senyuman dan keajaiban, turun dengan kesedihan dan kemarahan, dan hanya satu telinga yang turun dengan berkedip. Jika anda matikan "Getar", getaran telinga dan bunyi- bunyian telinga yang kadang- kadang berlaku apabila kepala anda bergerak akan dihentikan. Telinga yang digambarkan pada rambutnya tidak boleh bergerak.

### Jalan dan kedudukan.

- Jalan kaki keseluruhan menggunakan bahagian kaki kiri dan kanan, atau bahan keseluruhan badan yang memisahkan kaki kiri dan kanan dalam imej badan. Yang terakhir ini menggunakan bahan `fixedFromY` untuk mengira kedudukan kaki dari ruang lutsinar di bawah kaki. Hidupkan/ Matikan operasi kaki jika ia tidak dapat dikesan oleh gaun panjang.
- Jika anda menyokong berjalan seluruh badan, anda boleh selaraskan kaki kiri dan kanan skrin secara berasingan semasa berhenti. 'Depan dan belakang' bergerak ke kanan untuk meletakkan kaki di depan, 'Lutut' bergerak ke kanan untuk membengkokkan lutut dan mengangkat kaki.
- Perjalanan di tempat akan berterusan sehingga anda berhenti. Jika anda menekan 'Maju (6 langkah)', ia akan berjalan dari sudut yang anda tarik sedikit ke hadapan dan berhenti secara automatik. Tekan sekali lagi untuk bermain dari awal. Kelajuan adalah 0.5 hingga 1.8 kali.
- Anda boleh ubah laluan anda antara "Piawai" dan "Lembut" dengan menyelitkan peleret. Anda juga boleh togol dengan butang di kedua- dua hujung. Nilai default bagi paparan adalah "Licin". Kaki di tengah, tangan di belakang dan badan di atas. Lebar langkah ke hadapan dan ke belakang akan berubah dari langkah "ke depan" seterusnya, dan boleh disesuaikan semasa berjalan.
- 'Hentikan' menghentikan berjalan pada kedalaman semasa dan kembali ke kedudukan kaki yang ditetapkan secara manual. "Kembalikan Kedudukan" juga akan menetapkan semula kaki anda dan mengembalikannya ke kedudukan sebelumnya.

Selaraskan kedudukan muka lengkung boleh digunakan dengan `keyed-v1`. Nilai dalam piksel pada imej asas 768 X920.

### ID Aksara Sepadan

Pelayan ini mengandungi 13 objek berikut. Paparan awal adalah 「いと」. Anda boleh togol dari "Aksara".

| Aksara (Pralihat) | Nama Direktori dan ID Aksara |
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

### Hantar dan terima ZIP aksara

ZIP mengandungi `avatar.json`, imej bahagian rujukan dan pralihat. Aksara yang dimuatkan akan disimpan ke `imported-…/` dalam direktori bahan dan boleh digunakan selepas dimulakan semula.

 Anda boleh mendapatkan ZIP melalui `GET /api/characters/<id>` dan menghantar ZIP melalui `POST /api/characters`. `Content-Type` semasa menghantar adalah `application/zip`. Jika berjaya, ia akan mengembalikan JSON yang mengandungi HTTP 201 dan `id` dan `name` baru. Untuk LAN, kedua- duanya menyatakan kod untuk dihasilkan dalam pengepala `X-Avatar-Code`.

<a id="typescript"></a>

### Guna dari aplikasi TypeScript

Anda boleh import [TypeScript SDK](sdk.md) dari Node.js 22 dan ke atas atau aplikasi pelayar. Buka [Panduan SDK TypeScript](../../sdk.html?lang=ms) dalam pelayar untuk contoh dan cara menggunakan setiap kaedah. Jika anda menggunakan [SDK Disebarkan](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), jalankan `npm install ./shigusa-client.tgz` dalam direktori aplikasi. Apabila anda mencipta SDK dari sumber, pastikan anda mempunyai Rust dan Node.js 22 atau lebih, dan jalankan berikut di root repositori.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Salin `shigusa-client-<version>.tgz` yang dihasilkan ke dalam aplikasi dan jalankan `npm install ./shigusa-client-*.tgz` di bahagian aplikasi. Dengan pelayan dimulakan, ESM akan menggunakannya seperti berikut.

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

Default untuk `backend` adalah `"websocket"`. Untuk melukis dengan tangan, ubah pembangun di atas seperti berikut: Sila salin direktori bahan (`avatar.json` dan `parts/`) ke dalam aplikasi.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM membolehkan anda menggunakan API yang sama untuk video dan operasi tanpa perlu memulakan pelayan Shigusa. Lihat juga [Spesifikasi bahan dan prosedur pengukuran.](sdk.md#wasm). Penukaran ke LiveKit, penyampaian dan penyegerakan audio akan dilaksanakan di sisi aplikasi. Guna `frame.copyPayload()` jika anda hanya mahu hantar video dengan ofset awal 0. Lihat juga [Struktur Bingkai AVF1](#avf1).

### Format Saluran dan Kualiti JPEG

Anda boleh togol antara JPEG dan I420 RAW bagi setiap sambungan dengan "Format Penghantaran" dalam "Seting Perkongsian". JPEG boleh selaraskan kualiti dari 1 hingga 100. Nilai yang lebih rendah biasanya akan mengurangkan pemindahan. Anda boleh melihat kesan ini dalam "Kadar Bingkai" dan "Lebar jalur" di bawah video. JPEG memaparkan kanvas 2D, I420 RAW memaparkan WebGL.

Klien luaran akan disambungkan ke `ws://localhost:8090/ws`. Untuk menerima I420 RAW dari mesej binari pertama, nyatakan `ws://localhost:8090/ws?format=i420` di sisi bot. `hello.config` pada sambungan akan memasukkan `format` dan `jpegQuality`. Anda boleh togol untuk menghantar salah satu daripada yang berikut sebagai mesej teks walaupun selepas sambungan.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

Sudut awal WebSocket dan WASM adalah `portrait`. Arahan `snapshot` juga akan menghasilkan potret jika `--preset` dibuang. Sudut WebSocket dinyatakan dalam `{"type":"view","preset":"face"}`. Sokongan untuk `full` (seluruh badan), `portrait` (potret) dan `face` (wajah). Lihat juga [Tetapkan dan selaraskan sudut dalam SDK](../../sdk.html?lang=ms#framing).

<a id="avf1"></a>

#### Struktur Bingkai AVF1

Setiap mesej binari WebSocket mengandungi [Pengepala AVF1 Tersendiri Shigusa](../../../core/src/frame.rs) dan satu video. Semua nilai nombor adalah tanpa tanda, dan nilai berbilang bait adalah Indian Kecil. **Tidak serasi dengan versi 16- bait lama.** Pelihat perlu dimuatkan semula selepas pelayan dikemas kini. Klien luaran mesti beralih dari konfigurasi `compression` lama ke `format`.

| Posisi Byte | Medan | Kandungan |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` adalah I420 RAW, `1` adalah JPEG |
| 5 | HeaderSize | Bilangan bait bagi pengepala. Sekarang `32`. |
| 6〜7 | Flags | Kawasan tempahan. Sekarang `0`. |
| 8〜9 | Width | Lebar dalam piksel |
| 10〜11 | Height | Tinggi dalam piksel |
| 12〜15 | DataSize | Bilangan bait data video tanpa pengepala |
| 16〜23 | FrameId | Nombor bingkai per sambungan bermula dengan 1 |
| 24〜31 | TimestampUs | Nilai dalam mikrosaat bagi jam meningkat monofonik pada permulaan melukis |

Penerima akan memeriksa `HeaderSize >= 32` dan `HeaderSize + DataSize == messageLength` dan membaca video dari kedudukan `HeaderSize`. Bingkai yang telah dihantar mungkin diterima selepas perubahan format atau resolusi. Semak pengepala setiap kali. I420 adalah lebar x tinggi x 3/ 2 bait, disusun tanpa ruang pada Y- U- V. JPEG adalah imej yang boleh dinyahkod secara berasingan.

- `FrameId` akan dikodkan sebelum diletakkan dalam tunggu. Perubahan format, resolusi dan aksara tidak akan mengubah urutan. Bingkai yang rosak akan hilang nombor dan akan kembali ke 1 apabila disambungkan semula.
- `TimestampUs` diukur dari titik permulaan yang sama dalam proses, `CLOCK_MONOTONIC` dalam sistem UNIX dan lain- lain. Ini berbeza dengan masa UNIX yang digunakan untuk tarikh dan masa. Perbandingan masa dengan terminal yang menggunakan jam lain memerlukan penyelarasan. JavaScript boleh membaca kedua- dua nilai 64- bit dalam `DataView.getBigUint64(offset, true)`.
- Pelayan akan menyimpan sehingga dua video dalam baris menunggu untuk dimuatkan, dan jika penuh, ia akan membuang yang tertua. Buang imej- imej lama yang menunggu untuk dihantar apabila mengemas kini maklumat aksara (`hello`). Kekalkan pemberitahuan kawalan dan statistik terpisah dari video. Pelungsur akan meninggalkan satu gambar terkini untuk dilukis.
- `dropped` dalam statistik ialah bilangan kepingan yang dibuang oleh pelayan semasa tempoh pengumpulan, dan `encodeMs` adalah masa purata untuk mencipta bingkai termasuk pengepala. "Interval lukis" bagi pelihat adalah perbezaan masa antara dua bingkai yang diterima terkini dibahagikan dengan perbezaan nombor.

<a id="benchmarks"></a>

### Muatan Sesi Berbilang

Shigusa mengawal pergerakan avatar dan tetapan lukisan bagi setiap sambungan WebSocket. Jika anda memilih watak yang sama, video akan dilukis secara berasingan bagi setiap sambungan.

Diukur dengan Linux x64, Intel Core i9- 14900KF, binaan Shigusa v0. 3. 0 dikeluarkan. Penggunaan CPU dalam jadual ini adalah masa CPU proses pelayan bagi semua sesi dibahagikan dengan masa yang lalu. 1. 0 bermakna anda akan terus menggunakan satu CPU logik.

| Format Output | Bilangan sambungan serentak | Lukis 45 darjah ke kiri dan ke kanan | Matikan (maksimum 21 darjah) | Peratus Pengurangan Muatan Off |
| --- | ---: | ---: | ---: | ---: |
| JPEG (kualiti 85) | 1 | 0. 39 piksel | 0. 28 piksel | Sekitar 29 peratus. |
| JPEG (kualiti 85) | 4 | 1. 10 mata | 0. 84 piksel | Kira-kira 24%. |
| I420 | 1 | 0. 37 piksel | 0. 26 piksel | Kira-kira 30%. |
| I420 | 4 | 1.09 mata | 0. 96 piksel | Sekitar 12%. |

Demo 「いと」 dimainkan pada setiap sambungan dalam Potret, 648 × 864, 30 fps, lukis 1 benih. Sudut adalah had atas orientasi muka. Semasa demonstrasi, wajah akan berubah arah. TypeScript SDK membolehkan anda togol ke OFF pada `avatar.setView({ painted: false })`.

Disambungkan dari Node.js ke WebSocket pada mesin yang sama, menunggu 3 saat selepas semua sambungan selesai, diukur selama 15 saat bagi setiap keadaan. Setiap sambungan menerima kira- kira 30 fps dalam semua keadaan, dan tiada nombor bingkai yang hilang. Pengurangan dikira dari penggunaan CPU sebelum memutar.

Tidak termasuk pemprosesan pihak penerima, penjanaan audio dan beban penghantaran WebRTC. Muatan sebenar bergantung kepada CPU, watak, pergerakan, resolusi dan bilangan benih lukisan.

## Konfigurasi Pelayan

<a id="lan"></a>

### Buka dalam terminal lain

Secara default, semua antaramuka IPv4 akan didengari. Jika 8090 sedang digunakan oleh servis lain, ia akan dimulakan dengan `server/` seperti berikut:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

Buka URL sisi LAN (contohnya `http://192.168.0.3:8091/`) yang dipaparkan dalam log permulaan dari terminal pada LAN yang sama. Jika anda mempunyai beberapa alamat IP, log akan memaparkan alamat laluan default. WebSocket menggunakan hos dan port yang sama. Setiap sambungan mempunyai video dan tetapan yang berasingan.

Anda boleh tentukan alamat IP LAN atau `127.0.0.1` setempat untuk `--host` untuk mengehadkan menunggu. Gunakan dalam rangkaian yang dipercayai kerana tiada pengesahan atau penyulitan untuk aliran video. Dari luar LAN, anda boleh menggunakan sambungan VPN atau SSH sedia ada. Jika anda boleh sambung ke pelayan melalui SSH, jalankan `ssh -N -L 18091:127.0.0.1:8091 user@host` pada terminal anda dan buka `http://127.0.0.1:18091/` semasa sambungan.

### Mulakan sebagai servis pengguna Linux

Jika anda laksanakan yang berikut pada `server/`, ia akan dimulakan sebagai servis sementara `shigusa.service` untuk systemd. Jalankan dengan port 8091 kosong.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

`systemctl --user stop shigusa.service` akan berhenti. Tiada servis sementara dikonfigur untuk automula. Jika anda ingin alih keluar projek, hentikan sebelum anda alih keluar dan ulangi langkah di atas pada lokasi yang anda alih keluar.

### Imej statik dan pengukuran

Jalankan dalam `server/`. Jika `--character` tidak dinyatakan, senarai akan digunakan pada awal. Apabila menggunakan aksara lain, `--character` boleh menyatakan nama direktori di bawah `assets/`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (wajah) dan `bodyYaw` (badan atas) adalah `-1` di sebelah kiri skrin, `0` di depan skrin dan `1` di sebelah kanan skrin. Jika lukisan 45 darjah kiri dan kanan diaktifkan, muka akan berpusing 45 darjah ke kanan dan badan 22. 5 darjah ke kanan dalam contoh di atas. Anda boleh tetapkan sudut maksimum wajah untuk `avatar.json` dalam `tuning.yawDegrees` dari 0 hingga 45 darjah. Untuk bahan depan sahaja, had atas muka adalah lebih kecil daripada seting ini atau 21°.

Arahan terakhir akan menghasilkan `assets/test/` dengan aksara ujian yang digambarkan secara grafik untuk semua peranan. Pelayan akan dimulakan semula selepas ditambah. Opsyen bagi setiap sub- arahan boleh dilihat dalam `--help`.

<a id="create"></a>

## Cipta Karakter

Jalankan sebagai root projek dari sini. Anda memerlukan Python 3. 11 atau lebih tinggi dan uv.

### Cipta dari Pelihat (dibayar)

Temui `tools/shigusa-gen` projek pada permulaan pelayan. Anda boleh gunakan arahan permulaan biasa. `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets` jika anda mahu mula dari direktori kerja anda sendiri. Penjanaan memerlukan Python 3. 11 atau lebih baru, uv, `GEMINI_API_KEY` atau `GOOGLE_API_KEY` sisi pelayan. `.env` di bawah projek akan dimuatkan setiap kali ia dicipta.

1. Buka "+ Cipta" di sebelah "Aksara" dan masukkan nama dan jenis untuk aksara. Karakter baru akan dihasilkan dalam 2K, 9:16, dan makhluk-makhluk akan dihasilkan dalam 2K, 3:4. Untuk menggunakan lukisan 45 darjah kiri- kanan pada watak, pilih "Jika boleh, cipta juga bahan untuk lukisan 45 darjah kiri- kanan". Keadaan awal adalah dimatikan.
2. Pilih atau jatuhkan imej dengan "Dari Peta", atau masukkan gaya, penampilan dan lain- lain lagi dengan "Diminta". Imej statik adalah PNG, JPEG atau WebP (10 MiB, tepi panjang 8192 piksel, sehingga 24 megapiksel) dan teks adalah sehingga 2000 aksara. Imej akan diubah kepada PNG dengan sisi panjang kurang daripada 2048 piksel, dengan orientasi yang betul dan data meta yang dibuang.
3. Kod tidak diperlukan apabila URL lingkaran balik seperti `http://127.0.0.1:8091/` dibuka pada pelayan. Untuk mencipta dan meneruskan dari alamat LAN, masukkan kod untuk mencipta `work/generation/access-code.txt` yang akan dihasilkan secara automatik oleh pelayan. Kekunci API tidak akan dimasukkan ke dalam pelayar. HTTP tidak mengenkripsikan komunikasi, jadi gunakannya untuk LAN dipercayai atau pemindahan SSH.
4. Sila sahkan penghantaran luaran dan bayaran, kemudian klik "Mula Penjanaan". Guna Gemini API untuk mencipta master dan mengekstrak bahagian dalam satu lukisan. Input dan bahan akan dihantar ke Google, dan cubaan semula akan dikenakan bayaran. Penjanaan imej watak tanpa cubaan semula adalah 19 kali dari satu lukisan dan 20 kali dari prompt. 45 darjah ke kiri dan 45 darjah ke kanan masing- masing meningkat tiga kali, menjadikannya 22 dan 23. Penggunaan dicatatkan ke `usage.json` direktori kerja.
5. Semasa penjanaan, sambungan akan disambungkan. "Bahagian yang diekstrak" akan mengandungi imej thumbnail rambut dan mata yang telah diuji dan nama- nama mereka akan disusun dalam susunan baru. Bilangan piksel imej mungkin berbeza dengan jumlah bahagian yang akan dilukis apabila selesai kerana beberapa bahagian akan dipisahkan selepas pengekstrakan. Menutup dialog tidak akan menghentikan pemprosesan. Jika anda menggunakan pelayar dan URL yang sama, anda masih boleh melihat nombor proses yang selesai, nama bahagian yang sedang diproses, dan nombor percubaan selepas memuatkan semula. Klik pada "Tunjukkan Aksara" apabila selesai untuk togol. Sambungan lain akan dipaparkan.
6. Jika gagal, klik "Seterusnya dari" untuk mewarisi bahan yang disimpan. Bahagian yang hilang akan menyemak semula calon terdahulu secara setempat dan menggunakan semula imej yang berjaya. Pemeriksaan semula percuma. Tiada calon yang tersedia, dan anda akan dikenakan bayaran API untuk mencipta imej baru.

Jika anda memilih 45 darjah kiri dan kanan, ia akan mencipta imej satu muka kiri dan kanan, termasuk rambut, mata dan mulut, dan satu badan kiri dan kanan, selepas bahan yang diperlukan untuk bahagian depan telah disediakan. Penjanaan API menambah `painted=true` kepada pertanyaan pada permulaan (`preset=human` sahaja, `false` piawai).

Pilih 45 darjah ke kiri dan ke kanan, dan gunakan `"portraitRig": "keyed-v1"` yang sama seperti 「てん」 「ろく」 「こと」 「ジン」 untuk watak baru yang dicipta. Mendapatkan secara automatik mata, hidung, mulut, rahang dan rambut dari bahagian muka depan dan wajah terbalik dan simpan ke `headTurn` dalam `avatar.json`. Perhitungan dan periksa deformasi dilakukan di dalam pelayan, tiada panggilan API tambahan. Jika orientasi muka dan titik sepadan gagal diuji, cuba lagi untuk memijak muka sebelum meneruskan penjanaan badan. Semasa penjanaan, periksa kontur dan lengkungan di sepanjang laluan kiri dan kanan.

Guna ZIP untuk pemindahan, termasuk `parts/turn_head.png` dan `parts/turn_torso_left.png` dan `parts/turn_torso_right.png` di sebelah kiri. `layers-v1` sedia ada juga boleh dimuatkan. Telinga kucing 「こと」 「ジン」 boleh digerakkan secara berasingan dalam `earL` dan `earR`, walaupun apabila ia miring.

Penjanaan adalah satu per proses pelayan pada satu masa. Bahan, input, log dan hasil ujian akan kekal dalam `work/generation/generated-…/`. Aksara yang siap akan didaftarkan ke `server/assets/generated-…/` secara default dan boleh dipilih oleh semua pengguna pada pelayan yang sama. Jangan paparkan kod penjanaan, imej asal atau teks input.

[Kami akan memeriksa pergerakan dan memperbaiki.](guide.md#inspect)

### Guna lapisan yang disimpan (tanpa bayaran)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` adalah seting untuk melekatkan leher dan pakaian mengikut bentuk kerah "Akari". `--sleeve-seams 308 652` memisahkan lengan kiri dan kanan yang dilukis pada badan, menghalangnya daripada dipaparkan berganda dengan lapisan lengan. Nilai- nilai ini tidak akan digunakan pada bahan lain, dan hanya ditetapkan jika diperlukan untuk bahan tersebut.

Contoh ini berguna jika anda mempunyai `work/akari/`. Outputkan hasil penukaran ke `work/akari-preview/` untuk melindungi kandungan yang dikonfigurasi. `work/akari/` adalah data kerja setempat. Simpan untuk memasukkan ibu, semua ujian, lapisan dan penggunaan. Gunakan hanya bahan yang telah diubahsuai semasa menyampaikan. Hasil ujian akan muncul di `report.json`, dan rekod dan perbezaan di `preview/`. Penukaran akan mengemas kini fail output dengan nama yang sama.

### Cipta Baru (Dibayar)

Piawai untuk watak adalah `--preset human --image-size 2K --aspect-ratio 9:16`. Saya mengesyorkan satu lukisan dari depan. Model akan melengkapkan pakaian dan kasut yang tidak kelihatan dalam input bahagian atas sahaja. Pelakon 9:16 akan ditukar dengan memelihara dimensi piksel lapisan yang dihasilkan, dan paparan awal adalah potret. Untuk memaparkan keseluruhan badan, gunakan "Seluruh Badan" dalam pelihat atau `setView({ preset: "full" })` dalam SDK. Anda boleh tetapkan resolusi aliran secara berasingan.

`--aspect-ratio 1:1` jika anda ingin mencipta bahagian atas watak biasa. Jika anda menggunakan semula master persegi yang disimpan, ia akan memilih secara automatik nisbah aspek standard dan menukarnya ke 960 × 1280. Apabila mengubah konfigurasi, gunakan direktori kerja baru supaya komponen sedia ada tidak bercampur.

Tetapkan kekunci Gemini API kepada variabel persekitaran `GEMINI_API_KEY` atau `GOOGLE_API_KEY`. Jika `.env` ditetapkan kepada root, ia akan dimuatkan seperti berikut. Hapuskan `--env-file .env` jika ia ditetapkan secara langsung dalam variabel persekitaran. Imej dan skrip akan dihantar ke API Google. Sila semak [Jadual](https://ai.google.dev/gemini-api/docs/pricing) dan [API Penjana Imej](https://ai.google.dev/gemini-api/docs/image-generation) sebelum ini. Cubaan semula akan dikenakan bayaran.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Jika anda masih mempunyai direktori penjanaan di depan dengan watak 9: 16, anda hanya boleh menambah bahan 45 darjah ke kiri dan kanan dengan arahan berikut. Jika anda ingin menggabungkan penjanaan baru, masukkan `--steps master,parts,variants,turns,check` untuk `generate`. `--painted` diperlukan untuk penukaran juga.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Jalankan semula arahan yang sama jika ia terhenti. Semak semula calon `attempts/`, imej sedia ada akan diabaikan dan bahagian yang hilang akan dikeluarkan, kecuali imej yang lebih tua daripada sumber ekstrak. Jika anda ingin mencipta imej lain, pastikan anda nyatakan direktori kerja yang berbeza. `--force` akan mencipta semula output yang sedia ada bagi proses yang dipilih, tanpa menyemak semula calon. `--only` mengecilkan lapisan yang diekstrak, jadi `--steps` juga digunakan untuk mengekalkan ibu.

<a id="packaging"></a>

## Cipta Distribusi

[release.json](../../../release.json) di bawah repositori mengurus versi produk dan aksara yang disertakan dengan pelayan.

- Apabila anda menaik taraf dari `version`, versi Rust, TypeScript SDK, Python alat pembinaan, fail kunci dan contoh pemasangan akan disegerakkan dengan `--sync` di bawah. AVF1 dan versi format bahan diurus secara berasingan.
- Untuk `characters`, masukkan nama direktori di bawah `server/assets/` dalam susunan paparan. Sila tambah bahagian PNG `avatar.json`, `preview.png` dan rujukan bagi distribusi anda ke Git. Bahan setempat yang tidak dikonfigurasikan akan dipaparkan di akhir senarai dan tidak akan dimasukkan ke dalam distribusi.
- Bina semula pelayan untuk mencerminkan susunan baru. tgz untuk TypeScript SDK mengandungi WASM, dan bahan- bahan dinyatakan secara berasingan.

Contoh penciptaan Linux x64.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

Nama arkib adalah `shigusa-v<version>-<platform>.tar.gz` (Windows adalah `.zip`). Versi boleh didapatkan dari `shigusa --version`, pengepala pelihat dan `hello.version` SDK.

### Salurkan ke GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml) akan bina dan menguji dengan mendorong ke cabang, permintaan pra, dan manual. Rilis hanya akan dicipta apabila anda menekan tag `vX.Y.Z` yang sepadan dengan versi `release.json`.

1. Kemas kini versi `release.json` dan jalankan `python3 tools/release.py --sync`. Semak perbezaan, commit perubahan dan tolak ke `master`.
2. Jalankan arahan berikut pada commit yang anda ingin kongsi. Masukkan titik perubahan, kerana mesej tag akan menerangkan keluaran.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [Senarai Binaan](https://github.com/w-okada/shigusa/actions/workflows/build.yml) mengesahkan kejayaan kerja `release` dan membuka [Versi Terkini](https://github.com/w-okada/shigusa/releases/latest).

Apabila semua 5 jenis pelayan dan SDK lulus ujian, hasil binaan yang sama akan didaftarkan dengan nama fail tetap. `releases/latest/download/…` dalam README merujuk kepada versi terkini, jadi anda tidak perlu menulis semula setiap rilis. Setiap rilis juga mengandungi `SHA256SUMS` yang mencatatkan 6 fail SHA-256.

<a id="tests"></a>

## Saya akan periksa.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Kemudian, jalankan dengan pelayan setempat dimulakan. Semua ujian automatik tidak memanggil API penjanaan.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Jika anda menggunakan Chromium sedia ada, anda boleh tetapkan laluan fail boleh laksana kepada `CHROMIUM`. Imej operasi akan dikeluarkan ke `work/browser/`. Kemas kini imej piawai akan menjalankan `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` pada `server/` selepas pengesahan visual perubahan yang dikehendaki.
