# Panduan uji dan deploy Mekara

## 1. Yang harus kamu siapkan

Midtrans. Checkout menampilkan "Pembayaran belum aktif" sampai langkah 1 dan 2 selesai.

1. Login ke dashboard Midtrans, pilih mode Sandbox, buka Settings > Access Keys, lalu salin Server Key.
2. Isi di `.env`: `MIDTRANS_SERVER_KEY=...` dan `MIDTRANS_PRODUCTION=false`. Restart server.
3. Buka Settings > Configuration, isi Payment Notification URL dengan `https://<domain>/webhooks/midtrans`. Alamat `localhost` tidak bisa dipakai. Saat uji lokal, status tetap diperbarui karena scheduler menanyakan Midtrans setiap menit.
4. Untuk production, ajukan aktivasi QRIS dan Core API. Tanyakan juga ke support Midtrans soal aktivasi refund QRIS, karena refund lewat API harus diaktifkan oleh mereka. Selama belum aktif, pakai refund manual dengan nomor referensi.
5. Ganti ke Server Key production dan `MIDTRANS_PRODUCTION=true` hanya saat go live. Jangan campur key sandbox dengan mode production.

Lainnya:

- `WHATSAPP_NUMBER=6285713653038` (Minka). Sudah diisi di `.env` lokal, isi juga di server.
- Teks Tentang, Syarat, dan Privasi di `src/frontend/feature/info/data.ts` masih draf. Minta PM memeriksanya, terutama bagian refund dan data pribadi.
- 2-Step Verification aktif di akun Google semua Admin dan Superadmin (gate G9).
- Minta PM memperbarui QA W-31 dan W-41 (tanpa MFA) serta aturan tipe soal.

## 2. Menjalankan di laptop

```shell
laravel migrate
laravel schedule:work   # terminal terpisah: tutup ujian otomatis, cek pembayaran, regrade
```

Untuk melihat semua layar tanpa login Google, pakai server demo dengan database terpisah:

```shell
createdb mekara_demo
export DATABASE_URL=postgres://<user>:<password>@127.0.0.1:5432/mekara_demo
cargo run --release --example demo_server -- migrate
psql "$DATABASE_URL" -f examples/demo_seed.sql
cargo run --release --example demo_server -- serve --port 8100
```

Buka `/demo/login/student`, `/demo/login/admin`, atau `/demo/login/superadmin`. Server demo hanya jalan di database berakhiran `_demo` dan tidak ikut binary production.

## 3. Yang perlu diuji

Catat langkah, akun, waktu, dan tangkapan layar untuk setiap bug. Yang bertanda (uang) wajib lulus sebelum go live.

### Akun dan akses
- [ ] Login dengan akun Google baru masuk ke onboarding, dan onboarding hanya muncul sekali.
- [ ] Email yang tidak diundang tidak bisa membuka `/admin`. Admin mendapat 403 di `/admin/superadmin`.
- [ ] Undang Admin, login dengan email itu, lalu nonaktifkan. Request berikutnya dari Admin itu harus ditolak.
- [ ] Superadmin terakhir tidak bisa dinonaktifkan.
- [ ] Diamkan panel lebih dari 30 menit. Panel harus meminta login lagi.
- [ ] Refund atau export setelah 15 menit meminta login Google ulang.

### Bank soal
- [ ] Buat satu tryout dengan 4 tipe soal, rumus `$\frac{1}{2}$`, tabel, dan gambar. Bandingkan Preview dengan yang diketik.
- [ ] Coba tandai Siap saat ada soal tanpa kunci, durasi 0, atau tanpa pembahasan. Semua harus ditolak.
- [ ] Import XLSX: file benar, file dengan baris salah, file bukan XLSX, file kosong.
- [ ] Edit konten yang sudah dikerjakan siswa. Hasil lama tidak boleh berubah.
- [ ] Hapus banyak sekaligus dengan campuran draft dan konten terpakai. Ringkasannya harus tepat.
- [ ] Coba masukkan satu tryout ke dua produk.

### Pembayaran (uang)
- [ ] Bayar QRIS sandbox lewat simulator Midtrans. Akses aktif tanpa refresh.
- [ ] Klik Beli berkali-kali dengan cepat, dan buka dua tab lalu klik Beli di keduanya. Hanya boleh ada satu pesanan.
- [ ] Biarkan QR lewat 15 menit. Status jadi kedaluwarsa dan kamu bisa membuat pesanan baru.
- [ ] Bayar tepat di detik terakhir, lalu tutup browser. Akses tetap masuk setelah scheduler jalan.
- [ ] Ubah harga produk saat ada pesanan menunggu. Nominal pesanan lama tidak berubah.
- [ ] Refund sebagian tidak mencabut akses, refund penuh mencabut. Klik Refund dua kali hanya memproses satu.
- [ ] Buka `/orders/<id>` milik akun lain. Harus 404.
- [ ] Cocokkan angka Revenue dengan hitungan manual dari daftar transaksi.

