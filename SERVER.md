# Referensi Server — Mengacu pada Proyek QiOS

Dokumen ini mencatat spesifikasi dan pola konfigurasi server yang diambil dari proyek referensi `QiOS` untuk digunakan pada **SIAAP (*Sistem Informasi dan Aplikasi Administrasi Perbendaharaan*) — SD Kreatif Cendekia**.

## 1. Host, Hardware, & Jaringan Server (Terverifikasi 2026-11-27)
- **Perangkat Aktual:** `Raspberry Pi 3 Model B Plus Rev 1.3` (`aarch64`, Linux `6.18.50+rpt-rpi-v8`)
- **Memori & Thermal:** RAM **`905 MiB`** (~1 GB; tersedia ~`605 MiB`), Swap `1.3 GiB` (`zram0` + `rpi-swap`), suhu `51.5 °C`, `vcgencmd get_throttled=0x80000` *(tidak ada undervoltage; hanya pernah menyentuh soft temp limit)*.
- **Storage & SSD Tambahan:**
  - **MicroSD (`mmcblk0`):** `14.8 GB` (`/` sisa `7.9 GB` / terpakai `42%`) — untuk OS Debian.
  - **SSD Tambahan (`sda1` — V-GEN 128 GB via USB SATA `VL701`):** `117 GB` `ext4` (label `TAPCENDEKIA`), ter-mount di **`/data`** (`defaults,noatime,nofail 0 2`), **sisa `111 GB` (baru terpakai `193 MB` / `1%`)**.
  - **Posisi Layanan di SSD Saat Ini:**
    - MariaDB `datadir` **sudah di SSD**: `/data/mysql/` (`MariaDB 11.8.9`, `bind_address=0.0.0.0`, port `3306`, `innodb_buffer_pool_size=128 MB`, database aktif: `kios_db`, `pos_assalam`).
    - Web root Apache **sudah di-bind ke SSD**: `/data/www/html` → `/var/www/html` (saat ini berisi aplikasi root `QiOS`).
- **Web Server & Runtime:**
  - **Apache2** (port `80` & `443` aktif) + **PHP 8.4.28** (`mod_php8.4` + `Zend OPcache`, `pdo_mysql`, `mysqli`, `gd`, `mbstring`, `zip`, `openssl`, `xml`).
  - **Catatan Konfigurasi Apache Saat Ini:** `mod_rewrite` **belum aktif** dan `/var/www/` masih `AllowOverride None`. Di server juga tidak terpasang `git`, `composer`, `node`, `npm`, maupun `docker` — sehingga build Vite & `composer install` wajib dilakukan di PC developer, bukan di Raspberry Pi.
- **IP Server di Sekolah (LAN Utama):** `192.168.1.254` (`eth0`) *(satu-satunya alamat server yang dipakai aplikasi di SD Kreatif Cendekia)*
- **Pola URL Web Server:** `http://<ipserver>/siaap/`
  - Akses di sekolah: `http://192.168.1.254/siaap/`
  - Akses dev lokal: `http://localhost/siaap/`
- *Catatan Developer Saja:* Selama masa pembuatan jarak jauh dari luar sekolah, SSH/tunnel developer sementara mengakses perangkat ini melalui alamat remote luar (`100.88.230.65`). **Aplikasi SIAAP yang berjalan di SD Kreatif Cendekia (Web maupun Xojo Desktop) TIDAK memiliki hubungan, fallback, ataupun ketergantungan sama sekali dengan IP tersebut.**

