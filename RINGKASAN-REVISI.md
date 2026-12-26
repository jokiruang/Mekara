# Ringkasan revisi Mekara, 25 Desember 2026

Semua perubahan ada di branch `dev`, belum di-deploy.
Hasil cek: tes, clippy, typecheck, lint, dan build lolos. Tampilan utama sudah dibuka di Chrome memakai database demo.

Path di bawah dihitung dari `src/`, kecuali disebut lain. `fe` = `src/frontend`, `be` = `src/backend`.

## Yang perlu kamu lakukan

1. **Midtrans production belum bisa kupastikan.** `/srv/mekara/production/.env` hanya bisa dibaca root. Jalankan di server:

   ```sh
   sudo grep -E '^MIDTRANS_PRODUCTION=' /srv/mekara/production/.env
   sudo awk -F= '/^MIDTRANS_SERVER_KEY=/{print (length($2)>2?"terisi":"KOSONG")}' /srv/mekara/production/.env
   ```

   Aktif kalau baris pertama `true` dan key-nya terisi dengan Server Key **production** dari dashboard Midtrans.
2. **Jalankan migrasi** (`laravel migrate`) di lokal dan saat deploy. Ada satu migrasi baru untuk pilihan "tahu Mekara dari mana".
3. **Google Search Console:** pilih tipe Domain, verifikasi lewat TXT di DNS Hostinger, lalu kirim `https://mekarasnbt.my.id/sitemap.xml`. Google baru bisa mengindeks setelah coming soon dimatikan, karena sekarang semua halaman membalas 503.

## Halaman siswa

| No | Hasil | Cek kodenya |
| --- | --- | --- |
| 1, 2 | Judul `Mekara \| [nama halaman]`, deskripsi, canonical, gambar share, data terstruktur produk, sitemap, dan robots. Halaman pribadi dan panel tidak ikut diindeks. | `seo.rs`, `routes.rs`, `be/catalog/http/storefront.rs`, `public/og.png` |
| 3 | Login jadi popup dan setelah login kembali ke halaman asal. | `fe/feature/auth/component/LoginPopup.vue`, `fe/hooks/use-popup.ts` |
| 4 | Navbar hilang saat coming soon atau maintenance. Link yang belum bisa dibuka jadi abu-abu. | `fe/layout/StatusPage.vue`, `fe/layout/SiteFooter.vue`, `be/settings/domain/site_mode.rs` |
| 5 | Logo Twitter jadi X. Semua ikon sosial memakai abu-abu yang sama (`#4D4D4D`). | `fe/layout/SiteFooter.vue` |
| 6, 10 | Hubungi Kami dan Pusat Bantuan jadi popup. | `fe/feature/info/component/ContactPopup.vue` |
| 7 | Dropdown "tahu dari mana" selalu ke bawah, scroll hanya kalau tidak muat. | `fe/app.css`, `fe/feature/profile/` |
| 8 | Popup keluar dari tombol dan kembali ke tombol. | `fe/shared/component/BrandPopup.vue` |
| 9 | Field catatan (opsional) dihapus. | `fe/feature/profile/container/OnboardingContainer.vue` |
| 11 | Login otomatis setelah sesi habis, sampai 7 hari sejak login Google. Berlaku untuk siswa dan admin. | `app.rs`, `be/accounts/http/middleware.rs`, `be/accounts/domain/session.rs` |
| 12 | Dashboard dihapus. Pemberitahuan dan status klaim pindah ke Paket Saya, dan `/dashboard` diarahkan ke sana. | `fe/feature/tryout/container/TryoutListContainer.vue`, `be/exam/http/` |
| 13 | Tombol di coming soon jadi "Join Community" (biru) ke grup WA. | `fe/pages/ComingSoon.vue` |

Tambahan dari Google Docs: ikon situs, konfirmasi logout, dropdown navbar tidak lagi tertutup tab, QRIS tidak gepeng, ikon di kartu hasil, tombol bintang persegi dengan animasi (`fe/components/ui/StarToggle.vue`), dan pembahasan satu soal per layar dengan navigasi nomor (`fe/feature/result/`).

