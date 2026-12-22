# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · Bahasa Melayu · [বাংলা](../bn/sdk.md)

SDK TypeScript yang sama untuk penyampaian WebSocket dan melukis setempat oleh WebAssembly (WASM). Pakej ESM untuk Node.js 22 atau lebih tinggi dan pelayar yang serasi dengan Modul Pekerja. Termasuk definisi jenis dan WASM, tiada ketergantungan npm tambahan pada masa laksana.

## Bendung dalam Aplikasi

Jalankan [Muat turun versi terkini dari GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) dan letakkan `shigusa-client.tgz` di lokasi yang sama dengan `package.json` aplikasi. Tiada pengekstrakan atau pemasangan Rust diperlukan.

```sh
npm install ./shigusa-client.tgz
```

### Untuk membina pakej dari sumber

Pastikan anda mempunyai Rust dan Node.js 22 atau lebih, dan jalankan dalam repositori Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Salin `shigusa-client-0.3.1.tgz` yang dihasilkan ke dalam projek aplikasi dan pasangkannya di sisi aplikasi. Tidak perlukan pengumuman kepada pendaftaran npm.

```sh
npm install ./shigusa-client-0.3.1.tgz
```

Jika anda mengembangkan pada mesin yang sama, jalankan `npm ci && npm run build` di sisi SDK dan `npm install /path/to/shigusa/sdk/typescript` di sisi aplikasi. Bina semula SDK selepas mengubah sumber.

<a id="wasm"></a>

## Lukisan setempat WASM

Salin `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` yang disertakan ke `assets/ito/` aplikasi. Tgz SDK tidak mengandungi bahan karakter.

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

- Laluan relatif Node.js adalah piawai direktori kerja bagi proses. Anda juga boleh nyatakan URL `file:` dan URL HTTP( S).
- Pelungsur akan menyelesaikan URL bahan berdasarkan halaman yang dibekalkan. Untuk penyebaran statik, letakkan `dist/` seperti sedia ada dan import dari `./dist/index.js`. Sila masukkan `worker.js` dan `shigusa.wasm` juga. WASM di lokasi lain boleh dinyatakan sebagai `wasmUrl`. Sila perhatikan kawasan awam kerana pelayar akan memuatkan PNG.
- `assets` menyatakan direktori yang mengandungi `avatar.json`. Nama direktori yang berakhir dengan ID. Jika lebih daripada satu, masukkan `assets: { ito: "./assets/ito", other: "./assets/other" }` dan pilih `character` atau `setCharacter()`. Semua bahan akan dimuatkan semasa sambungan, jadi `timeoutMs` akan disesuaikan jika ia besar.
- `url` dari WebSocket diabaikan. Setiap klien akan memulakan satu pekerja khusus dan keluar pada `close()`. WASM adalah `threads: 1` dan `simd: false` tetap. `processCpuPercent` adalah `null`. JPEG menggunakan pengekod jpeg Rust dan versi asli menggunakan libjpeg-turbo, jadi hasil pemampatan akan berbeza.

## Video dan Operasi

Mulakan pelayan untuk WebSocket. `backend: "websocket"` boleh diabaikan.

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

### Pergerakan muka dan badan.

Dalam mod manual, anda boleh nyatakan `headYaw` dan `bodyYaw` secara berasingan. Kedua- duanya adalah `-1` di sebelah kiri skrin, `0` di depan dan `1` di sebelah kanan skrin. Setiap nilai ditakrifkan oleh satu muka depan. Sebagai contoh, untuk mengembalikan badan ke kanan dan hanya muka ke depan, panggil `avatar.setParam("headYaw", 0)`. Anda boleh gunakan kening automatik, ekspresi muka, bentuk muka dan sinkronisasi bibir `mouthOpen` semasa putaran.

`hello.hasPaintedViews` menunjukkan sama ada anda mempunyai bahan untuk 45° kiri dan kanan. Aksara yang sepadan akan mempunyai `hello.view.painted` sebagai keadaan asal dan `true` sebagai keadaan akhir, dengan sudut maksimum 45 darjah. Jika tidak serasi, `painted: true` akan dihantar tetapi `false` akan kekal, dengan maksimum 21 darjah bagi bahagian atas muka. Anda boleh ubah had muka atas untuk setiap aksara. `hello.params.find(p => p.id === "headYaw")?.maxDegrees` boleh mendapatkan had atas dalam darjah. Pelayan lama akan mengabaikan medan ini. Dalam mod demo, arah akan dikawal secara automatik.

Ini akan menukar semua aksara `avatar.setView({ painted: false })` ke lukisan biasa. Had atas bagi muka adalah 21 darjah (jika seting aksara lebih kecil daripada ini). Objek mewakili orientasi dengan lebar dan kedudukan, `maxDegrees` dari `bodyYaw` diabaikan. Dapatkan had atas selepas beralih ke `onHello`. Kembalikan ke lukisan piawai pada `painted: true`. Apabila anda nyatakan `preset`, anda perlu tetapkannya sebagai `avatar.setView({ preset: "face", painted: false })` untuk meneruskan lukisan biasa, kerana jika `painted` dihapuskan, ia akan kembali ke nilai asal bagi setiap aksara.

