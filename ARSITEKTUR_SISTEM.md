# Cetak Biru Arsitektur, Entitas Alur Kerja, & Ketangguhan Sistem — SIAAP

Dokumen ini merangkum desain teknis **SIAAP (*Sistem Informasi dan Aplikasi Administrasi Perbendaharaan*)** yang **praktis, tangguh, dan tidak berlebihan (*keep it simple & bulletproof*)**:
- **Pengguna Operasional Utama:** **Admin / TU Sekolah** menggunakan aplikasi desktop **Xojo (Windows)** dengan database **SQLite lokal** (tetap jalan lancar saat mati lampu atau jaringan/WiFi terputus).
- **Peran Server Raspberry Pi 3B+ (`905 MiB` RAM + SSD `/data`):** Sebagai **pusat penyimpanan & backup data (`siaap_db` MariaDB)** yang menerima sinkronisasi otomatis dari laptop TU, plus **portal Web ringan (`http://<ipserver>/siaap/`)** untuk melihat rekap/dashboard pimpinan serta cetak laporan resmi **PDF & Excel (`.xlsx`)**.

---

## 1. Pembagian Peran Nyata (Laptop TU vs Server Raspberry Pi)

| Komponen | Lokasi & Teknologi | Peran Utama |
| :--- | :--- | :--- |
| **Client Utama (Admin TU)** | **Xojo Desktop (Windows) + SQLite lokal** (`WAL mode`) | Input harian seluruh transaksi (SPP, PPDB, cicilan, pemasukan umum, pengeluaran kas/bank, mutasi antar rekening), kelola master dinamis, cetak struk termal (**USB & Bluetooth**), dan tutup kas harian — **berfungsi penuh walau offline / mati lampu**. |
| **Server Pusat & Backup** | **Raspberry Pi 3B+ (`/data/siaap` + `/data/mysql/siaap_db`)** via **Rust (`Axum + SQLx + Tera`)** | Menerima sinkronisasi data & lampiran bukti dari SQLite laptop TU secara aman (*idempotent*), menyimpan backup harian `.sql.gz` di `/data/backups/siaap/`, serta menyediakan portal Web `http://<ipserver>/siaap/` untuk monitoring laporan & ekspor PDF/Excel `.xlsx` (`rust_xlsxwriter`). |

---

## 2. Cara Kerja Sistem (Alur Sederhana & Tangguh)

### A. Alur Subjek, Petugas Bertugas, & Master Dinamis (100% Dikelola Admin TU)
- **Identitas Petugas TU Bertugas (*Duty Officer Attribution*):**
  - Petugas TU (misal akun **Bu Ida** dan **Bu Nia**) masing-masing didaftarkan secara dinamis di **Master Pengguna** (tidak di-hardcode di kode).
  - Di aplikasi desktop **Xojo**, tersedia **Login & Ganti Petugas Cepat (*Quick Switch Operator* via Password/PIN)** agar saat bergantian meja/laptop, setiap transaksi dan struk tercatat akurat atas nama petugas yang sedang bertugas (`operator_user_id` + *snapshot* `operator_name`).
- Admin TU mengelola seluruh master secara dinamis (Tambah, Ubah, Hapus/Arsipkan): **Identitas Aplikasi & Branding Dinamis** (nama singkat/lengkap aplikasi, *tagline*, nama sekolah/yayasan, **logo & favicon** yang berlaku di Web, Xojo Desktop, PDF, Excel `.xlsx`, & struk termal tanpa hardcode), **Master User & Pejabat Penanda Tangan** (role: `Admin TU`, `Kepsek`, `Ketua Yayasan`, `SuperAdmin`), Tahun Ajaran, Kelas, Kategori Tarif Siswa, Asal Sekolah, Data Siswa (~302 siswa), COA & Pagu RKAS, **Master Jenis Transaksi (CRUD)**, Promo/Diskon, Rekening Kas/Bank, Metode Bayar, Mitra/Penerima, Template Struk, dan **Master Profil Printer**.
- Kenaikan kelas dilakukan per tahun ajaran baru; tunggakan lama tetap menempel pada data siswa hingga lunas.

