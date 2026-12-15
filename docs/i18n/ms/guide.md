# Panduan pengguna Shigusa

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · [Español](../es/guide.md) · [Português (Brasil)](../pt-BR/guide.md) · [Français](../fr/guide.md) · [Deutsch](../de/guide.md) · [Italiano](../it/guide.md) · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · [Bahasa Indonesia](../id/guide.md) · Bahasa Melayu · [বাংলা](../bn/guide.md)

[Muat turun dan mulakan](README.md) · [Cipta aksara](#setup) · [Baiki](#inspect) · [Penyelesaian Masalah](#troubleshooting)

## Pilih Aksara

Pelihat bermula dengan 「いと」. Pilih aksara lain dalam panel kawalan. Pilih nama di bawah untuk melihat pralihat badan penuh. Guna menu bahasa di atas untuk menukar antaramuka tanpa mengganggu strim.

| Putaran Maksimum | Aksara |
| --- | --- |
| Maksimum 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Maksimum 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Pindah muka dan badan

- **Ikut penuding** menukar kepala ke arah penunjuk tetikus anda.
- **Demo** memainkan ekspresi dan pergerakan dalam perbualan.
- **Manual** membolehkan anda menukar wajah dan badan secara berasingan. Guna Kiri, Depan atau Kanan untuk putar kedua-duanya bersama. Menyesuaikan suis arah ke mod manual.
- Dengan 「こと」 dan 「ジン」, gunakan slider untuk pindahkan setiap telinga kucing. Mengubah ekspresi juga menggerakkan telinga.

Aksara dengan aset yang diperlukan bermula dengan putaran 45° dihidupkan. Lumpuhkan pilihan ini untuk mengurangkan penggunaan CPU dan hadkan pusingan kepala ke 21° pada setiap sisi.

### Bingkaian

Pilih Full body, Portrait atau Face. Lalai adalah Potret. Gunakan penyelarasan halus untuk menukar zum dan kedudukan.

### Kawalan Tetikus

Kawalan tetikus hanya mempengaruhi jubin di bawah penuding.

| Input | Tindakan |
| --- | --- |
| Roda Tetikus | Zum sekeliling penuding. |
| Seret kanan | Pindah imej. |
| Klik Kiri | Papar ungkapan rawak selama kira-kira tiga saat, kemudian pulihkan ungkapan yang dipilih. Lalai adalah Neutral. |

Pilih praset bingkai semula untuk menetapkan semula zum dan kedudukan semua aksara.

### Berjalan

Pilih Tubuh Penuh untuk melihat kaki.

- **Berjalan di tempat** berterusan sehingga anda tekan Hentikan.
- **Pergi ke hadapan (langkah 6)** menggerakkan watak ke arah anda. Tekan sekali lagi untuk mengulangi dari awal.
- **Berhenti** menyimpan aksara di tempatnya. Pilih Reset kedudukan untuk kembali ke titik permulaan.

Selaraskan langkah dari piawai ke fleksibel dan kelajuan dari 0.5 ke 1.8 kali normal. Karakter badan atas menunjukkan lengan bergoyang dan gerakan menegak.

### Papar Aksara Berbilang

Pilih Tambah Paparan. Pelihat menyusun jubin untuk sesuai dengan skrin. Pilih aksara pada bahagian atas setiap jubin. Butang tutup membuang jubin itu dan menutup sambungannya. Sekurang-kurangnya satu jubin tetap terbuka.

- Sempadan hijau menandakan jubin yang dipilih. Pemilihan aksara, muat turun dan statistik strim terpakai pada jubin itu.
- Seting bingkaian, ungkapan, berjalan dan aliran terpakai kepada semua jubin. Kawalan telinga dan kaki hanya mempengaruhi aksara serasi.
- Setiap jubin mempunyai sambungan WebSocket sendiri. Kurangkan resolusi atau kadar bingkai jika prestasi menurun.

<a id="transfer"></a>

### Muat turun dan muat naik aksara

1. Pilih aksara dan pilih Muat turun untuk menyimpannya sebagai fail ZIP.
2. Pada pelayan destinasi, pilih Muat naik dan pilih fail ZIP tanpa mengekstrak ia. Nama duplikat menerima nombor.
3. Pelihat beralih ke aksara baru. Semua orang di pelayan ini boleh pilihnya.

Pengangkutan percuma. Fail ZIP mengecualikan input asal dan sejarah penjanaan. Had saiz adalah 64 MiB sebelum dan selepas pengekstrakan.

<a id="setup"></a>

## Tetapkan penjanaan aksara

Anda perlukan Python 3.11 atau lebih baru, uv dan kekunci Gemini API. Ikuti langkah ini untuk pelayan yang dimuat turun.

1. Keluarkan [arkib sumber](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Salin folder `tools` di sebelah `shigusa` atau `shigusa.exe`. Semak bahawa `tools/shigusa-gen/` wujud.
2. Cipta fail bernama `.env` di sebelah fail bolehlaksana. Tambah `GEMINI_API_KEY=YOUR_KEY` dengan kunci anda. Langkau langkah ini jika anda telah menetapkan pembolehubah persekitaran `GEMINI_API_KEY` atau `GOOGLE_API_KEY`. Jaga kekunci peribadi dan jangan masukkan ia ke dalam pelihat.
3. [Mula semula pelayan](README.md#start) dan pilih Cipta

Jika anda [jalankan dari sumber](development.md#build), lepaskan langkah salin. Letak `.env` pada akar projek.

### Cipta dari ilustrasi atau teks

**Google menerima imej dan teks anda. Gemini API membayar untuk imej baru dan cubaan semula.** Semak [Harga Gemini API](https://ai.google.dev/gemini-api/docs/pricing) .

1. Pilih Cipta dan masukkan nama dan jenis aksara. Untuk karakter manusia, anda juga boleh benarkan putaran 45°.
2. Muat naik pandangan depan yang menunjukkan keseluruhan watak atau menerangkan penampilan dan pakaian dalam prompt teks.
3. Tinjau input dan kos, kemudian mulakan penjanaan. Pralihat menunjukkan bahagian seperti rambut dan mata sebagai mereka lulus pemeriksaan.
4. Pilih Aksara Paparan. Untuk memeriksa pergerakan, buka Periksa dan Perbaiki.

Perkiraan panggilan penjanaan imej bagi setiap watak manusia, tidak termasuk cubaan semula.

| Input | Paparan depan sahaja | Termasuk putaran 45° |
| --- | --- | --- |
| Ilustrasi | 19 | 22 |
| Teks | 20 | 23 |

Pelayan terus bekerja selepas anda tutup tetingkap. Buka URL yang sama dalam pelayar yang sama untuk memeriksa kemajuan. Jika penjanaan gagal, pilih Teruskan untuk menggunakan semula aset yang disimpan. Periksa calon yang disimpan adalah percuma.

<a id="inspect"></a>

## Periksa dan perbaiki pergerakan

Buka Periksa dan perbaiki dari panel aksara atau selepas penjanaan. Prapapar ini menggunakan sesi terpisah untuk aksara dipilih. Menggerakkan pralihat meninggalkan strim langsung tidak berubah. Akses jauh memerlukan kod penjanaan.

1. Pilih ekspresi, berkelip mata, mulut terbuka, pandangan badan penuh atau berjalan jika disokong. Mainkan animasi atau jeda menggunakan butang slider atau sudut. Aksara dengan putaran 45° mempunyai pandangan 13 termasuk depan dan enam sudut pada setiap sisi.
2. Pilih amaran untuk melihat pergerakan dan sudut yang berkaitan. Periksa garisan, leher, alis, kelopak mata, mulut, pakaian dan berjalan. Juga memeriksa rambut dan ekspresi pada sudut pertengahan.
3. Pilih kaedah pembaikan dan pralihat hasil. Bandingkan kedua-dua versi pada sudut yang sama. Untuk kembali kemudian, buka aksara yang sama dalam pelayar yang sama pada URL yang sama.
4. Simpan sebagai aksara baru untuk menyimpan kedua-dua versi tanpa memulakan semula pelayan. Buang pralihat untuk cuba lagi.

| Kaedah Perbaiki | Kesan |
| --- | --- |
| Laras kedudukan | Pindah leher, mata tertutup, mulut terbuka atau alis secara menegak berbanding lebar muka. |
| Jajarkan muka bersudut | Laras ofset mengufuk secara berasingan dan tetapkan ketinggian berkongsi. |
| Baiki pakaian tumpang | Jajarkan kerah dan butang dengan paparan hadapan dan simpan pewarnaan dari paparan bengkok. |
| Bina semula dari aset yang disimpan | Bina semula dari imej asal dan bahagian. Kira semula tanda aras untuk muka bersudut. |
| Cipta semula satu bahagian (dibayar) | Selepas persetujuan, pelayan menghantar sumber dan imej rujukan ke Google untuk satu panggilan Gemini API. Cukai boleh dikenakan walaupun pemerhatian gagal. Tiada percubaan semula automatik. |

Pemeriksaan automatik dan pembaikan percuma berjalan secara setempat. Pembetulan pakaian, pembinaan semula dan regenerasi memerlukan alat generasi. Pembinaan semula dan regenerasi juga memerlukan aset asal dan sejarah generasi dan reset penyelarasan manual. Import ZIP tidak mempunyai sejarah ini. Pelihat hanya memaparkan tindakan yang ada. Rekod penggunaan untuk pembaikan berbayar yang dibuang tetap dalam `work/generation/repair-usage/`.

<a id="troubleshooting"></a>

## Penyelesaian Masalah

Untuk mencipta, memperbaiki atau memindahkan aksara dari peranti lain, gunakan kod penjanaan dalam `work/generation/access-code.txt` pada pelayan. Kod ini membenarkan operasi berbayar. Hanya berkongsi dengan orang yang dipercayai.

| Masalah | Apa untuk diperiksa |
| --- | --- |
| Tidak dapat membuka pelihat | Biarkan terminal terbuka dan periksa URL yang dipaparkan. Jika port 8090 sibuk, tambah `--port 8091` ke arahan dan buka [pelihat](http://127.0.0.1:8091/). |
| Tidak dapat mencari `assets` | Ekstrak arkib dalaman juga. Kekalkan fail bolehlaksana di sebelah `assets`. |
| Cipta tidak tersedia | Semak [arahan setup](#setup) dan mulakan semula pelayan. |
| Kod penjanaan diperlukan | Buka `http://127.0.0.1:8090/` pada pelayan sendiri atau tanya pentadbir untuk kod bila menyambung jauh. |
| Animasi perlahan | Kurangkan resolusi atau bilangan jubin. |

[Sambung dari peranti lain](development.md#lan) · [Kembali ke README](README.md)