Apabila `painted` dihidupkan dan `hello.hasPaintedViews === true` diaktifkan, `full`, `portrait` dan `face` boleh menggunakan 45 darjah ke kiri dan ke hadapan. Dalam `layers-v1` lama, asas muka dan badan digabungkan secara berasingan. Untuk WASM, pastikan anda juga menyediakan `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png` dan `parts/turn_torso_right.png`.

`keyed-v1` bagi watak baru yang dihasilkan dengan memilih 45 darjah kiri dan kanan akan menggunakan `parts/turn_head.png`, `parts/turn_torso_left.png` dan `parts/turn_torso_right.png` yang merangkumi kedua- dua muka miring. WASM, kongsi tiga fail ini dan simpan `headTurn` dari `avatar.json`.

「いと」 yang disertakan menggunakan lukisan tersendiri. Gunakan lukisan asal untuk berjalan dan bergerak. Apabila anda melihat seluruh badan atau zum keluar ke pinggang, ia akan menggunakan lukisan keseluruhan 45 darjah di kiri dan kanan untuk melukis hingga ke hujung skirt, lutut dan tepi kasut, sesuai dengan orientasi badan. Ke arah kamera. Apabila anda menukar paparan bahagian, bahagian depan akan dilukis dengan membengkokkan dan mengekalkan had sudut atas. Jika anda menggunakan WASM, tambahkan `preview.png`, `parts/turn_left.png` dan `parts/turn_right.png`, dan jika anda menggunakan `ito-v2`, tambahkan `parts/turn_full_left.png` dan `parts/turn_full_right.png`.

### Pemilik dan Masa Bingkai

- `frame.payload` adalah `Uint8Array` kecuali pengepala AVF1. Semua pendengar akan merujuk data yang sama. Perlakukan sebagai baca- sahaja. `payload.buffer` boleh mengandungi pengepala.
- Gunakan API jika anda memerlukan ofset 0 di depan atau `frame.copyPayload()` untuk menyerahkan pemilikan. I420 mempunyai Y, U, dan V berbaris tanpa ruang dan panjang `width * height * 3 / 2`. Ini adalah satu imej yang boleh dinyahkodkan secara berasingan dalam JPEG.
- `frameId` dan `timestampUs` adalah `bigint`. Nombor bermula dengan 1 untuk setiap sambungan, dan boleh hilang disebabkan oleh kegagalan atau perubahan konfigurasi. Masa adalah jam meningkat monotonik (µs) apabila pelayan atau pekerja mula melukis. Set semula kriteria perbezaan apabila disambungkan semula.
- Penukaran WebRTC ke bingkai video, pengurusan trek, penyegerakan dengan audio dan pemprosesan sekatan akan dilaksanakan oleh aplikasi yang mengimport SDK. Saiz video akan diambil dari setiap bingkai.
- Anda hanya boleh mengimport `parseAvf1(packet)` jika anda menerimanya dalam WebSocket anda sendiri. Argumen adalah `ArrayBuffer` atau `Uint8Array` (termasuk Penimbal Node.js). Hantar pengecualian untuk pengepala atau saiz yang tidak sah.

## Sambungan dan Pemberitahuan

| API | Aksi |
| --- | --- |
| `new ShigusaClient(options?)` | URL piawai adalah `ws://127.0.0.1:8090/ws`. Susunan keutamaan format adalah `format`, URL pertanyaan, JPEG default pelayan. Tetapkan ID `character` dan tetapan video tahap atas secara rawak. |
| `await connect()` | Tunggu untuk hello dari karakter yang dipilih dan imej pertama yang sepadan dengan format dan saiz yang dinyatakan, kemudian kembalikan `Hello`. Langganan video utama sebelum sambungan, jika perlu. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Sebahagian kemaskini. Menunggu bingkai yang sepadan dengan bentuk dan saiz yang diubah. Tidak dapat mengesahkan fps, kualiti dan lain- lain dengan AVF1, jadi tiada jaminan kesempurnaan. |
| `await setCharacter(id)` | Tunggu untuk hello dan video selepas pilihan, kembalikan `Hello`. Kembalikan hello semasa tanpa memilih semula jika ID sama. |
| `connected` / `hello` | Maklumat terakhir yang diperoleh mengenai watak sasaran, sama ada ia bersedia untuk disambungkan. Hello tidak menunjukkan nilai semasa bagi semua operasi. |
| `onHello` / `onStats` / `onWalk` | Maklumat tentang watak yang dipilih, dikira setiap satu saat, dan status berjalan. Hello. |
| `onFrame` | Panggil setiap bingkai. Semasa memproses janji yang dikembalikan oleh penerima, hanya satu yang terkini disediakan untuk penerima itu. |
| `droppedFrames` | Bilangan yang digantikan semasa menunggu proses. Mulakan setiap sambungan dengan jumlah semua langganan. Pelayan atau pekerja telah merosakkan `stats.dropped`. |
| `onError` / `onDisconnect` | Ralat penghuraian, ralat langganan dan sambungan yang tidak diingini. Gagal untuk mengubah sambungan atau konfigurasi akan mengendalikan penolakan janji, sama ada oleh panggilan atau tidak. |
| `close()` | Batal proses dan cubaan semula yang sedang menunggu dan sambung. Anda boleh menggunakan instans yang sama untuk menyambung semula secara manual. |