### B. Alur Penagihan (*Rule-Based Billing*)
- Berdasarkan konfigurasi di **Master Jenis Transaksi**, tagihan dapat diterbitkan otomatis saat alur PPDB (ambil/kembali formulir), secara periodik (bulanan/tahunan), dipecah menjadi termin cicilan (misal 12 bulan), atau manual/insidental.
- Setiap tagihan menyimpan **snapshot nominal & potongan** saat terbit, sehingga ubah tarif di master tidak merusak tagihan/kuitansi yang sudah lalu.

### C. Alur Pembayaran Tunai & Transfer (Dicatat Langsung oleh Admin TU)
- **Tanpa integrasi otomatis ke bank / payment gateway yang rumit:**
  1. Wali murid membayar **Tunai** di meja TU, atau **Transfer** ke rekening sekolah lalu **menunjukkan bukti transfer** kepada Admin TU.
  2. Admin TU memilih siswa & tagihan yang dibayar (bisa 1 pembayaran untuk beberapa item sekaligus, maupun cicil sebagian), memilih **Metode Pembayaran** (`Tunai` / `Transfer` / lainnya) dan **Rekening Tujuan** (`Brankas`, `Kas Bendahara`, `BSI`, `BPD`, `Paykaltimtara`, dll.), serta mencatat nomor referensi / foto bukti bila perlu.
  3. Sistem menyimpan pembayaran ke **SQLite lokal** + masuk antrean sinkronisasi (`sync_outbox`), lalu langsung mencetak **struk termal (USB/Bluetooth)** (kegagalan printer tidak membatalkan simpan transaksi—selalu tersedia tombol **Cetak Ulang**).
  4. Untuk pemasukan non-siswa (BOS, donasi, pengembalian pinjaman UKM), Admin TU menginput melalui menu Pemasukan Umum dengan memilih jenis transaksi & COA terkait.

### D. Alur Pengeluaran & Kontrol Pagu Sederhana (*Budget Guard*)
- Admin TU mencatat pengajuan/realisasi pengeluaran berdasarkan kode COA + rekening sumber dana + opsional lampiran foto nota/kwitansi.
- Sistem langsung menampilkan **Sisa Pagu Anggaran** secara real-time dan memberi **peringatan visual (*Over-Budget Alert*)** jika melebihi pagu RKAS—simpel dan langsung membantu kontrol tanpa alur birokrasi berjenjang yang menyulitkan TU.
- Tetap mendukung pemisahan antara **beban akrual / hutang** (misal hutang gaji yang belum dibayar) dan **pelunasan kas** agar saldo kas/bank riil selalu akurat.

### E. Alur Kas, Rekonsiliasi, & Tutup Buku
- **Pemindahbukuan (*Internal Transfer*):** Setor tunai dari Brankas/Bendahara ke Bank atau tarik tunai dicatat sebagai mutasi antar rekening (tidak menggandakan pemasukan/pengeluaran).
- **Tutup Kas Harian:** Pencocokan saldo kas sistem vs hitungan fisik uang (pecahan/denominasi) di akhir hari.
- **Audit-Safe Correction & Kunci Periode:** Transaksi yang sudah terposting tidak dihapus permanen (*hard delete*), melainkan dibatalkan dengan **Void / Koreksi** beserta alasan. Bulan laporan yang sudah selesai/dicetak bisa **dikunci (`LOCKED`)** untuk mencegah perubahan mundur (*backdate*) tak sengaja.

### F. Alur Notifikasi Transaksi untuk Kepala Sekolah (Web `/siaap/`)
- Setiap transaksi yang masuk/tersinkronisasi ke `siaap_db` di Raspberry Pi otomatis membuat entri **Notifikasi Aktivitas (`ActivityNotification`)** yang memuat jenis transaksi, subjek/uraian, nominal, metode/rekening, waktu transaksi, dan **nama petugas TU yang bertugas** (misal *"Dicatat oleh Bu Ida"* atau *"Dicatat oleh Bu Nia"*).
- Ketika Kepala Sekolah membuka portal Web `/siaap/`:
  - Langsung terlihat daftar transaksi baru yang belum terbaca (*Unread Badge* per akun Kepsek) beserta filter rekap per petugas TU bertugas.
  - Halaman memakai **polling JSON ringan (`GET /siaap/api/v1/notifications/feed?after_id=...` tiap 10–15 detik)** agar update muncul otomatis tanpa refresh browser sekaligus **sangat hemat RAM pada Pi 3B+ (`905 MiB`)** (tanpa perlu server WebSocket/Node tambahan).