### Klaim gratis dan akses
- [ ] Kirim klaim, tolak dengan alasan, kirim ulang, lalu setujui. Klaim kedua setelah disetujui harus ditolak.
- [ ] Dua Admin menekan Setujui bersamaan hanya memberi satu akses.
- [ ] Admin tidak bisa mencabut akses dari pembelian.

### Ujian
- [ ] Matikan internet saat menjawab: input terkunci, lalu jawaban terkirim setelah online.
- [ ] Refresh, tutup tab, dan ganti jam perangkat. Jawaban dan sisa waktu tetap benar.
- [ ] Buka ujian yang sama di HP. Setelah pindah, laptop tidak bisa menjawab.
- [ ] Biarkan waktu habis dengan tab terbuka, lalu ulangi dengan tab tertutup.
- [ ] Simulasi: urutan acak dan pindah subtes otomatis setelah jeda.
- [ ] Isian angka: `2,5`, `2.5`, `-3`, spasi, dan huruf.
- [ ] Buka Network di DevTools saat ujian. Kunci dan pembahasan tidak boleh ada di respons.
- [ ] Percobaan ke-6 ditolak.
- [ ] Laporkan soal, koreksi kuncinya sebagai Admin, lalu cek nilai dihitung ulang dalam sekitar satu menit.

### Umum
- [ ] Nyalakan maintenance: checkout, klaim, dan ujian baru tertutup, sedangkan panel dan ujian berjalan tetap bisa.
- [ ] Nyalakan Coming Soon: halaman siswa berganti jadi Proses Pengembangan, sedangkan Tentang Mekara, Hubungi Kami, dan panel tetap terbuka.
- [ ] Coba di Chrome Android dan Safari iPhone, terutama ruang ujian dan QRIS.
- [ ] Cetak struk dan materi dari HP.

## 4. Deploy

Yang aku butuhkan darimu: penyedia dan spesifikasi server (CPU, RAM, disk, OS), domain dan siapa pengelola DNS-nya, letak PostgreSQL dan jadwal backup-nya, serta apakah memakai Cloudflare.

`.env` production, selain kredensial Google, R2, dan Midtrans:

```ini
APP_ENV=production
APP_DEBUG=false
APP_KEY=            # buat baru di server: ./mekara key:generate --show
APP_URL=https://<domain>
FILESYSTEM_DISK=s3
TRUSTED_PROXIES=127.0.0.1
DB_MAX_CONNECTIONS=20
```

- `TRUSTED_PROXIES` harus memuat semua proxy. Kalau memakai Cloudflare, tambahkan juga rentang IP Cloudflare. Kalau kosong, semua pengunjung dianggap satu IP dan batas login terpakai bersama.
- Tambahkan `https://<domain>/auth/google/callback` di Google Cloud Console.
- Taruh `public/`, `resources/views/`, dan `storage/` di sebelah binary. Jangan bawa `public/hot`.
- Backup database, jalankan `./mekara migrate --force`, lalu nyalakan server.
- Scheduler wajib jalan: cron `* * * * * cd /path && ./mekara schedule:run`. Tanpa ini ujian yang ditinggal tidak tertutup dan pembayaran yang notifikasinya hilang tidak terkejar.
- Queue worker belum diperlukan, karena belum ada job antrean.

## 5. Load test

`node tests/load/exam.mjs <siswa> <detik> <url>` menjalankan alur login, dashboard, mulai ujian, simpan jawaban, selesai, dan hasil. Jalankan ke server demo, atau ke server staging dengan spesifikasi sama seperti production. Jangan ke production, karena script ini memakai login demo.

Hasil di laptop, 23 Des 2026, server demo build release:

| Siswa bersamaan | Konten | Request | Gagal | Simpan jawaban p95 | Memori server |
|-|-|-|-|-|-|
| 100 | 1 subtes, 20 soal | 2.048 | 0 | 30 ms | 61 MB |
| 500 | Simulasi 140 soal | 12.158 | 0 | 40 ms | 77 MB |

Laptop ini punya 20 core dan databasenya lokal, jadi angka VPS akan lebih lambat. Ulangi di server aslinya sebelum go live.