> [!IMPORTANT]
> **Aturan Mutlak Jaringan Produksi SD Cendekia (`192.168.1.254`):**
> 1. **Nol Referensi ke IP Remote Developer di Aplikasi Produksi:** Kode PHP/Laravel, JS, Xojo Desktop, installer, maupun `.env`/`config.ini` produksi **dilarang keras** mengandung atau melakukan fallback ke IP remote developer. Di SD Cendekia, default rilis aplikasi **hanya** memakai `192.168.1.254`, dan di Xojo disediakan menu **Pengaturan Server (`Cek Host` & `Simpan Host`)** sehingga alamat server tetap dinamis di mana pun aplikasi diuji atau dijalankan tanpa edit kode.
> 2. **URL & Aset Web Bersifat Relatif / Mengikuti `HTTP_HOST`:** Gunakan path relatif atau deteksi dinamis dari `$_SERVER['HTTP_HOST']` agar selalu mengikuti alamat lokal yang dibuka browser tanpa hardcode IP.
> 3. **Koneksi Database di Server Raspberry Pi Memakai `127.0.0.1`:** Karena PHP dan MariaDB berjalan di mesin Raspberry Pi yang sama, backend di server selalu memprioritaskan `127.0.0.1` / `localhost`.
> 4. **Pisahkan Konfigurasi Dev Lokal (`.gitignore`):** Jika saat pengembangan dari PC developer memakai host berbeda, simpan hanya di file override lokal (`.env` / `config.local.ini` yang masuk `.gitignore`) agar tidak pernah ikut ter-deploy ke server SD Cendekia.

## 2. Stack Aplikasi & Database Terpilih (Keputusan: Opsi 1 — Laravel Full-Stack)
- **Backend & Full-Stack Framework:** **Laravel (kompatibel PHP 8.4 terpasang di server)** dengan arsitektur server mengacu pada infrastruktur **Raspberry Pi `QiOS`** (Apache2 + PHP + MariaDB di mesin yang sama, tanpa Node.js daemon di produksi).
- **Frontend Stack:** **Blade + Tailwind CSS + Alpine.js** *(lebih ringan dan bebas masalah routing subfolder `/siaap/` dibanding Livewire di server RAM 905 MiB; aset CSS/JS/ikon/chart di-build via Vite pada PC developer lalu di-bundle lokal)*.
- **Database Server:** MySQL / MariaDB pada port `3306` dengan database **`siaap_db`**.
- **Paket Ekspor & Jadwal Otomatis (Rekomendasi Ekosistem Laravel):**
  - PDF Laporan RKAS & Kuitansi: `barryvdh/laravel-dompdf` (atau setara)
  - Excel RKAS & Template Impor/Ekspor (`.xlsx` berformat rapi, tanpa CSV): `maatwebsite/excel` (`phpoffice/phpspreadsheet` — didukung penuh oleh ekstensi `zip`, `xml`, `gd` PHP 8.4 di server).
  - Auto-billing SPP tanggal 1 & pengingat H-3/H+1: Laravel Task Scheduler (`schedule:run` via cron server).
- **Koneksi Produksi vs Dev Jarak Jauh:**
  - Produksi di Raspberry Pi memakai `DB_HOST=127.0.0.1`, `DB_PORT=3306`, `DB_DATABASE=siaap_db` di file `.env` server (tidak masuk Git).
  - Untuk Laravel di subfolder `/siaap/`, pastikan konfigurasi web server (`Alias` ke folder `/data/siaap/public/`) dan `APP_URL`/asset/route tetap dinamis mengikuti host request masuk (tidak pernah hardcode IP tertentu).
  - *Catatan:* Starter PHP Native awal di workspace (`index.php`, `config/`, `api/`) merupakan fondasi awal koneksi sebelum di-inisialisasi menjadi proyek Laravel penuh.