Setiap `on…(listener)` mengembalikan fungsi nyahlangganan. Langganan akan berterusan selepas sambungan semula. Jangan henti proses aplikasi yang sedang berjalan.

Tunggu sambungan, perubahan konfigurasi dan pilihan aksara satu demi satu. Nilai piawai untuk `timeoutMs` adalah 5, 000 ms setiap. Tutup sambungan yang tidak disahkan apabila tamat masa. Tetapan video adalah julat genap lebar dan tinggi 64 hingga 2048, fps 1 hingga 120, threads 1 hingga 32, maxError 0 hingga 4, jpegQuality 1 hingga 100, simd adalah benar- palsu.

`reconnect: true` akan cuba lagi selepas sambungan awal yang berjaya, dengan masa tunggu yang digandakan dari 250 ms hingga maksimum 5 saat jika sambungan tidak dijangka berlaku. Piawai adalah dimatikan. Kembalikan ralat kepada aplikasi apabila sambungan pertama gagal. Apabila disambungkan semula, tetapan watak dan video akan diset semula dan operasi terakhir yang dihantar akan dipulihkan. Jangan ulangi pergerakan ke hadapan, lokasi berjalan, atau masa animasi.

## Operasi

Guna selepas sambungan selesai. ID tidak sah atau nilai luar julat akan menyebabkan pengecualian sebelum dihantar. Pelayan tidak mengembalikan jawapan kejayaan bagi setiap operasi.

| Kaedah | Penggunaan |
| --- | --- |
| `setMode("manual")` | `pointer` (piawai), `manual`, `demo`. Manual apabila bot menetapkan orientasi wajah, dll. |
| `setPointer(0.3, -0.2)` | x dan y masing-masing adalah -1 dan 1. Kanan, atas, betul. |
| `setView({ preset: "portrait" })` | `full` (seluruh badan), `portrait` (potret), `face` (wajah). `portrait` pada sambungan dan togol aksara. Pemilihan semula akan menetapkan semula penyelarasan halus. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Selaraskan sudut bagi pemilihan ke standard. Zum adalah 0. 2 hingga 4, panX dan panY adalah - 2 hingga 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Kemas kini sebahagian tindakan automatik. Manual juga berfungsi. |
| `setExpression("smile")` | Pilih dari `hello.expressions`. |
| `setMouthShape("rest")` | Pilih dari `hello.mouthShapes`. Untuk muka dan ekspresi, seting mulut yang ditetapkan kemudian akan diberi keutamaan. |
| `setParam("mouthOpen", 0.5)` | Guna ID dan julat `hello.params`. Jika anda ingin mengekalkan sudut mulut, ubah hanya bukaan. |
| `setPart("hair_back", false)` | ID `hello.parts` dan nilai nyata/ palsu untuk dipaparkan. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Jika `hello.canWalkInPlace` atau `hello.canWalk` adalah benar, berjalan, henti dan reset boleh digunakan. Operasi manual forward dan footer memerlukan `hello.canWalk`. Kelajuan 0.5 hingga 1.8, kelancaran 0 hingga 1. |
| `reset()` | Mulakan peralihan manual, praset dan berjalan. Seting pandangan, mod, paparan bahagian dan tindakan automatik dijaga. |

## Pembangunan dan Ujian

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

Ujian pelayan sebenar memilih aksara yang ada pada sambungan dalam sesi anda. Tiada API dijana.

`test:parity` adalah saiz output yang berbeza dengan tiga sudut, dan ia membandingkan bait I420 dengan pose manual. `bench` mengukur WASM, dan `SHIGUSA_URL` mengukur versi asli. Sila daftarkan 「いと」 yang disertakan dengan ID asal pada pelayan. Untuk mengesahkan pelayar, jalankan `uv run ../../tools/verification/wasm.py` selepas `uv run --with playwright playwright install chromium`.

<a id="measurements"></a>

### Pemeriksaan

Linux x64, Core i9- 14900KF, Node.js 24. 22. 1, disertakan 「いと」, penuh, demo, 648 × 864, 30 fps, lukis 1 benih, JPEG kualiti 85. Rata- rata selama kira- kira 3 saat, tidak termasuk masa selepas permulaan. Masa pemprosesan adalah jumlah transformasi, render dan pengekodan, tidak termasuk pemindahan atau pemprosesan aplikasi.

| Runtime | I420 | JPEG |
| --- | ---: | ---: |
| Native (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Dengan Chromium 158 pada mesin yang sama, WASM I420 adalah 9. 14 ms (30. 2 fps) dan JPEG adalah 12. 55 ms (30. 0 fps) selepas kira- kira satu saat selepas pemanasan. Nilai ini bergantung kepada CPU, pelayar, bahan dan bilangan operasi serentak.
