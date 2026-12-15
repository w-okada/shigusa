# panduan pengguna Shigusa

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · [Español](../es/guide.md) · [Português (Brasil)](../pt-BR/guide.md) · [Français](../fr/guide.md) · [Deutsch](../de/guide.md) · [Italiano](../it/guide.md) · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · Bahasa Indonesia · [Bahasa Melayu](../ms/guide.md) · [বাংলা](../bn/guide.md)

[Muat turun dan mulai](README.md) · [Buat karakter](#setup) · [Perbaiki](#inspect) · [Penyelesaian Masalah](#troubleshooting)

## Pilih karakter

Penonton mulai dengan 「いと」 . Pilih karakter lain di panel kontrol. Pilih nama di bawah ini untuk melihat pratinjau penuh. Gunakan menu bahasa di atas untuk mengubah antarmuka tanpa mengganggu aliran.

| Turn maksimum | Aksara |
| --- | --- |
| Maksimum 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Maksimum 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Gerakkan wajah dan tubuh

- **Ikuti Penunjuk** memutar kepala ke arah penunjuk tetikus Anda.
- **Demo** memainkan ekspresi dan gerakan dari sebuah percakapan.
- **Manual** memungkinkan Anda untuk memutar wajah dan tubuh secara independen. Gunakan Kiri, Depan atau Kanan untuk memutar keduanya bersama-sama. Menyesuaikan switch arah ke mode manual.
- Dengan 「こと」 dan 「ジン」, gunakan slider untuk memindahkan setiap telinga kucing. Mengubah ekspresi juga menggerakkan telinga.

Karakter dengan aset yang dibutuhkan dimulai dengan putaran 45° diaktifkan. Matikan opsi ini untuk mengurangi penggunaan CPU dan membatasi putaran kepala ke 21° di setiap sisi.

### Bingkai

Pilih Full body, Portrait atau Face. Defaultnya adalah Portrait. Gunakan pengaturan halus untuk mengubah zum dan posisi.

### Kendali tetikus

Kontrol tetikus hanya mempengaruhi ubin di bawah kursor.

| Input | Aksi |
| --- | --- |
| Roda tetikus | Zum di sekitar kursor. |
| Seret kanan | Pindah gambar. |
| Klik kiri | Tampilkan ekspresi acak selama sekitar tiga detik, lalu kembalikan ekspresi yang dipilih. Defaultnya adalah Neutral. |

Pilih preset bingkai lagi untuk mereset zoom dan posisi semua karakter.

### Berjalan

Pilih Tubuh Penuh untuk melihat kaki.

- **Jalankan di tempat** berlanjut sampai Anda menekan Stop.
- **Jalankan ke depan (langkah 6)** memindahkan karakter ke arah Anda. Tekan lagi untuk mengulangi dari awal.
- **Berhenti** menjaga karakter di tempat. Pilih Reset posisi untuk kembali ke titik awal.

Atur berjalan dari standar ke fleksibel dan kecepatan dari 0.5 ke 1.8 kali normal. Karakter tubuh bagian atas menunjukkan swing lengan dan gerakan vertikal.

### Tampilkan beberapa karakter

Pilih Tambahkan tampilan. Penonton mengatur ubin untuk cocok dengan layar. Pilih karakter di atas setiap ubin. Tombol tutup menghapus ubin itu dan menutup koneksinya. Setidaknya satu ubin tetap terbuka.

- Garis hijau menandai ubin yang dipilih. Pemilihan karakter, unduhan dan statistik stream berlaku untuk ubin itu.
- Pengaturan bingkai, ekspresi, berjalan dan aliran berlaku untuk semua ubin. Telinga dan kaki kontrol hanya mempengaruhi karakter kompatibel.
- Setiap ubin memiliki koneksi WebSocket sendiri. Kurangi resolusi atau frame rate jika performa menurun.

<a id="transfer"></a>

### Muat turun dan unggah karakter

1. Pilih karakter dan pilih Unduh untuk menyimpannya sebagai berkas ZIP.
2. Di server tujuan, pilih Unggah dan pilih berkas ZIP tanpa mengekstrak. Nama duplikat menerima nomor.
3. Penonton berpindah ke karakter baru. Semua orang di server ini bisa memilihnya.

Transfer gratis. Berkas ZIP mengecualikan masukan asli dan sejarah generasi. Batas ukuran adalah 64 MiB baik sebelum dan setelah ekstraksi.

<a id="setup"></a>

## Atur generasi karakter

Anda membutuhkan Python 3.11 atau lebih baru, uv dan kunci Gemini API. Ikuti langkah ini untuk server yang diunduh.

1. Keluarkan [arsip sumber](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Salin folder `tools` ke `shigusa` atau `shigusa.exe` . Periksa bahwa `tools/shigusa-gen/` ada.
2. Buat berkas bernama `.env` di sebelah executable. Tambahkan `GEMINI_API_KEY=YOUR_KEY` dengan kuncimu. Lepaskan langkah ini jika Anda sudah mengatur variabel lingkungan `GEMINI_API_KEY` atau `GOOGLE_API_KEY`. Jaga kunci pribadi dan jangan pernah masukkan ke dalam viewer.
3. [Mulai ulang server](README.md#start) dan pilih Create.

Jika Anda [jalankan dari sumber](development.md#build), melewatkan langkah salinan. Letakkan `.env` pada root proyek.

### Buat dari ilustrasi atau teks

**Google menerima gambar dan teks Anda. Gemini API dikenakan biaya untuk gambar baru dan percobaan ulang.** Periksa [Harga Gemini API](https://ai.google.dev/gemini-api/docs/pricing) .

1. Pilih Cipta dan masukkan nama karakter dan tipe. Untuk karakter manusia, Anda juga dapat mengaktifkan putaran 45°.
2. Unggah tampilan depan yang menunjukkan seluruh karakter atau deskripsikan penampilan dan pakaian dalam prompt teks.
3. Tinjau masukan dan biaya, kemudian mulai generasi. Pra-lihat menunjukkan bagian seperti rambut dan mata sebagai mereka melewati inspeksi.
4. Pilih View character. Untuk memeriksa pergerakan, buka Periksa dan perbaiki.

Perkiraan panggilan generasi gambar per karakter manusia, tidak termasuk upaya ulang.

| Input | Hanya tampilan depan | Termasuk putaran 45° |
| --- | --- | --- |
| Ilustrasi | 19 | 22 |
| Teks | 20 | 23 |

Server tetap bekerja setelah Anda menutup jendela. Buka URL yang sama di browser yang sama untuk memeriksa kemajuan. Jika penciptaan gagal, pilih Teruskan untuk menggunakan kembali aset yang disimpan. Pemeriksaan kandidat yang disimpan adalah gratis.

<a id="inspect"></a>

## Periksa dan perbaiki gerakan

Buka Periksa dan perbaiki dari panel karakter atau setelah digenerasikan. Pralihat ini menggunakan sesi terpisah untuk karakter yang dipilih. Memindahkan pratinjau meninggalkan stream langsung tidak berubah. Akses jarak jauh memerlukan kode generasi.

1. Pilih ekspresi, berkedip, mulut terbuka, tampilan tubuh penuh atau berjalan jika didukung. Mainkan animasi atau hentikan menggunakan slider atau tombol sudut. Karakter dengan putaran 45° memiliki pandangan 13 termasuk depan dan enam sudut di setiap sisi.
2. Pilih peringatan untuk melihat gerakan dan sudut yang relevan. Periksa kontur, leher, alis, kelopak mata, mulut, pakaian dan berjalan. Juga periksa rambut dan ekspresi pada sudut pertengahan.
3. Pilih metode perbaikan dan pralihat hasil. Bandingkan kedua versi pada sudut yang sama. Untuk kembali kemudian, buka karakter yang sama di browser yang sama pada URL yang sama.
4. Simpan sebagai karakter baru untuk menyimpan kedua versi tanpa restart server. Buang pratinjau untuk mencoba lagi.

| Metode perbaikan | Efek |
| --- | --- |
| Selaraskan posisi | Gerakkan leher, mata tertutup, mulut terbuka atau alis vertikal relatif terhadap lebar wajah. |
| Jajarkan wajah bersudut | Atur offset horizontal secara terpisah dan atur tinggi yang dibagikan. |
| Fix tumpang tindih pakaian | Jajarkan kancing dan tombol dengan tampilan depan dan simpan pewarnaan dari tampilan yang bengkok. |
| Bangun kembali dari aset yang disimpan | Membangun kembali dari gambar asli dan bagian. Menghitung ulang landmark untuk wajah yang bengkok. |
| Regenerasi satu bagian (dibayar) | Setelah persetujuan, server mengirim sumber dan gambar referensi ke Google untuk satu panggilan Gemini API. Tagihan dapat berlaku bahkan jika inspeksi gagal. Tidak ada upaya ulang otomatis. |

Pemeriksaan otomatis dan perbaikan gratis berjalan secara lokal. Perbaikan pakaian, pembangunan kembali dan regenerasi membutuhkan alat-alat generasi. Pembangunan ulang dan regenerasi juga memerlukan aset asli dan sejarah generasi dan reset penyesuaian manual. Impor ZIP tidak memiliki sejarah ini. Penonton hanya menampilkan aksi yang tersedia. Catatan penggunaan untuk perbaikan berbayar yang dibuang tetap ada di `work/generation/repair-usage/` .

<a id="troubleshooting"></a>

## Penyelesaian Masalah

Untuk membuat, memperbaiki atau memindahkan karakter dari perangkat lain, gunakan kode generatif di `work/generation/access-code.txt` pada server. Kode ini mengizinkan operasi berbayar. Bagikan hanya dengan orang yang dipercaya.

| Masalah | Apa yang harus diperiksa |
| --- | --- |
| Tak bisa membuka pemirsa | Jaga terminal terbuka dan periksa URL yang ditampilkan. Jika port 8090 sibuk, tambahkan `--port 8091` ke perintah dan buka [the viewer](http://127.0.0.1:8091/) . |
| Tidak dapat menemukan `assets` | Ekstrak arsip dalam juga. Simpan executable di sebelah `assets` . |
| Buat tidak tersedia | Periksa [instruksi pengaturan](#setup) dan restart server. |
| Sebuah kode generasi dibutuhkan | Buka `http://127.0.0.1:8090/` pada server sendiri atau tanyakan kepada administrator untuk kode saat terhubung secara jauh. |
| Animasi lambat | Kurangi resolusi atau jumlah ubin. |

[Terhubung dari perangkat lain](development.md#lan) · [Kembali ke README](README.md)