---

## 3. Arsitektur Sinkronisasi Instan SQLite ↔ Raspberry Pi (Tahan Mati Lampu & Putus Jaringan)

Karena transaksi harus langsung masuk ke Raspberry Pi begitu selesai disimpan di SQLite (namun tetap aman saat mati lampu/putus jaringan), mekanismenya menggunakan **Immediate Push + Outbox Fallback**:

1. **SQLite Lokal Tangguh (Anti-Rusak Saat Mati Lampu):**
   - Wajib mengaktifkan `PRAGMA journal_mode = WAL;`, `PRAGMA synchronous = FULL;`, dan `PRAGMA foreign_keys = ON;`.
   - Auto-backup file `.sqlite` lokal ke folder cadangan laptop tiap kali aplikasi dibuka/ditutup.
2. **Identitas Unik Global (`UUID` + `idempotency_key` + `operator_name`):**
   - Semua record transaksi, tagihan, dan master memakai `UUID`, serta menyertakan `operator_user_id` & `operator_name` (petugas TU yang sedang bertugas).
   - Setiap aksi simpan di SQLite menulis data transaksi sekaligus masuk ke tabel **`sync_outbox`** (`status: PENDING → SYNCED`) dalam 1 transaksi database.
3. **Auto-Sync Instan Saat Simpan (`Immediate Push`), Pengaturan Host Dinamis di Xojo, & Pemulihan Otomatis:**
   - **Menu Pengaturan Server/Host Dinamis di Xojo Desktop (`Cek Host` & `Simpan Host`):**
     - Di Xojo tersedia form pengaturan server (dapat diakses dari layar Login maupun menu Pengaturan) dengan input **Alamat Server / IP + Path** (default rilis: `http://192.168.1.254/siaap/`, **tanpa** hardcode IP developer Kalteng di kode/installer).
     - **Tombol `Cek Host`:** Menguji port HTTP via `TCPSocket` (timeout singkat ~1.5 detik agar UI tidak macet) lalu memanggil `GET <server_url>/api/server-status` via `URLConnection` untuk memverifikasi server SIAAP dan `siaap_db` aktif.
     - **Tombol `Simpan Host`:** Menyimpan host yang sudah berhasil konek ke file konfigurasi lokal PC Xojo. Dengan cara ini, saat tim pengembang menguji dari Kalteng maupun saat sekolah pindah IP jaringan di masa depan, cukup ubah lewat UI tanpa ubah kode atau kompilasi ulang.
   - **Startup Non-Blocking (Anti-Freeze Saat Mati Lampu):** Saat Xojo dibuka, SQLite lokal langsung aktif lebih dulu; pengecekan host berjalan cepat di latar belakang sehingga loket TU tetap terbuka instan walau listrik/WiFi padam.
   - **Saat Online (Normal):** Begitu transaksi selesai disimpan di SQLite, Xojo **langsung detik itu juga** memicu `POST /siaap/api/v1/sync/push` ke Raspberry Pi—sehingga data langsung tersimpan di `siaap_db` dan **notifikasi langsung muncul di halaman Kepala Sekolah**.
   - **Saat Offline (Mati Lampu / WiFi Putus):** Penyimpanan ke SQLite tetap berhasil 100% tanpa menghambat loket TU; indikator layar menampilkan status kuning (`Mode Offline • X data menunggu sync`).
   - **Saat Koneksi Pulih:** Background timer di Xojo (atau tombol **Sync Sekarang**) otomatis mengirim antrean `sync_outbox` secara bertahap. Server mengecek `idempotency_key` (`UNIQUE` di `siaap_db`) sehingga **jika jaringan putus di tengah sync lalu mengulang, data tidak akan pernah masuk ganda**. Lampiran foto nota ikut diunggah ke `/data/siaap/storage/`.
   - **Sinkronisasi Balik (`PULL`) & Cache Branding Offline:** Jika ada perubahan master/pengaturan dari Web (termasuk **nama aplikasi & file logo** berdasarkan `logo_version`/hash), Xojo melakukan `PULL` delta terbaru ke SQLite dan mengunduh file logo ke cache lokal PC—sehingga saat offline/mati lampu pun Xojo tetap menampilkan nama aplikasi & logo terbaru.

