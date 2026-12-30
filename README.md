# Mekara SNBT

<p>
    <a href="https://www.rust-lang.org"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/logo/rust-dark.svg"><img src=".github/logo/rust.svg" alt="Rust" height="120"></picture></a>
    &nbsp;&nbsp;&nbsp;&nbsp;
    <a href="https://laravel.com"><img src=".github/logo/laravel.svg" alt="Laravel" height="120"></a>
    &nbsp;&nbsp;&nbsp;&nbsp;
    <a href="https://vuejs.org"><img src=".github/logo/vue.svg" alt="Vue" height="120"></a>
</p>

Mekara adalah website tryout UTBK-SNBT. Siswa memilih paket, mengerjakan tryout, lalu mempelajari hasil dan pembahasannya. Tim Mekara menyiapkan soal, mengatur penjualan, dan membantu siswa lewat halaman khusus tim yang disebut **panel**.

Dokumen ini ditulis untuk PM dan tim Mekara, tanpa perlu latar belakang teknis. Bagian untuk developer ada di paling bawah.

**Mau baca cepat?** Cukup baca [Posisi sekarang](#posisi-sekarang) dan [Yang perlu dilakukan PM](#yang-perlu-dilakukan-pm).

## Posisi sekarang

Per 23 Desember 2026:

| Bagian | Status |
|-|-|
| Halaman siswa: halaman depan, katalog, ujian, hasil, profil | Selesai dibuat, menunggu diuji tim |
| Panel untuk Admin dan Superadmin | Selesai dibuat, menunggu diuji tim |
| Pembayaran lewat DOKU | Selesai dibuat. Sementara siswa membayar di halaman DOKU sampai QRIS disetujui. **Belum dicoba dengan akun DOKU asli** |
| Teks Tentang, Syarat & Ketentuan, dan Kebijakan Privasi | Masih draf, menunggu diperiksa PM |
| Website online | Belum. Rencananya di `mekarasnbt.my.id` |

## Yang perlu dilakukan PM

Kerjakan dari atas ke bawah. Nomor 1 didahulukan karena menunggu pihak luar.

1. **Urus akun DOKU.** DOKU adalah perusahaan yang memproses pembayaran kita.
   - Ajukan aktivasi pembayaran QRIS. Selama belum disetujui, siswa membayar di halaman DOKU dengan metode lain yang sudah aktif, misalnya transfer bank.
   - Refund tidak bisa dari panel. Uangnya dikembalikan lewat transfer atau tiket ke DOKU, lalu dicatat di panel dengan nomor buktinya.
   - Isi URL notifikasi untuk setiap metode bayar yang aktif di dashboard DOKU: `https://mekarasnbt.my.id/webhooks/doku`. Untuk staging, isi di dashboard sandbox dengan alamat `dev.mekarasnbt.my.id`.
   - Bantu developer mendapatkan akses ke akun DOKU. Jangan mengirim kunci akses lewat grup chat.
2. **Periksa teks resmi.** Baca halaman Tentang Mekara, Syarat & Ketentuan, dan Kebijakan Privasi. Perhatikan terutama aturan refund dan data pribadi siswa.
3. **Tentukan isi jualan.** Siapkan nama paket, harga, isi tiap paket, dan paket mana yang gratis.
4. **Siapkan soal.** Setiap soal wajib punya kunci jawaban dan pembahasan. Trik cepat boleh dikosongkan.
5. **Tentukan tim.** Buat daftar siapa yang jadi Superadmin dan Admin, lengkap dengan email Google mereka. Semuanya wajib menyalakan Verifikasi 2 Langkah di akun Google masing-masing.
6. **Ikut menguji.** Coba website seperti siswa sungguhan, lalu laporkan masalahnya. Caranya ada di [Cara menguji](#cara-menguji-dan-melaporkan-masalah).
7. **Sesuaikan PRD dan daftar QA** dengan keputusan 19 Desember 2026, supaya hasil pengujian tidak dianggap gagal karena aturannya sudah berubah. Tanyakan rinciannya ke Zaid.
8. **Putuskan tanggal rilis** setelah semua di [Daftar cek sebelum rilis](#daftar-cek-sebelum-rilis) terpenuhi.

## Perjalanan siswa

```mermaid
flowchart TD
    A[Buka website] --> B[Masuk dengan akun Google]
    B --> C[Isi data diri, sekali saja]
    C --> D{Pilih paket}
    D -->|Berbayar| E[Bayar lewat DOKU]
    D -->|Gratis| F[Unggah bukti share]
    E --> G[Akses terbuka otomatis]
    F --> H[Admin memeriksa bukti]
    H -->|Disetujui| G
    H -->|Ditolak| F
    G --> I[Kerjakan tryout]
    I --> J[Lihat hasil dan pembahasan]
    J --> I
```

**Paket berbayar.** Siswa menekan Bayar Sekarang, lalu memilih metode di halaman DOKU. Batas waktunya 60 menit. Setelah QRIS disetujui dan dinyalakan, kode QRIS tampil langsung di Mekara dan berlaku 15 menit. Setelah pembayaran terkonfirmasi, akses terbuka sendiri tanpa perlu dibantu Admin.

**Paket gratis.** Siswa membagikan info Mekara ke 5 grup dan ke Instagram Story, lalu mengunggah 6 tangkapan layar. Admin memeriksanya, dan ke siswa kita menjanjikan paling lama 24 jam. Kalau ditolak, siswa melihat alasannya dan boleh mengirim ulang.

**Dua cara mengerjakan tryout lengkap:**

| Latihan | Simulasi |
|-|-|
| Siswa bebas memilih urutan subtes | Urutan subtes diacak |
| Boleh istirahat di antara subtes | Lanjut otomatis setelah jeda singkat |

Kalau internet siswa putus atau browsernya tertutup, jawaban yang sudah terkirim tetap aman dan ujian bisa dilanjutkan. Waktu ujian tetap berjalan.

## Siapa mengerjakan apa di panel

| Pekerjaan | Admin | Superadmin |
|-|:-:|:-:|
| Membuat dan mengubah soal serta tryout | Ya | Ya |
| Memeriksa klaim paket gratis | Ya | Ya |
| Menangani laporan soal dari siswa | Ya | Ya |
| Memberi akses tryout secara manual | Ya | Ya |
| Mencabut akses yang diberikan manual | Ya | Ya |
| Mencabut akses dari pembelian atau klaim gratis | Tidak | Ya |
| Mengatur produk dan harga | Tidak | Ya |
| Melihat transaksi dan melakukan refund | Tidak | Ya |
| Melihat pendapatan dan data pemasaran | Tidak | Ya |
| Mengelola siswa dan Admin | Tidak | Ya |
| Menutup website sementara | Tidak | Ya |

Admin tidak bisa mendaftar sendiri. Superadmin harus mengundang emailnya dulu lewat menu **Admin Management**.

Untuk hal penting seperti refund, panel meminta alasan dan kadang meminta login Google ulang. Itu normal dan dibuat demi keamanan. Catatan siapa melakukan apa bisa dilihat di menu **Activity Logs**.

## Cara menjual tryout baru

Urutannya selalu sama: soal dulu, baru produk.

1. **Buat tryout.** Buka **TryOut List**, buat tryout baru, lalu atur subtes dan durasinya.
2. **Isi soalnya.** Ketik satu per satu, atau unggah banyak sekaligus dari Excel, CSV, atau ZIP lewat tombol **Import**. Contoh filenya tersedia di sana. Soal bergambar memakai ZIP berisi satu file CSV atau Excel beserta gambarnya.
3. **Periksa.** Tekan **Preview** untuk melihatnya seperti siswa.
4. **Tekan Tandai Siap.** Sistem menolak kalau masih ada yang kurang, misalnya soal tanpa kunci.
5. **Buat produk.** Superadmin membuka **Product List**, membuat produk, memilih tryout yang sudah siap, dan mengisi harga. Harga Rp0 berarti paket gratis.
6. **Tekan Terbitkan.** Produk langsung muncul di katalog.

Soal bisa berupa pilihan ganda, pilihan majemuk (jawaban benar lebih dari satu), tabel benar/salah, dan isian angka.

## Pekerjaan rutin tim

**Setiap hari**
- **Free Claim:** periksa klaim yang masuk supaya tidak lewat 24 jam.
- **Laporan Soal:** periksa laporan siswa. Kalau kuncinya memang salah, pakai **Koreksi dan hitung ulang** supaya nilai siswa ikut diperbaiki.
- **WhatsApp Minka:** jawab pertanyaan siswa.

**Setiap minggu (Superadmin)**
- **Transactions:** lihat pembayaran yang bermasalah.
- **Dashboard, Business Analytics, dan Marketing Analytics:** pantau pendapatan, dan lihat dari mana siswa mengenal Mekara.

## Menutup website sementara

Ada dua pilihan di menu **Settings**, khusus Superadmin:

| Pilihan | Kapan dipakai |
|-|-|
| **Coming Soon** | Website belum dirilis |
| **Maintenance Mode** | Website sudah berjalan, tapi perlu perbaikan sebentar |

Selama ditutup, siswa melihat halaman pemberitahuan dan tidak bisa membeli paket atau memulai ujian baru. Ujian yang sedang berjalan tidak terputus, dan panel tetap bisa dibuka.

## Aturan yang sering ditanyakan

- **Berapa kali tryout bisa dikerjakan?** 5 kali per tryout. Grafik perkembangan memakai hasil percobaan pertama.
- **Apakah nilainya nilai resmi UTBK?** Bukan. Nilainya adalah persentase jawaban benar, untuk ukuran latihan saja.
- **Bagaimana penilaian soal dengan beberapa jawaban?** Harus benar semua. Kalau hanya sebagian yang benar, soal dihitung salah.
- **Berapa kali siswa bisa dapat paket gratis?** Satu kali per akun.
- **Bisakah satu tryout masuk ke dua produk?** Tidak, supaya siswa tidak membeli isi yang sama dua kali.
- **Kalau siswa menekan tombol beli berkali-kali?** Tetap hanya jadi satu pesanan.
- **Bisakah Admin menandai pesanan sebagai lunas?** Tidak. Status lunas hanya datang dari DOKU.
- **Apa akibat refund?** Refund penuh mencabut akses dari pembelian itu. Refund sebagian tidak.
- **Kalau soal yang sudah dikerjakan siswa diubah?** Hasil lama siswa tidak ikut berubah. Pengecualiannya hanya koreksi lewat **Laporan Soal**, yang memang menghitung ulang nilai.

## Cara menguji dan melaporkan masalah

Minta Zaid menyiapkan website percobaan, lalu coba jalankan ini sampai selesai:

1. Masuk sebagai siswa baru, beli satu paket, dan kerjakan tryout sampai melihat hasil.
2. Klaim paket gratis. Setelah itu, masuk sebagai Admin untuk menyetujuinya.
3. Buat satu tryout baru dari nol sampai muncul di katalog.
4. Ulangi langkah pertama dari HP, sebaiknya di Android dan iPhone.

Kalau ada yang aneh, kirim ke Zaid dengan format ini:

```text
Halaman        : (contoh: pembayaran)
Yang kulakukan : (contoh: menekan tombol Beli)
Yang terjadi   : (contoh: halaman putih)
Seharusnya     : (contoh: muncul kode QRIS)
Akun dan jam   : (email yang dipakai, jam kejadian)
HP atau laptop : (contoh: iPhone 13, Safari)
Tangkapan layar: (lampirkan)
```

## Daftar cek sebelum rilis

- [ ] Akun DOKU aktif, dan satu pembayaran sungguhan berhasil dicoba
- [ ] Cara refund sudah disepakati
- [ ] Teks Syarat & Ketentuan dan Kebijakan Privasi disetujui
- [ ] Paket, harga, dan soal sudah lengkap di panel
- [ ] Semua Admin sudah diundang dan menyalakan Verifikasi 2 Langkah
- [ ] Semua masalah penting dari pengujian sudah diperbaiki
- [ ] Website sudah online dan dicoba dengan banyak pengunjung sekaligus
- [ ] Data dicadangkan otomatis setiap hari

## Arti istilah

| Istilah | Artinya |
|-|-|
| **Panel** | Halaman khusus tim Mekara untuk mengatur website |
| **Superadmin** | Pemegang akses tertinggi di panel |
| **Subtes** | Satu bagian ujian, misalnya Penalaran Umum |
| **Produk** | Barang yang dijual di katalog. Isinya satu tryout atau beberapa sekaligus |
| **Draft / Siap** | Masih disusun / sudah boleh dijual |
| **Klaim** | Permintaan siswa untuk mendapat paket gratis |
| **Refund** | Pengembalian uang ke siswa |
| **DOKU** | Perusahaan yang memproses pembayaran |
| **Minka** | Nama admin WhatsApp Mekara |

## Kontak Mekara

- WhatsApp Minka: [+62 857-1365-3038](https://wa.me/6285713653038)
- Instagram, TikTok, Twitter, dan Threads: **@mekarasnbt**

---

## Untuk developer

Dibuat dengan Laravel for Rust, Inertia, Vue, TypeScript, Tailwind, dan PostgreSQL.

```shell
cp .env.example .env     # isi database, Google, R2, dan DOKU
npm install
laravel key:generate
laravel migrate
npm run dev              # server dan frontend sekaligus
laravel schedule:work    # di terminal terpisah
```

- Pengecekan sebelum commit: `cargo test`, `cargo clippy --all-targets`, `npm run check`, dan `npm run types:check`.
- Server demo, daftar uji lengkap, dan load test: [docs/uji-dan-deploy.md](docs/uji-dan-deploy.md).
- Cara deploy ke server staging dan production: [docs/deploy.md](docs/deploy.md).
- Backend ada di `src/backend/`, frontend di `src/frontend/`. Penjelasan tiap folder dan aturan penulisan kode: [AGENTS.md](AGENTS.md).

---

© 2026 Mekara SNBT. Seluruh hak cipta dilindungi. Kode ini tidak boleh dipakai, disalin, atau dijual ulang tanpa izin tertulis dari Mekara.
