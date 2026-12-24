# Panduan deploy Mekara

Dari server kosong sampai `mekarasnbt.my.id` online, dikerjakan berurutan. Tulisan `<seperti ini>` diganti dengan nilaimu.

**Repo ini publik.** Jangan tulis IP server, password, atau key di file mana pun di repo. Simpan semuanya di password manager.

## Gambaran besar

| | Staging | Production |
|-|-|-|
| Alamat | `dev.mekarasnbt.my.id` | `mekarasnbt.my.id` |
| Branch | `staging` | `main` |
| Folder server | `/srv/mekara/staging` | `/srv/mekara/production` |
| Database | sendiri | sendiri |
| Project Google | `mekara-dev` | `mekara` |
| Bucket R2 | `mekara-dev` | `mekara-production` |
| Midtrans | Sandbox | Production |

Branch `dev` untuk mengembangkan fitur. Branch ini dites otomatis, tetapi tidak di-deploy.

```
dev  ->  staging  ->  main
tes      tes, lalu    tes, tunggu persetujuanmu,
         deploy       backup, lalu deploy
```

- GitHub yang mengetes dan membangun aplikasi. Server hanya mengunduh hasilnya, jadi RAM 2 GB cukup.
- Pengunjung masuk lewat Cloudflare Tunnel. Server hanya membuka port SSH, tanpa port 80 dan 443.
- Rahasia aplikasi hanya ada di `.env` di server. GitHub hanya menyimpan data untuk masuk ke server.
- Kunci SSH milik GitHub hanya bisa menjalankan deploy, tidak bisa membuka terminal server.

## 1. Domain ke Cloudflare

1. Di Hostinger, pastikan **DNSSEC** domain dalam keadaan mati. Kalau masih aktif saat nameserver diganti, domain bisa tidak terbuka.
2. Di Cloudflare, buka **Domains > Onboard a domain**, isi `mekarasnbt.my.id`, lalu pilih paket Free.
3. Di halaman DNS Records, hapus record `A`, `AAAA`, atau `CNAME` bawaan parkir Hostinger untuk `@` dan `www`. Kalau kamu memakai email dengan domain ini, jangan hapus record `MX` dan `TXT`.
4. Di Hostinger, buka pengaturan **Nameservers** domain, lalu ganti dengan dua nameserver dari Cloudflare. Salin persis.
5. Tunggu sampai statusnya **Active** di Cloudflare. Bisa sampai 24 jam. Sambil menunggu, lanjut ke langkah 2.

## 2. Siapkan server

### 2.1 Masuk pertama kali

Pakai username dan password atau kunci yang kamu tentukan saat membeli server di portal Biznet Gio:

```bash
ssh <user-server>@<ip-server>
```

Kalau portal Biznet punya pengaturan firewall, izinkan hanya port 22 (TCP) dari luar.

### 2.2 Kunci SSH pribadimu

Lewati bagian ini kalau kamu sudah masuk memakai kunci. Di **laptop**:

```bash
ssh-keygen -t ed25519 -f ~/.ssh/mekara_admin
ssh-copy-id -i ~/.ssh/mekara_admin.pub <user-server>@<ip-server>
ssh -i ~/.ssh/mekara_admin <user-server>@<ip-server>
```

Lanjutkan hanya kalau perintah terakhir berhasil masuk.

### 2.3 Update, swap, dan zona waktu

Di **server**:

