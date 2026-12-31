<h1 align="center">Mekara SNBT</h1>

<p align="center">
    <a href="https://www.rust-lang.org"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/logo/rust-dark.svg"><img src=".github/logo/rust.svg" alt="Rust" height="120"></picture></a>
    &nbsp;&nbsp;&nbsp;&nbsp;
    <a href="https://laravel.com"><img src=".github/logo/laravel.svg" alt="Laravel" height="120"></a>
    &nbsp;&nbsp;&nbsp;&nbsp;
    <a href="https://vuejs.org"><img src=".github/logo/vue.svg" alt="Vue" height="120"></a>
</p>

Mekara adalah website tryout UTBK-SNBT. Siswa memilih paket, mengerjakan tryout, lalu mempelajari hasil dan pembahasannya. Tim Mekara menyiapkan soal, mengatur penjualan, dan membantu siswa lewat halaman khusus tim yang disebut **panel**.

Dokumen ini ditulis untuk PM dan tim Mekara, tanpa perlu latar belakang teknis. Bagian untuk developer ada di paling bawah.

**Mau baca cepat?** Cukup baca [Posisi sekarang](#posisi-sekarang) dan [Yang perlu dilakukan PM](#yang-perlu-dilakukan-pm).

## Daftar isi

**Untuk PM dan tim**
- [Posisi sekarang](#posisi-sekarang) dan [Yang perlu dilakukan PM](#yang-perlu-dilakukan-pm)
- [Perjalanan siswa](#perjalanan-siswa)
- [Siapa mengerjakan apa di panel](#siapa-mengerjakan-apa-di-panel)
- [Cara menjual tryout baru](#cara-menjual-tryout-baru) dan [Pekerjaan rutin tim](#pekerjaan-rutin-tim)
- [Menutup website sementara](#menutup-website-sementara)
- [Aturan yang sering ditanyakan](#aturan-yang-sering-ditanyakan)
- [Cara menguji dan melaporkan masalah](#cara-menguji-dan-melaporkan-masalah)
- [Daftar cek sebelum rilis](#daftar-cek-sebelum-rilis)
- [Arti istilah](#arti-istilah) dan [Kontak Mekara](#kontak-mekara)

**Untuk developer**
- [Teknologi](#teknologi) dan [Menjalankan di laptop](#menjalankan-di-laptop)
- [Isi `.env`](#isi-env) dan [Server demo](#server-demo-tanpa-login-google)
- [Susunan kode](#susunan-kode) dan [Siapa boleh membuka apa](#siapa-boleh-membuka-apa)
- [Tugas terjadwal](#tugas-terjadwal) dan [Format import soal](#format-import-soal)
- [Pembayaran DOKU](#pembayaran-doku)
- [Tes dan pengecekan](#tes-dan-pengecekan)
- [Deploy](#deploy) dan [Kalau ada masalah](#kalau-ada-masalah)

## Posisi sekarang

Per 30 Desember 2026:

| Bagian | Status |
|-|-|
| Halaman siswa: halaman depan, katalog, ujian, hasil, profil | Selesai dibuat, menunggu diuji tim |
| Panel untuk Admin dan Superadmin | Selesai dibuat, menunggu diuji tim |
| Pembayaran lewat DOKU | Selesai dibuat. Sementara siswa membayar di halaman DOKU sampai QRIS disetujui. **Belum dicoba dengan akun DOKU asli** |
| Teks Tentang, Syarat & Ketentuan, dan Kebijakan Privasi | Masih draf, menunggu diperiksa PM |
| Website percobaan (staging) | Online di `dev.mekarasnbt.my.id` |
| Website utama | Server sudah menyala di `mekarasnbt.my.id`, tapi masih ditutup untuk siswa |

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
    D -->|Gratis| F[Unggah bukti syarat]
    E --> G[Akses terbuka otomatis]
    F --> H[Admin memeriksa bukti]
    H -->|Disetujui| G
    H -->|Ditolak| F
    G --> I[Kerjakan tryout]
    I --> J[Lihat hasil dan pembahasan]
    J --> I
```

**Paket berbayar.** Siswa menekan Bayar Sekarang, lalu memilih metode di halaman DOKU. Batas waktunya 60 menit. Setelah QRIS disetujui dan dinyalakan, kode QRIS tampil langsung di Mekara dan berlaku 15 menit. Setelah pembayaran terkonfirmasi, akses terbuka sendiri tanpa perlu dibantu Admin.

**Paket gratis.** Siswa join Mekara Community, follow Instagram @mekarasnbt, membagikan poster dan jarkoman ke 3 grup di luar Mekara Community, dan repost postingan Free Tryout ke Instagram Story, lalu mengunggah 6 tangkapan layar. Admin memeriksanya, dan ke siswa kita menjanjikan paling lama 24 jam. Kalau ditolak, siswa melihat alasannya dan boleh mengirim ulang.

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

### Teknologi

| Bagian | Yang dipakai |
|-|-|
| Backend | Rust (edisi 2024) dengan [Laravel for Rust](https://crates.io/crates/laravel-rust) 0.4 |
| Frontend | Vue 3, TypeScript, Inertia 3, Tailwind CSS 4 |
| Database | PostgreSQL. CI dan server memakai versi 18 |
| File | Disk lokal saat develop, Cloudflare R2 di server |
| Login | Google OAuth |
| Pembayaran | DOKU Checkout atau QRIS SNAP |
| PDF materi | Typst |
| Server | Docker Compose di belakang Cloudflare Tunnel |

### Menjalankan di laptop

Yang harus terpasang:

- Rust 1.99 atau lebih baru
- Node.js 22.18+, 24.11+, atau 26+
- PostgreSQL. User database-nya harus boleh membuat database, karena tes membuat salinan sendiri
- CLI `laravel`. Kalau belum ada, ganti `laravel <perintah>` dengan `cargo run -- <perintah>`

```shell
cp .env.example .env      # lalu isi, lihat tabel di bawah
npm install
laravel key:generate
laravel migrate
npm run dev               # server, queue, dan frontend sekaligus
laravel schedule:work     # di terminal terpisah
```

Buka `http://localhost:8000`. Tanpa `schedule:work`, ujian yang ditinggal tidak ditutup otomatis dan pembayaran yang notifikasinya tidak sampai tidak dikejar.

**Menjadi Superadmin pertama.** Login dulu dengan Google, lalu jalankan:

```shell
laravel accounts:make-superadmin nama@gmail.com
laravel accounts:make-user nama@gmail.com         # mengembalikan jadi siswa biasa
```

### Isi `.env`

Jangan pernah commit `.env`. Repo ini publik.

| Variabel | Isi |
|-|-|
| `APP_KEY` | Dibuat oleh `laravel key:generate` |
| `APP_URL` | Alamat website. Dipakai untuk link, SEO, dan tombol kembali dari DOKU |
| `DATABASE_URL` | `postgres://user:password@127.0.0.1/nama_database` |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | Dari Google Cloud Console. Redirect URI: `<APP_URL>/auth/google/callback` |
| `FILESYSTEM_DISK` | `local` di laptop, `s3` untuk R2 |
| `AWS_*` | Kredensial, bucket, dan endpoint R2. Hanya perlu kalau memakai `s3` |
| `DOKU_*` | Lihat [Pembayaran DOKU](#pembayaran-doku) |
| `WHATSAPP_NUMBER` | Nomor Minka dengan kode negara, tanpa tanda tambah |
| `TRUSTED_PROXIES` | Alamat reverse proxy. Kosongkan di laptop |

### Server demo tanpa login Google

Berisi data contoh dan 500 siswa. Hanya mau jalan di database berakhiran `_demo`, dan tidak ikut ke production.

```shell
createdb mekara_demo
export DATABASE_URL=postgres://user:password@127.0.0.1/mekara_demo
cargo run --example demo_server -- migrate
psql "$DATABASE_URL" -f examples/demo_seed.sql
cargo run --example demo_server -- serve --port 8100
```

Lalu buka `http://localhost:8100/demo/login/student`, `/demo/login/admin`, atau `/demo/login/superadmin`.

### Susunan kode

```mermaid
flowchart LR
    B[Browser: Vue + Inertia] --> R[routes.rs]
    R --> H[http: handler]
    H --> A[application: alur kerja]
    A --> D[domain: aturan bisnis]
    A --> I[infrastructure]
    I --> P[(PostgreSQL)]
    I --> S[(R2)]
    I --> K[DOKU]
    K -->|webhook| R
```

Setiap modul di `src/backend/` dibagi menjadi empat folder:

| Folder | Isi |
|-|-|
| `domain/` | Aturan bisnis murni, tanpa database dan HTTP |
| `application/` | Alur kerja dan trait (`ports.rs`) yang dibutuhkannya |
| `infrastructure/` | Query PostgreSQL, penyimpanan file, dan API luar |
| `http/` | Rute, handler, dan middleware |

| Modul | Tugas |
|-|-|
| `accounts` | Login Google, peran, undangan Admin, sesi panel |
| `content` | Tryout, subtes, soal, gambar, dan import |
| `catalog` | Produk, harga, dan katalog |
| `billing` | Order, pembayaran DOKU, refund, dan biaya transaksi |
| `access` | Hak akses tryout dan klaim paket gratis |
| `exam` | Ruang ujian, waktu, penilaian, hasil, dan PDF materi |
| `reports` | Laporan soal, koreksi kunci, dan hitung ulang nilai |
| `analytics` | Pendapatan, pemasaran, dan ekspor |
| `audit` | Activity Logs |
| `settings` | Coming Soon dan Maintenance Mode |

File penting lain:

| Lokasi | Isi |
|-|-|
| `src/routes.rs` | Semua rute dan siapa yang boleh masuk |
| `src/schedule.rs` | Tugas terjadwal |
| `src/seo.rs` | Judul, sitemap, dan robots |
| `src/shared/` | Error, transaksi database, dan halaman daftar |
| `src/frontend/pages/` | Halaman tipis yang dipanggil handler |
| `src/frontend/feature/` | Isi tiap fitur: `container/`, `component/`, `util/`, `data.ts` |
| `src/frontend/repository/` | Pemanggilan API dan tipenya |
| `database/migrations/` | Migrasi. Selalu tambah file baru, jangan ubah yang sudah di-deploy |
| `examples/`, `tests/` | Server demo, tes, dan load test |
| `deploy/`, `docker/`, `.github/workflows/` | Compose, script server, dan CI/CD |

Aturan penulisan kode ada di [AGENTS.md](AGENTS.md).

### Siapa boleh membuka apa

| Alamat | Siapa |
|-|-|
| `/`, `/catalog`, `/info/*`, `/support` | Semua orang |
| `/my-tryouts`, `/exam/*`, `/results/*`, `/orders`, `/profile` | Siswa yang sudah login |
| `/admin/*` | Admin dan Superadmin |
| `/admin/superadmin/*` | Superadmin |
| `/webhooks/doku` | DOKU, dibuktikan lewat signature |
| `/up` | Pengecekan server hidup |

Sesi panel berakhir setelah 30 menit tidak aktif, lalu dilanjutkan otomatis selama login Google terakhir belum lewat 7 hari. Aksi sensitif seperti refund meminta login ulang kalau login terakhir lebih dari 15 menit. Daftar rute lengkap: `laravel route:list`.

### Tugas terjadwal

| Tugas | Jadwal | Fungsi |
|-|-|-|
| `exam-tidy` | Tiap menit | Merapikan ujian yang waktunya habis |
| `billing-reconcile` | Tiap menit | Mencocokkan order dengan DOKU dan memberi akses yang tertunda |
| `claim-proof-purge` | 03.00 | Menghapus bukti klaim yang diperiksa lebih dari 90 hari lalu |

### Format import soal

Unggah CSV, XLSX, atau ZIP. Contohnya bisa diunduh dari tombol **Import**. Maksimal 500 soal, 50 MB per file, dan 2 MB per gambar.

| Kolom | Isi |
|-|-|
| `subtes` | `pu`, `ppu`, `pbm`, `pk`, `lip`, `lbe`, atau `pm` |
| `tipe` | `pg`, `majemuk`, `benar_salah`, atau `isian_angka` |
| `topik` | Topik soal |
| `kesulitan` | `mudah`, `sedang`, atau `sulit`. Kosong berarti sedang |
| `stimulus` | Bacaan atau tabel sebelum pertanyaan |
| `pertanyaan` | Isi soal |
| `opsi_a` sampai `opsi_e` | Pilihan jawaban. Untuk `benar_salah`, isi pernyataannya |
| `kunci` | `B`, `A,C`, `B,S,B`, atau `2,5`, sesuai urutan tipe di atas |
| `toleransi` | Hanya untuk `isian_angka` |
| `pembahasan`, `trik_cepat` | Pembahasan wajib, trik cepat opsional |
| `gambar` | Nama file di folder `gambar/` dalam ZIP |
| `domain` | `saintek` atau `soshum`. Wajib untuk `lip`, kosong untuk lainnya |

LBI sudah diganti LIP, jadi soal `lbi` ditolak saat import.

### Pembayaran DOKU

| | `DOKU_MODE=checkout` (bawaan) | `DOKU_MODE=qris` |
|-|-|-|
| Tempat bayar | Halaman DOKU | QR langsung di Mekara |
| Batas waktu | 60 menit | 15 menit |
| Wajib diisi | `DOKU_CLIENT_ID`, `DOKU_SECRET_KEY` | Ditambah `DOKU_MERCHANT_ID`, `DOKU_POSTAL_CODE`, `DOKU_PRIVATE_KEY` |
| Syarat | Metode bayar aktif di dashboard | Layanan QRIS disetujui DOKU |

```mermaid
sequenceDiagram
    participant S as Siswa
    participant M as Mekara
    participant D as DOKU
    S->>M: Beli paket
    M->>D: Buat tagihan
    D-->>M: Link bayar atau isi QRIS
    M-->>S: Halaman bayar
    S->>D: Bayar
    D->>M: Webhook bertanda tangan
    M->>M: Cek signature dan nominal, beri akses
    M-->>S: Halaman berubah jadi lunas
    Note over M,D: Kalau webhook tidak sampai, Mekara bertanya sendiri ke DOKU
```

- Key sandbox dan production berbeda. Key sandbox dari `sandbox.doku.com` dengan `DOKU_PRODUCTION=false`, key production dari `dashboard.doku.com` dengan `true`.
- Isi URL notifikasi `https://<domain>/webhooks/doku` di dashboard untuk setiap metode yang aktif. `localhost` tidak bisa menerima webhook, tetapi status tetap terbaca lewat pengecekan berkala.
- Order lama tetap dicek dengan cara bayar saat order itu dibuat, jadi mode boleh diganti kapan saja.
- Refund dilakukan di luar aplikasi, lalu dicatat di panel dengan nomor buktinya.

Membuat kunci RSA untuk mode `qris`:

```shell
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out doku.pem
grep -v -- ----- doku.pem | tr -d '\n'    # isi DOKU_PRIVATE_KEY
openssl pkey -in doku.pem -pubout         # pasang di dashboard DOKU
```

Simpan `doku.pem` di luar folder repo.

### Tes dan pengecekan

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                    # satu bagian saja: cargo test --test billing
npm run types:check
npm run check                 # perbaiki otomatis: npm run check:fix
npm run build
```

- Tes memakai database dari `DATABASE_URL`, tetapi di salinan terpisah, jadi data lokalmu tidak tersentuh.
- Lefthook menjalankan sebagian besar pengecekan ini saat commit. Pesan commit mengikuti [Conventional Commits](https://www.conventionalcommits.org), misalnya `fix(billing): perbaiki batas waktu`.
- Load test hanya untuk server demo, jangan ke production: `node tests/load/exam.mjs 100 30 http://localhost:8100` (jumlah siswa, detik, alamat).

<details>
<summary><b>Daftar uji manual sebelum rilis</b></summary>

**Akun**
- [ ] Akun baru masuk ke halaman isi data diri, dan hanya sekali
- [ ] Admin ditolak saat membuka `/admin/superadmin`
- [ ] Admin yang dinonaktifkan langsung kehilangan akses

**Soal**
- [ ] Empat tipe soal, rumus, tabel, dan gambar tampil benar di Preview
- [ ] Tandai Siap ditolak kalau ada soal tanpa kunci atau pembahasan
- [ ] Import menolak baris yang salah dengan pesan yang jelas

**Pembayaran**
- [ ] Bayar sampai akses terbuka tanpa refresh
- [ ] Klik beli berkali-kali dan dari dua tab hanya membuat satu pesanan
- [ ] Pesanan yang lewat batas waktu menjadi kedaluwarsa
- [ ] Refund penuh mencabut akses, refund sebagian tidak
- [ ] Pesanan milik akun lain tidak bisa dibuka

**Ujian**
- [ ] Internet putus, refresh, dan tab tertutup tidak menghilangkan jawaban yang sudah terkirim
- [ ] Pindah ke HP membuat laptop tidak bisa menjawab
- [ ] Kunci dan pembahasan tidak ada di respons selama ujian
- [ ] Percobaan keenam ditolak
- [ ] Koreksi kunci dari Laporan Soal menghitung ulang nilai

**Umum**
- [ ] Coming Soon dan Maintenance menutup halaman siswa, sedangkan panel dan ujian berjalan tetap bisa
- [ ] Dicoba di Chrome Android dan Safari iPhone

</details>

### Deploy

| | Staging | Production |
|-|-|-|
| Alamat | `dev.mekarasnbt.my.id` | `mekarasnbt.my.id` |
| Branch | `staging` | `main` |
| Folder server | `/srv/mekara/staging` | `/srv/mekara/production` |
| DOKU | Key sandbox, `false` | Key production, `true` |

```mermaid
flowchart LR
    dev[dev: tes saja] --> staging[staging: tes lalu deploy]
    staging --> main[main: tes, backup, lalu deploy]
```

GitHub Actions menjalankan tes, membangun image, lalu server mengunduhnya, menjalankan migrasi, dan menyalakan versi baru. Kalau versi baru gagal menyala, server kembali ke versi sebelumnya. Migrasi tidak ikut dibatalkan, jadi buat migrasi yang tetap cocok dengan versi lama.

**Mengubah `.env` di server**

```shell
sudo nano /srv/mekara/staging/.env
sudo /srv/mekara/bin/mekara staging config --quiet && echo AMAN
sudo /srv/mekara/bin/mekara staging up -d app
```

Daftar variabelnya ada di [deploy/env.example](deploy/env.example). Variabel yang boleh kosong tetap harus ditulis barisnya.

**Mengubah `deploy/docker-compose.yml` atau `deploy/bin/`.** Deploy otomatis hanya mengganti image. Salin sendiri file yang berubah ke server **sebelum** push, dan isi variabel barunya di `.env` lebih dulu.

**Perintah sehari-hari**

```shell
sudo /srv/mekara/bin/mekara production ps
sudo /srv/mekara/bin/mekara production logs --tail 100 -f app
sudo -u deploy /srv/mekara/bin/mekara-backup lokal
sudo -u deploy /srv/mekara/bin/mekara-deploy production <commit 40 huruf> </dev/null    # kembali ke versi lama
```

Database production dicadangkan tiap pukul 02.30 ke R2 lewat `mekara-backup.timer`. Salinan di server disimpan 7 hari.

### Kalau ada masalah

| Gejala | Yang diperiksa |
|-|-|
| "Pembayaran belum aktif" | Ada `DOKU_*` yang masih kosong untuk mode yang dipakai |
| DOKU menjawab `invalid_client_id` | Key production dipakai di sandbox, atau sebaliknya. Cocokkan dengan `DOKU_PRODUCTION` |
| Sudah bayar tapi belum lunas | URL notifikasi di dashboard DOKU, lalu tekan cek ulang di menu Transactions |
| Webhook dijawab 403 | `DOKU_SECRET_KEY` tidak cocok, atau alamat notifikasinya bukan persis `/webhooks/doku` |
| Login Google gagal | Redirect URI harus sama persis dengan `<APP_URL>/auth/google/callback` |
| Website menjawab 503 | Coming Soon atau Maintenance Mode sedang menyala di Settings |
| Semua tes gagal di awal | PostgreSQL mati, atau user database tidak boleh membuat database |
| Compose berhenti dan menyebut nama variabel | Variabel itu belum ditulis di `.env` server |

---

© 2026 Mekara SNBT. Seluruh hak cipta dilindungi. Kode ini tidak boleh dipakai, disalin, atau dijual ulang tanpa izin tertulis dari Mekara.