---

## 4. Peta Entitas Sistem Inti (5 Cluster Ringkas)

| Cluster | Entitas Utama | Peran dalam Sistem |
| :--- | :--- | :--- |
| **1. Pengaturan, Branding, Printer, & Periode** | `InstitutionProfile` (Nama Aplikasi, Instansi, Logo), `AcademicYear`, `AccountingPeriod`, `DocumentSequence`, `PrinterProfile`, `ReceiptTemplate`, `User` (`Admin TU`, `Kepsek`, `Ketua Yayasan`, `SuperAdmin`), `ActivityNotification`, `NotificationRead`, `AuditLog` | Nama aplikasi & logo dinamis (Web/Xojo/PDF/Excel/Struk), tahun ajaran & kunci bulan, penomoran dokumen, master printer USB/Bluetooth & struk, **Master User sekaligus penanda tangan otomatis laporan PDF/Excel** (termasuk `Kepsek`, `Ketua Yayasan`, `Admin TU` seperti Bu Ida & Bu Nia, serta `SuperAdmin`), feed notifikasi transaksi real-time per petugas, serta log aktivitas. |
| **2. Subjek & Pihak Terkait** | `GradeClass`, `OriginSchool`, `TariffCategory`, `Student`, `Guardian`, `EnrollmentHistory`, `Counterparty` | Kelas, asal sekolah, kategori tarif dinamis, siswa + wali murid, riwayat naik kelas, serta mitra/vendor/unit peminjam/staf. |
| **3. COA & Aturan Dinamis** | `CoaAccount`, `BudgetAllocation`, `TransactionType`, `TariffMatrix`, `DiscountRule`, `MessageTemplate` | Pohon COA, pagu RKAS per tahun, **Master Jenis Transaksi CRUD**, tarif dinamis, aturan diskon, dan template pesan. |
| **4. Tagihan, Pembayaran, & Piutang/Hutang** | `StudentInvoice`, `InstallmentPlan`, `InstallmentSchedule`, `PaymentHeader`, `PaymentAllocation`, `ExternalReceivable`, `DebtLiability` | Tagihan (*snapshot*), termin cicilan, pembayaran tunai/transfer (multi-item & parsial), plus catatan piutang unit & hutang akrual. |
| **5. Kas/Bank, Belanja, Ledger, & Sync** | `CashBankAccount`, `PaymentMethod`, `ExpenseRecord`, `ExpenseAttachment`, `InternalTransfer`, `CashLedgerEntry`, `DailyCashClosing`, `SyncOutbox` | Rekening kas/bank, metode bayar, pengeluaran + foto nota, mutasi internal, buku kas, tutup kas harian, serta antrean sinkronisasi SQLite ↔ Pi. |

---

## 5. Ketangguhan Server Raspberry Pi 3B+ (`905 MiB` RAM + SSD `/data`)

1. **Super Ringan untuk Pi 3B+ (Pure Rust Binary):** Server berjalan sebagai single native binary Rust (`Axum + SQLx + Tera + rust_xlsxwriter`) dengan pemakaian RAM hanya ~15–25 MiB, respons milidetik, tanpa overhead PHP/Laravel/Composer maupun Node.js daemon.
2. **Keamanan Data Terpusat & Backup Ganda:**
   - MariaDB `siaap_db` dan lampiran tersimpan di SSD `/data`.
   - Cron harian membuat backup terkompresi `siaap_db` ke `/data/backups/siaap/` + tombol unduh backup dari Web/Xojo ke media eksternal.
3. **Aset Web Lokal & Bebas Hardcode IP:** Seluruh aset Web (Tailwind/Alpine/Chart) tersimpan lokal di server dan URL memakai path relatif/`HTTP_HOST` agar `http://192.168.1.254/siaap/` berjalan mulus 100% di jaringan lokal sekolah tanpa internet.