**Download Materi** sekarang langsung mengunduh file PDF, bukan membuka halaman cetak. Isinya soal, gambar, kunci, pembahasan, dan trik cepat. Syaratnya tetap: tryout sudah selesai dikerjakan dan aksesnya bukan dari klaim. Unduhan dibatasi 10 kali per menit, dan server membuat paling banyak 2 PDF sekaligus supaya ujian tidak terganggu. Tampilannya diatur di `resources/pdf/material.typ`, prosesnya di `be/exam/infrastructure/material_pdf.rs`.

### Jawaban pertanyaanmu

- **Refresh token (11):** framework ini memakai sesi, bukan access token, jadi padanannya adalah cookie "ingat saya" yang terenkripsi. Saat sesi habis, cookie itu membuat sesi baru tanpa login ulang. Logout menghapusnya, dan akun yang diblokir tetap tertolak. Untuk admin, sesi 30 menit diperpanjang otomatis dan tercatat di Activity Logs sebagai `auth.session_renewed`. Aksi sensitif seperti refund tetap meminta konfirmasi Google kalau konfirmasi terakhir sudah lewat 15 menit.
- **Kekuatan (14):** "Kekuatan per Subtes", yaitu persentase jawaban benar tiap subtes dari percobaan pertama, diurutkan dari yang terkuat.
- **Ringkasan dan deskripsi (15):** ringkasan maksimal 300 karakter, tampil di kartu katalog dan hasil pencarian Google. Deskripsi maksimal 5.000 karakter, tampil di halaman detail produk.

## Halaman admin

| No | Hasil | Cek kodenya |
| --- | --- | --- |
| 1 | Soal baru langsung tampil sebagai nomor aktif, tombol `+` di kanannya. Ada tombol "Simpan & Lanjut". | `fe/feature/content/container/QuestionContainer.vue` |
| 2 | Import ZIP berisi CSV atau Excel dan gambar. Soal langsung jadi beserta gambarnya. | `be/content/infrastructure/import_package.rs`, `be/content/application/import.rs` |
| 3 | Ikon import dibetulkan, juga di Import Biaya. | `QuestionContainer.vue`, `TransactionContainer.vue` |
| 4 | "Batal arsip" untuk konten dan produk. | `be/content/application/service.rs`, `be/catalog/application/service.rs` |
| 5 | Hapus benar-benar menghapus. Ada juga tombol Hapus di menu tiap baris. | `be/content/infrastructure/pg_content_repository.rs` (`usage`, `delete`) |
| 6 | Belum terjawab, lihat bagian atas. | |

**Kenapa dulu tidak terhapus:** semua konten yang pernah ditandai Siap hanya diarsipkan, walau belum pernah dipakai. Sekarang konten tetap diarsipkan hanya kalau sudah dimiliki atau dikerjakan siswa, produknya masih dijual, atau produknya sudah punya pesanan atau klaim. Alasannya ditulis di dialog.

**Batal arsip:** konten kembali ke Siap, atau Draft kalau belum pernah terbit. Produk kembali ke "tidak terbit", jadi tidak langsung dijual.

### Template import

Unduh dari tombol **Import** di halaman soal, pilih "ZIP + gambar". Isinya `soal.csv`, folder `gambar/`, dan `BACA-DULU.txt`. Tulis nama file gambar di kolom `gambar`. File dari template lama tetap bisa dipakai.
Batas: ZIP 50 MB, 500 soal, 2 MB per gambar. Gambar yang kurang dilaporkan per baris sebelum disimpan.

## Keputusan yang perlu kamu tahu

- **Konten subtes tanpa tombol `+`:** mengikuti catatan di docs. Nomor berikutnya selalu tampil, jadi soal tetap bisa ditambah.
- **`/login` masih ada** sebagai halaman polos berisi popup yang sama. Dipakai saat halaman butuh login, dan supaya admin bisa masuk ketika coming soon.
- **Tentang Mekara tetap bisa dibuka** saat coming soon, tanpa navbar.
- **Dropdown di Firefox, Safari, dan HP** memakai tampilan bawaan perangkat, jadi arah bukanya tidak bisa diatur.