## 3. Prinsip Teknis Wajib (Apapun Stack Pilihannya)
Aturan ini **wajib** dipenuhi pada setiap fase pengembangan SIAAP:
1. **Bundle Semua Aset Frontend Secara Lokal (Offline-LAN Ready):** Dilarang bergantung pada CDN eksternal (`cdn.jsdelivr.net`, Google Fonts eksternal, dsb.) di lingkungan produksi. Seluruh CSS, JS (Tailwind, Alpine/Livewire, Chart.js), font, dan ikon wajib tersedia lokal di bundle aplikasi agar `http://192.168.1.254/siaap/` tetap berjalan normal saat internet sekolah putus.
2. **Tipe Data Keuangan Akurat (`DECIMAL` / `BIGINT`):** Seluruh kolom nominal uang, saldo kas/bank, pagu RKAS, tagihan, angsuran, dan realisasi wajib memakai `DECIMAL(15,2)` atau `BIGINT` — dilarang keras memakai `FLOAT` atau `DOUBLE` agar terhindar dari selisih pembulatan.
3. **Transaksi Keuangan Atomik (ACID) & Row Locking:** Setiap transaksi pembayaran siswa, cicilan, pemotongan piutang, mutasi kas/bank, approval pencairan, dan tutup kas harian wajib dibungkus transaksi database atomik (`DB::transaction()`) disertai penguncian baris (`lockForUpdate()` / `SELECT ... FOR UPDATE`).
4. **Relative Path & Dinamis `HTTP_HOST`:** Dilarang hardcode IP di `.env` produksi, `APP_URL`, kode PHP/Blade/JS, redirect, aset, maupun QR/PDF. URL aplikasi harus selalu mengikuti host request masuk sehingga berjalan mulus di `http://192.168.1.254/siaap/` maupun di lingkungan dev lokal tanpa gangguan alamat eksternal.
5. **Audit Trail, RBAC, & Keamanan:** Hash password Bcrypt/Argon2, proteksi CSRF/Token API aktif, role resmi di Master User (**`Admin TU`**, **`Kepsek`**, **`Ketua Yayasan`**, **`SuperAdmin`** — memisahkan operasional harian vs monitoring/penanda tangan laporan), kunci periode bulanan, serta pencatatan audit trail permanen untuk setiap transaksi, void/koreksi, dan perubahan data.
6. **Dilarang Ekspor CSV — Wajib Excel (`.xlsx`) Profesional & PDF Resmi:** Seluruh fitur unduh/ekspor maupun template impor **dilarang menghasilkan format CSV mentah**. Ekspor spreadsheet wajib berupa file **`.xlsx` asli yang dirancang sempurna** (kop surat & logo sekolah, judul periode, *freeze pane*, header berwarna, border rapi, format mata uang `Rp #,##0`, formula `SUM` aktif, auto-fit lebar kolom, format teks untuk NISN/rekening/HP agar angka nol tidak hilang, serta blok tanda tangan dinamis dari Master Pejabat).

## 4. Utilitas Server Referensi QiOS (Untuk Diadaptasi di Laravel)
- **Status Server Real-Time (`/api/server-status`):** Memantau host aktif, jalur akses lokal, konektivitas `siaap_db` (`SELECT 1`), IP server (`hostname -I` pada Linux/Raspberry Pi), dan beban sistem (`sys_getloadavg()`).
- **Pembaruan Sistem dari Panel Admin:** Cek versi/commit terbaru dan tarik pembaruan aplikasi secara terkontrol.

## 5. Konfigurasi Khusus Aplikasi SIAAP & Strategi Deploy di SSD (`/data`)
- **Database:** `siaap_db` (otomatis tersimpan di SSD `/data/mysql/`, terpisah dari `kios_db` dan `pos_assalam`).
- **Posisi Folder di SSD (Aman & Terisolasi dari Root QiOS):**
  - Simpan kode Laravel SIAAP di **`/data/siaap/`** (di luar `/var/www/html` agar `.env`, `storage/`, dan `vendor/` tidak pernah terbuka ke publik).
  - Simpan arsip backup harian `siaap_db` (`.sql.gz`) dan salinan lampiran di **`/data/backups/siaap/`** (serta siapkan salinan ke PC Bendahara/TU secara berkala).
- **Konfigurasi Apache untuk `/siaap/`:**
  - Aktifkan `a2enmod rewrite` dan tambahkan `Alias /siaap /data/siaap/public` (di `000-default.conf` & `default-ssl.conf`) dengan `<Directory /data/siaap/public>` memakai `AllowOverride All`, sehingga root `http://<ipserver>/` (`QiOS`) tetap utuh dan `http://<ipserver>/siaap/` melayani Laravel dengan aman.
- **Optimasi RAM `905 MiB` (Pi 3B+):**
  - Jalankan `composer install --no-dev --optimize-autoloader` dan `npm run build` di PC developer sebelum upload/deploy.
  - Di server, aktifkan `php artisan config:cache`, `route:cache`, dan `view:cache`; hindari proses latar belakang berat (seperti Docker/WAHA lokal atau Node daemon) di Pi ini.
- **Template Lokal Sebelum Migrasi Laravel:** [config.ini](./config.ini) dan [config.local.ini.example](./config.local.ini.example) menyimpan parameter koneksi `siaap_db` dan `/siaap/` sebagai acuan penyusunan `.env` Laravel nantinya.