```bash
sudo apt update && sudo apt upgrade -y
sudo apt install -y ufw fail2ban unattended-upgrades ca-certificates curl
sudo dpkg-reconfigure -plow unattended-upgrades
sudo timedatectl set-timezone Asia/Jakarta

sudo fallocate -l 2G /swapfile
sudo chmod 600 /swapfile
sudo mkswap /swapfile
sudo swapon /swapfile
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

### 2.4 Firewall dan SSH

```bash
sudo ufw default deny incoming
sudo ufw default allow outgoing
sudo ufw allow OpenSSH
sudo ufw enable
sudo systemctl enable --now fail2ban
```

Matikan login dengan password:

```bash
sudo tee /etc/ssh/sshd_config.d/00-mekara.conf <<'EOF'
PasswordAuthentication no
KbdInteractiveAuthentication no
PermitRootLogin prohibit-password
EOF
sudo sshd -t && sudo systemctl restart ssh
```

> **Jangan tutup terminal ini dulu.** Buka terminal kedua dan pastikan kamu masih bisa masuk. Kalau gagal, hapus file tadi lewat terminal pertama, lalu restart ssh lagi.

### 2.5 Docker

```bash
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
sudo chmod a+r /etc/apt/keyrings/docker.asc
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu $(. /etc/os-release && echo "$VERSION_CODENAME") stable" | sudo tee /etc/apt/sources.list.d/docker.list
sudo apt update
sudo apt install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
sudo docker run --rm hello-world
```

### 2.6 User deploy dan folder

```bash
sudo adduser --disabled-password --gecos "" deploy
sudo usermod -aG docker deploy
sudo install -d -o root -g root -m 755 /srv/mekara /srv/mekara/bin
sudo install -d -o deploy -g deploy -m 750 /srv/mekara/staging /srv/mekara/production /srv/mekara/tunnel
sudo docker network create mekara-staging-edge
sudo docker network create mekara-production-edge
```

### 2.7 Salin file dari repo

Di **laptop**, dari folder project:

```bash
scp -i ~/.ssh/mekara_admin -r deploy <user-server>@<ip-server>:/tmp/mekara-deploy
```

Di **server**:

```bash
cd /tmp/mekara-deploy
sudo install -o root -g root -m 755 bin/* /srv/mekara/bin/
for e in staging production; do
  sudo install -o root -g deploy -m 640 docker-compose.yml /srv/mekara/$e/docker-compose.yml
  sudo install -o deploy -g deploy -m 600 env.example /srv/mekara/$e/.env
done
sudo install -o root -g deploy -m 640 tunnel.docker-compose.yml /srv/mekara/tunnel/docker-compose.yml
sudo install -o deploy -g deploy -m 600 /dev/null /srv/mekara/tunnel/.env
sudo install -o deploy -g deploy -m 600 backup.env.example /srv/mekara/production/backup.env
rm -r /tmp/mekara-deploy
```

Perintah untuk `.env` di atas **menimpa** isinya. Jalankan hanya saat pemasangan pertama. Kalau nanti `docker-compose.yml` atau isi `deploy/bin` berubah, salin ulang file itu saja.

## 3. Google Login

Buat atau buka project di [Google Cloud Console](https://console.cloud.google.com/), lalu **APIs & Services > Credentials > Create credentials > OAuth client ID**, tipe **Web application**.

| | Staging | Production |
|-|-|-|
| Project | `mekara-dev` (yang sekarang) | `mekara` (buat baru) |
| Authorized redirect URI | `https://dev.mekarasnbt.my.id/auth/google/callback` | `https://mekarasnbt.my.id/auth/google/callback` |
| Status aplikasi | Testing | **In production** |

- Di `mekara-dev`, biarkan alamat `http://localhost:8000/auth/google/callback` untuk laptop.
- Status **Testing** hanya mengizinkan email yang kamu daftarkan sebagai test user. Ini cocok untuk staging.
- Di project `mekara`, klik **Publish app**. Kalau tidak, siswa tidak bisa login.

## 4. Cloudflare R2

1. Di Cloudflare **R2**, siapkan tiga bucket. Semuanya jangan dibuka untuk publik.

   | Bucket | Untuk |
   |-|-|
   | `mekara-dev` | staging dan laptop (yang sekarang) |
   | `mekara-production` | production |
   | `mekara-backup` | backup database production |

2. Di R2 **Overview > Account Details**, klik **Manage** di sebelah API Tokens. Buat **tiga token** dengan izin **Object Read & Write**, masing-masing dibatasi ke satu bucket. Dengan begitu, token staging yang bocor tidak bisa membuka file production.
3. Simpan Access Key ID dan Secret Access Key. Keduanya hanya ditampilkan sekali.
4. Endpoint ketiganya sama: `https://<account-id>.r2.cloudflarestorage.com`.
5. Di bucket `mekara-backup`, tambahkan **Object lifecycle rule** untuk menghapus file yang lebih tua dari 30 hari.

## 5. Midtrans

Pilih lingkungan **Sandbox** atau **Production** di dashboard sebelum menyalin key. Keduanya punya Server Key sendiri.

| | Staging | Production |
|-|-|-|
| Lingkungan | Sandbox | Production |
| `MIDTRANS_PRODUCTION` | `false` | `true` |
| Payment Notification URL | `https://dev.mekarasnbt.my.id/webhooks/midtrans` | `https://mekarasnbt.my.id/webhooks/midtrans` |

Payment Notification URL ada di menu **Settings** (Configuration atau Payment). Isi dan periksa di kedua lingkungan.

Selama akun production belum disetujui, kosongkan `MIDTRANS_SERVER_KEY` di production. Website tetap jalan, dan pembeli melihat pesan "Pembayaran belum aktif".

### Simulasi bayar di staging

Simulator QRIS: **https://simulator.sandbox.midtrans.com/v2/qris/index**

1. Beli paket di `dev.mekarasnbt.my.id` sampai QR muncul.
2. Klik kanan gambar QR, lalu **Copy image address**.
3. Tempel di simulator, klik **Scan QR**, lalu bayar.
4. Halaman bayar harus berubah menjadi lunas tanpa di-refresh.

Kalau simulator menolak, coba versi lamanya: https://simulator.sandbox.midtrans.com/qris/index. **Jangan** scan QR sandbox memakai GoPay atau m-banking sungguhan.

## 6. Isi `.env` di server

```bash
sudo -u deploy nano /srv/mekara/staging/.env
sudo -u deploy nano /srv/mekara/production/.env
```

| Nama | Staging | Production |
|-|-|-|
| `COMPOSE_PROJECT_NAME` | `mekara-staging` | `mekara-production` |
| `IMAGE` | `ghcr.io/jokiruang/mekara` | sama |
| `APP_MEMORY` | `256m` | `512m` |
| `DB_MEMORY` | `256m` | `512m` |
| `DB_SHARED_BUFFERS` | `64MB` | `128MB` |
| `APP_NAME` | `'Mekara Staging'` | `'Mekara SNBT'` |
| `APP_KEY` | kunci baru | kunci baru yang lain |
| `APP_URL` | `https://dev.mekarasnbt.my.id` | `https://mekarasnbt.my.id` |
| `LOG_LEVEL` | `info` | `info` |
| `SESSION_LIFETIME` | `120` | `120` |
| `TRUSTED_PROXIES` | `'*'` | `'*'` |
| `POSTGRES_USER` | `mekara` | `mekara` |
| `POSTGRES_PASSWORD` | password baru | password baru yang lain |
| `POSTGRES_DB` | `mekara` | `mekara` |
| `DB_MAX_CONNECTIONS` | `10` | `20` |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` | token `mekara-dev` | token `mekara-production` |
| `AWS_DEFAULT_REGION` | `auto` | `auto` |
| `AWS_BUCKET` | `mekara-dev` | `mekara-production` |
| `AWS_ENDPOINT` | endpoint R2 | endpoint R2 |
| `AWS_USE_PATH_STYLE_ENDPOINT` | `true` | `true` |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | project `mekara-dev` | project `mekara` |
| `MIDTRANS_SERVER_KEY` | key Sandbox | key Production, atau kosong |
| `MIDTRANS_PRODUCTION` | `false` | `true` |
| `WHATSAPP_NUMBER` | `6285713653038` | `6285713653038` |

- `APP_KEY`: jalankan `laravel key:generate --show` di laptop, sekali untuk tiap lingkungan.
- `POSTGRES_PASSWORD`: jalankan `openssl rand -hex 24`. Jangan memakai simbol, karena nilainya masuk ke alamat database. Password ini hanya dibaca saat database pertama kali dibuat.
- Simpan salinan kedua `.env` di password manager.
- `TRUSTED_PROXIES='*'` aman di sini karena aplikasi hanya bisa dihubungi oleh Tunnel.

Isi juga `/srv/mekara/production/backup.env`: `BACKUP_BUCKET=mekara-backup`, token `mekara-backup`, dan endpoint R2. Di file ini jangan memakai tanda kutip.

## 7. Cloudflare Tunnel

1. Buka **Networking > Tunnels > Create Tunnel**, beri nama `mekara`.
2. Di bagian perintah pemasangan, salin **hanya tokennya**, yaitu teks panjang yang diawali `eyJ`. Jangan jalankan perintahnya.
3. Simpan dan nyalakan di server:

   ```bash
   sudo -u deploy nano /srv/mekara/tunnel/.env
   # isi: TUNNEL_TOKEN=eyJ...
   sudo -u deploy sh -c 'cd /srv/mekara/tunnel && docker compose up -d'
   ```

4. Setelah status tunnel **Healthy**, buka **Routes > Add route > Published application** dan tambahkan dua alamat:

   | Subdomain | Domain | Service URL |
   |-|-|-|
   | `dev` | `mekarasnbt.my.id` | `http://mekara-staging:8000` |
   | kosong | `mekarasnbt.my.id` | `http://mekara-production:8000` |

5. Di menu **DNS**, pastikan `dev` dan `@` sudah mengarah ke tunnel.
6. Di **SSL/TLS > Edge Certificates**, nyalakan **Always Use HTTPS**.

Sebelum deploy pertama, website masih menampilkan error 502. Itu normal.

**Sebaiknya kunci staging:** lewat Cloudflare Access, izinkan hanya email tim untuk `dev.mekarasnbt.my.id`. Tambahkan satu aplikasi lagi untuk path `webhooks/midtrans` dengan policy **Bypass** untuk semua orang. Tanpa itu, notifikasi Midtrans ikut terblokir.

## 8. Hubungkan GitHub

### 8.1 Kunci SSH untuk GitHub

Di **laptop**, buat dua kunci tanpa passphrase:

```bash
ssh-keygen -t ed25519 -N "" -C github-staging -f ~/.ssh/mekara_gh_staging
ssh-keygen -t ed25519 -N "" -C github-production -f ~/.ssh/mekara_gh_production
cat ~/.ssh/mekara_gh_staging.pub ~/.ssh/mekara_gh_production.pub
```

Di **server**:

```bash
sudo install -d -o deploy -g deploy -m 700 /home/deploy/.ssh
sudo -u deploy nano /home/deploy/.ssh/authorized_keys
```

Isi dua baris ini, lalu ganti bagian akhirnya dengan isi file `.pub` yang sesuai:

```
restrict,command="/srv/mekara/bin/mekara-deploy staging" ssh-ed25519 AAAA... github-staging
restrict,command="/srv/mekara/bin/mekara-deploy production" ssh-ed25519 AAAA... github-production
```

```bash
sudo chmod 600 /home/deploy/.ssh/authorized_keys
```

Awalan `restrict,command=...` wajib ada. Bagian itulah yang membatasi kunci hanya untuk deploy.

### 8.2 Identitas server

Di **laptop**:

```bash
ssh-keyscan -t ed25519 <ip-server> > /tmp/mekara_known_hosts
ssh-keygen -lf /tmp/mekara_known_hosts
```

Di **server**, jalankan `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub`. Kode `SHA256:...` dari keduanya harus sama.

### 8.3 Environment di GitHub

Di repo, buka **Settings > Environments** dan buat dua environment:

| | `staging` | `production` |
|-|-|-|
| Deployment branches | hanya `staging` | hanya `main` |
| Required reviewers | tidak perlu | **isi dirimu** |
| Variable `APP_URL` | `https://dev.mekarasnbt.my.id` | `https://mekarasnbt.my.id` |
| Secret `SSH_PRIVATE_KEY` | isi file `mekara_gh_staging` | isi file `mekara_gh_production` |
| Secret `SSH_KNOWN_HOSTS` | isi `/tmp/mekara_known_hosts` | sama |
| Secret `SSH_HOST` | IP server | IP server |
| Secret `SSH_USER` | `deploy` | `deploy` |

Lalu di **Settings**:

- **Secrets and variables > Actions > Variables**: tambahkan variable repo `DEPLOY_ENABLED` dengan isi `true`. Selama belum ada, workflow hanya menjalankan tes.
- **Branches** atau **Rules**: lindungi `main` dan `staging`. Larang force push dan wajibkan pull request untuk `main`.
- **Code security**: nyalakan **Secret scanning** dan **Push protection**.

Kalau repo nanti dibuat private, environment secrets dan required reviewers butuh paket GitHub berbayar.

## 9. Deploy staging

1. Di GitHub, buka **Actions > CD**, pilih run terakhir branch `staging`, lalu **Re-run all jobs**. Bisa juga dengan push commit baru ke `staging`.
2. Tunggu CI, Image, dan Deploy hijau. Pertama kali lebih lama karena belum ada cache.
3. Buka `https://dev.mekarasnbt.my.id`, lalu login dengan akun calon Superadmin.
4. Jadikan akun itu Superadmin:

   ```bash
   sudo -u deploy /srv/mekara/bin/mekara staging exec app ./mekara accounts:make-superadmin <email>
   ```

5. Uji: login, upload gambar soal, beli paket dengan [simulator](#simulasi-bayar-di-staging), kerjakan ujian, lihat hasil. Daftar lengkapnya di [uji-dan-deploy.md](uji-dan-deploy.md).

## 10. Deploy production

1. Buat pull request dari `staging` ke `main`, lalu merge setelah tesnya hijau.
2. Buka **Actions > CD**. Job Deploy menunggu, klik **Review deployments > Approve**.
3. Buka `https://mekarasnbt.my.id`, login, lalu jadikan akunmu Superadmin seperti langkah 9.4 dengan `production`.
4. Kalau belum mau dibuka untuk umum, nyalakan **Coming Soon** dari Settings Superadmin.
5. Setelah Midtrans production disetujui, isi key-nya di `.env`, lalu:

   ```bash
   sudo -u deploy /srv/mekara/bin/mekara production up -d app
   ```

   Beli satu paket murah dengan uang sungguhan. Cek statusnya di aplikasi dan di dashboard Midtrans.

### Backup otomatis

Isi dulu `/srv/mekara/production/backup.env` (langkah 6). Di **laptop**, dari folder project:

```bash
scp -i ~/.ssh/mekara_admin deploy/bin/mekara-backup deploy/systemd/mekara-backup.* <user-server>@<ip-server>:/tmp/
```

Di **server**:

```bash
sudo install -o root -g root -m 755 /tmp/mekara-backup /srv/mekara/bin/
sudo install -o root -g root -m 644 /tmp/mekara-backup.service /tmp/mekara-backup.timer /etc/systemd/system/
rm /tmp/mekara-backup /tmp/mekara-backup.service /tmp/mekara-backup.timer
sudo rm -f /etc/cron.d/mekara-backup
sudo systemctl daemon-reload
sudo systemctl enable --now mekara-backup.timer
```

Coba sekarang, lalu pastikan filenya muncul di bucket `mekara-backup`:

```bash
sudo systemctl start mekara-backup.service
sudo journalctl -u mekara-backup.service -n 20 --no-pager
```

Backup berjalan tiap pukul 02.30 dan sebelum setiap deploy production. Server menyimpan 7 hari terakhir, R2 menyimpan 30 hari. Cek sebulan sekali bahwa file terbaru memang ada di R2.

## 11. Kerja sehari-hari

```bash
git switch dev
# ubah kode, commit, lalu:
git push
```

Setelah tes di `dev` hijau, buat pull request `dev` ke `staging`, coba di `dev.mekarasnbt.my.id`, lalu pull request `staging` ke `main`. Pakai **merge commit**, bukan squash, supaya ketiga branch tidak saling konflik.

Perintah di server. Singkat dulu dengan `alias mekara='sudo -u deploy /srv/mekara/bin/mekara'`:

| Kebutuhan | Perintah |
|-|-|
| Status | `mekara production ps` |
| Log | `mekara production logs -f --tail 100 app` |
| Setelah mengubah `.env` | `mekara production up -d app` |
| Restart | `mekara production restart app` |
| Pemakaian memori | `sudo docker stats --no-stream` |
| Jadwal backup | `systemctl list-timers mekara-backup.timer` |
| Hasil backup terakhir | `sudo journalctl -u mekara-backup.service -n 20 --no-pager` |
| Masuk database | `mekara production exec postgres psql -U mekara mekara` |

Jangan jalankan `down -v`. Perintah itu **menghapus database**.

### Kembali ke versi lama

Kalau versi baru gagal menyala, server otomatis kembali ke versi sebelumnya. Untuk kembali secara manual, pakai commit SHA lengkap yang pernah di-deploy:

```bash
sudo -u deploy /srv/mekara/bin/mekara-deploy production <commit-sha> </dev/null
```

Perubahan struktur database tidak ikut kembali. Image lama disimpan sekitar 14 hari di server.

### Memulihkan database

Ini menimpa data production dengan isi backup. Buat backup baru dulu, dan pastikan nama filenya benar.

```bash
sudo -u deploy /srv/mekara/bin/mekara-backup lokal
sudo ls -lh /srv/mekara/production/backups

mekara production stop app
sudo cat /srv/mekara/production/backups/<nama>.dump | mekara production exec -T postgres \
  pg_restore -U mekara -d mekara --clean --if-exists --no-owner --exit-on-error
mekara production up -d app
```

## 12. Kalau ada masalah

| Gejala | Periksa |
|-|-|
| Error 1033 | Tunnel mati: `sudo -u deploy sh -c 'cd /srv/mekara/tunnel && docker compose logs --tail 50'` |
| Error 502 | Aplikasi mati atau Service URL salah: `mekara staging ps` |
| `400 Bad Request` | `APP_URL` tidak sama dengan alamat yang dibuka |
| `required variable ... is missing` | Nilai itu masih kosong di `.env` |
| `redirect_uri_mismatch` saat login | Alamat callback di Google belum persis sama |
| Login ditolak di staging | Email belum menjadi test user di `mekara-dev` |
| Gambar gagal di-upload | Token, bucket, atau endpoint R2 |
| Sudah bayar, status tidak berubah | Payment Notification URL, lalu log aplikasi |
| `password authentication failed` | `POSTGRES_PASSWORD` diubah setelah database dibuat |
| Deploy: `Permission denied (publickey)` | `authorized_keys` dan secret `SSH_PRIVATE_KEY` |
| Deploy: `Host key verification failed` | Isi ulang `SSH_KNOWN_HOSTS` |

Saat bertanya, sertakan langkah yang gagal, pesan errornya, dan `mekara <lingkungan> logs --tail 100 app`. Tutupi dulu key, password, dan token.

## Daftar cek sebelum dibuka

- [ ] Login SSH dengan password ditolak
- [ ] `sudo ufw status` hanya menampilkan OpenSSH
- [ ] `http://<ip-server>` tidak bisa dibuka
- [ ] Kedua `.env` berbeda `APP_KEY`, password database, token R2, dan key Midtrans
- [ ] Backup sudah muncul di R2 dan pernah dicoba dipulihkan di staging
- [ ] 2-Step Verification aktif di Google, GitHub, Cloudflare, Hostinger, Biznet, dan Midtrans
- [ ] Satu pembayaran asli berhasil dan tercatat
