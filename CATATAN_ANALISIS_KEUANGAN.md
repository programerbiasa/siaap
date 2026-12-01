# Catatan Analisis Bisnis, Temuan Audit, & Rancangan Arsitektur
**Nama Aplikasi:** SIAAP (*Sistem Informasi dan Aplikasi Administrasi Perbendaharaan*)  
**Instansi:** SD Kreatif Cendekia  
**Sumber:** Hasil analisis dan diskusi perencanaan sistem (disimpan sebagai referensi pengembangan)

> [!NOTE]
> **Dokumen Terkait:** Rincian infrastruktur server & SSD ada di [SERVER.md](./SERVER.md), sedangkan cetak biru cara kerja mesin sistem, peta entitas database, dan pilar ketangguhan aplikasi ada di [ARSITEKTUR_SISTEM.md](./ARSITEKTUR_SISTEM.md).
>
> **Penyesuaian Stack & Referensi Server (Arahan Workspace):**
> - **Stack Resmi Terpilih (Opsi 1):** **Xojo Desktop + SQLite lokal** *(aplikasi harian Admin TU yang tahan offline/mati lampu)* tersinkronisasi ke **Laravel (PHP 8.4) + Blade + Tailwind CSS + Alpine.js** dengan database **MariaDB (`siaap_db`)** di SSD `/data` Raspberry Pi 3B+ (`905 MiB` RAM) sebagai pusat data, backup, dan portal laporan Web (lihat [SERVER.md](./SERVER.md) & [ARSITEKTUR_SISTEM.md](./ARSITEKTUR_SISTEM.md)).
> - **Aturan Jaringan & Akses:** Database proyek ini adalah **`siaap_db`** dan URL aksesnya **`http://<ipserver>/siaap/`** (di jaringan lokal SD Kreatif Cendekia: **`http://192.168.1.254/siaap/`**). Aplikasi yang berjalan di SD Cendekia **tidak memiliki hubungan atau ketergantungan apa pun dengan IP remote/VPN developer (`100.88.230.65`)**. Konfigurasi produksi tidak boleh di-hardcode agar tetap fleksibel mengikuti host lokal.
> - **Prinsip Teknis Wajib:** (1) Seluruh aset frontend di-bundle lokal (tanpa bergantung CDN agar tahan offline LAN), (2) Nominal uang memakai `DECIMAL(15,2)` / `BIGINT` (bukan `FLOAT`/`DOUBLE`), (3) Transaksi keuangan atomik (`DB::transaction()` + `lockForUpdate()`), (4) Path relatif / dinamis `HTTP_HOST`, (5) RBAC (Admin TU operasional vs Pimpinan monitoring), audit trail lengkap, & kunci periode, dan (6) **Dilarang ekspor CSV** — seluruh unduhan spreadsheet wajib **Excel `.xlsx` berformat rapi** dan laporan cetak **PDF resmi** (detail di [SERVER.md](./SERVER.md)).

---

## 1. Pemetaan Keterkaitan Bisnis (File JPG ↔ File PDF)

Dari data kedua dokumen, terlihat bahwa skema tarif pada file JPG merupakan sumber utama pendapatan pada Halaman 1 file PDF (dengan estimasi basis **~302 siswa aktif** dan target **60–70 siswa baru**):

| Komponen pada JPG (SD Kreatif Cendekia) | Pos Terkait di Laporan PDF (Hal. 1) | Temuan Operasional & Angka Aktual |
| :--- | :--- | :--- |
| **Pengambilan Formulir** (`Rp100.000`) | `#1 Formulir Pendaftaran Siswa Baru` | Anggaran `Rp7.000.000` (70 formulir); Realisasi Juli `Rp6.900.000` (69 formulir terjual). |
| **Infaq Awal Masuk** (`Rp1.500.000`) | `#3 Infaq Awal Masuk` | Anggaran `Rp90.000.000` (60 siswa); Realisasi Juli `Rp97.000.000` (Over-target `Rp7.000.000` / ~64–65 siswa). |
| **Infaq Pembangunan** (`Rp4.000.000`, potong `Rp500.000` TK Kreatif Cendekia s.d. 31 Des 2026, angsur 1 thn) | `#2 Infaq Pembangunan` | Anggaran `Rp210.000.000` (ekuivalen rata-rata `Rp3,5 jt × 60 siswa`); Realisasi Juli baru `Rp54.500.000` karena skema angsuran 1 tahun (masih ada piutang berjalan). |
| **Infaq Kegiatan** (`Rp500.000/thn`) | `#4 Infaq Kegiatan` | Anggaran `Rp151.000.000` (`Rp500rb × 302 siswa`); Realisasi Juli `Rp59.500.000`. |
| **Ekstrakurikuler Wajib** (`Rp200.000/thn`) | `#6 Infaq Ekstrakulikuler` | Anggaran `Rp60.400.000` (`Rp200rb × 302 siswa`); Realisasi Juli `Rp23.200.000`. |
| **Infaq Bulanan / SPP** (`Rp450.000/bln`, max tgl 10) | `#5 Infaq Bulanan` | Anggaran `Rp1.580.400.000`; Realisasi Juli `Rp58.800.000` (~130 siswa sudah bayar di bulan Juli). |

---

## 2. Temuan Audit Administrasi & Keuangan (Kelemahan Sistem Buku Manual)

Sebagai analis administrasi perkantoran standar audit (PSAK / IPSAS), pencatatan manual saat ini sudah memiliki kerangka kode akun (COA) yang baik, namun menyimpan **7 risiko fatal** jika tidak segera didigitalkan:

### A. Temuan Kritis pada Neraca Kas & Pemasukan (Halaman 1)

1. **Pencampuran Kas Riil, Piutang, dan Hutang ke dalam "SALDO UANG CASH":**
   - Pada kotak **KETERANGAN** tertulis `SALDO UANG CASH = Rp626.115.000` agar sama persis dengan `SALDO LAPORAN` (selisih = `Rp0`).
   - Padahal secara riil, uang tunai + bank yang benar-benar ada hanyalah **`Rp552.078.000`** (Brankas `92,379 jt` + BSI `288,734 jt` + BPD Giro `165,327 jt` + BPD Tab `238 rb` + Paykaltimtara `3,159 jt` + Bendahara `2,241 jt`).
   - Angka dibuat sama dengan cara mencampurkan **`D pinjam Ukm` (`+Rp145.270.000`)** yang sebenarnya adalah **Piutang Pihak Lain** (bukan uang cash!) dan mengurangkan **`Hutang Gaji Juli` (`-Rp71.233.000`)** yang merupakan **Liabilitas/Hutang** karena beban gaji sudah dicatat keluar di Halaman 2 padahal uangnya belum dibayarkan. Pola ini berisiko menimbulkan ilusi kecukupan likuiditas bagi pimpinan.
2. **Adanya Pos "Selisih Saldo Tutup Buku" (`Rp635.000`):**
   - Munculnya pos penyeimbang seperti ini menandakan adanya transaksi yang lupa dicatat pada periode tutup buku sebelumnya—hal klasik pada buku manual yang tidak lolos standar audit internal.
3. **Pos Tunggakan Anonim ("Berlalu" & "Berlalu Tf" — total `Rp18.750.000`):**
   - Pembayaran tunggakan tahun ajaran lalu (`Rp3.950.000` tunai dan `Rp14.800.000` transfer) langsung masuk kolom Juli tanpa pagu anggaran dan tanpa rincian siapa siswa pembayar serta komponen hutangnya.
4. **SiLPA Tahun Sebelumnya (`Rp530.978.000`) Dicampur sebagai Pendapatan Tahun Berjalan:**
   - Membuat Total Pemasukan tampak `Rp3.157.778.000`, padahal pendapatan riil tahun berjalan hanya `Rp2.626.800.000`. Seharusnya SiLPA dipisah di pos **Saldo Awal / Ekuitas**.

### B. Temuan Kesalahan Struktural & Human Error pada Pengeluaran (Halaman 2–7)

5. **Kode Akun (COA) Bentrok / Duplikat di Halaman 6:**
   - Di bawah kelompok `560-00-00-3` (*3. Pengadaan Barang Fisik*), kode sub-akunnya tertulis `560-00-00-2-1` s/d `560-00-00-2-13` (seharusnya `560-00-00-3-1` s/d `-3-13`). Kode tersebut kembar identik dengan kelompok di atasnya (`560-00-00-2` Pengadaan Jasa/Non-Fisik: Pulsa Listrik, Internet, dll.). Jika masuk sistem database tanpa perbaikan, laporan akan bertabrakan.
6. **Item Anggaran Terduplikasi 2 Kali (Penyusunan RPP):**
   - `530-00-00-1-7` = *Penyusunan RPP* (`Rp5.000.000`, Halaman 2) dan `530-00-00-1-11` = *Penyusunan RPP* (`Rp5.000.000`, Halaman 3). Terjadi penganggaran ganda senilai `Rp5.000.000`.
7. **Penomoran Akun Melompat, Kolom Kosong, Over-Budget, & Standardisasi Penulisan:**
   - Halaman 7 melompati nomor `560-00-00-2-15` dan `2-17`.
   - Kolom **SERAPAN GLOBAL** (Hal. 1) dan **REALISASI GLOBAL** (Hal. 2–7) kosong karena harus dihitung manual setiap bulan.
   - Realisasi melebihi anggaran (*over-budget*), misalnya **Kalender Akademik SD** minus `-Rp90.000`, baru ketahuan setelah uang sudah keluar.
   - Standardisasi penulisan & tata administrasi: masih ada typo di dokumen resmi (`Exstrakulikuler`, `Festifal`, `Tripot`, `Michrophone`, `beground`, `SilpaTahun`), serta huruf `a.` pada SPP (`a. Rp. 450.000`) di JPG tanpa kejelasan apakah ada kategori tarif `b.` (misal siswa beasiswa/guru/gelombang berbeda).

---

## 3. Arsitektur Aplikasi Profesional & Elegan (Rekomendasi Solusi)

Agar sistem baru berkelas internasional, elegan bagi operator tata usaha, namun tetap mudah dipakai oleh bendahara dan disetujui Kepala Sekolah/Yayasan, berikut **6 Modul Utama** yang direkomendasikan:

### 1. Master Jenis Transaksi Dinamis (CRUD) & Rule Engine Tarif (Tanpa Hardcode)
- **Prinsip Utama — Semua Jenis Transaksi Dinamis (Boleh Tambah, Ubah, Hapus):**
  - Tidak ada jenis transaksi yang di-hardcode di kode aplikasi. Seluruh jenis pemasukan siswa, pemasukan umum (BOS/donasi/dll.), pengeluaran, mutasi, maupun kewajiban/piutang dikelola lewat **Menu Master Jenis Transaksi (`Tambah`, `Ubah`, `Hapus`)**.
  - Setiap jenis transaksi dapat dikonfigurasi secara bebas: **kode & nama**, **kategori arah** (`Pemasukan Siswa`, `Pemasukan Umum`, `Pengeluaran`, `Mutasi`, `Hutang/Piutang`), **pemetaan akun COA**, **sifat penagihan** (`Sekali`, `Bulanan`, `Tahunan`, `Angsuran/Cicilan`, `Insidental`), **nominal default** (bisa berbeda per tahun ajaran/kelas/kategori siswa), **trigger otomatis** (`Manual`, `Ambil Formulir PPDB`, `Kembali Formulir PPDB`, `Awal Bulan`, `Awal Tahun Ajaran`), dan **status aktif**.
  - **Aturan Ubah & Hapus Aman Standar Audit:**
    - Mengubah nominal tarif di Master hanya berlaku untuk tagihan baru (tagihan/kuitansi lama tetap menyimpan *snapshot* nominal historis).
    - Jika jenis transaksi **belum pernah dipakai** di transaksi/tagihan, boleh dihapus permanen; jika **sudah punya riwayat transaksi**, sistem otomatis menonaktifkan/mengarsipkan (*soft delete*) agar laporan audit tahun sebelumnya tidak rusak.
- **Data Awal (*Initial Seed*) dari File JPG & Promo Bersyarat (Dapat Diubah/Ditambah di Master):**
  - Jenis awal PPDB & Siswa (*Pengambilan Formulir `Rp100.000`*, *Infaq Awal Masuk `Rp1.500.000`*, *Infaq Pembangunan `Rp4.000.000`*, *Infaq Kegiatan `Rp500.000/thn`*, *Ekstrakurikuler Wajib `Rp200.000/thn`*, *Infaq Bulanan/SPP `Rp450.000/bln`*) dimasukkan sebagai data awal di Master, sehingga sewaktu-waktu bisa ditambah jenis baru (misal *Seragam*, *Buku/LKS*, *Outing Class*, *Wisuda*, *Dana BOS*) tanpa ubah kode program.
  - **Master Aturan Diskon / Keringanan (CRUD):** Promo seperti potongan `Rp500.000` untuk lulusan *TK Kreatif Cendekia* (`<= 31 Desember 2026`), potongan anak guru, atau beasiswa juga dikelola di menu master (bukan hardcode `if/else`).
  - **Jadwal Angsuran Fleksibel:** Jenis transaksi bertipe `Angsuran` (seperti *Infaq Pembangunan*) otomatis bisa dipecah menjadi termin cicilan (misal 12 bulan) ke Kartu Piutang Siswa.
- **Billing Otomatis Bulanan & Tahunan (Berbasis Master):**
  - Setiap tanggal 1 bulan berjalan, sistem otomatis men-generate tagihan untuk seluruh jenis bertipe `Bulanan` yang aktif (sesuai tarif kategori masing-masing siswa) dengan jatuh tempo yang dikonfigurasi *(catatan: integrasi WA Gateway otomatis ditunda ke tahap lanjutan; sementara dapat memakai tombol `wa.me` manual bila diperlukan)*.
  - Awal tahun ajaran otomatis mem-billing seluruh jenis bertipe `Tahunan` yang aktif.
  - Tunggakan tahun sebelumnya (*Arrears*) tercatat per nama siswa, menggantikan pos anonim `"Berlalu"` / `"Berlalu Tf"`.

### 2. Master Bagan Akun (COA) & RKAS Digital (Budget Control)
- Merapikan seluruh kode `510` s.d. `600` dari PDF menjadi struktur pohon (*tree*) 4 tingkat yang anti-duplikat (memperbaiki bentrok `560-00-00-2` vs `-3` dan duplikat RPP).
- **Kontrol Anggaran Real-Time:** Saat operator membuat pengajuan pembelian (misal Kalender Akademik SD), sistem langsung menampilkan sisa pagu tahunan. Jika melebihi anggaran, sistem memberi peringatan merah (*Over-Budget Alert*) yang memerlukan persetujuan khusus Kepala Sekolah.
- **Kolom Realisasi Global Otomatis:** Akumulasi Januari–Desember selalu terhitung otomatis secara real-time.

### 3. Kas & Bank Multi-Akun + Rekonsiliasi Harian (Zero Discrepancy)
Memisahkan dengan tegas di sistem akuntansi:
- **Akun Kas & Bank Riil:** Brankas Tunai, Kas Bendahara, BSI, BPD Giro, BPD Tabungan, dan Paykaltimtara. Setiap kali kasir/wali murid membayar (tunai maupun transfer), saldo akun bank/brankas tujuan bertambah seketika.
- **Akun Piutang Antar Unit (`D pinjam Ukm`):** Tercatat di modul Piutang Pihak Ketiga / Pinjaman Internal, bukan dicampur ke saldo uang kas.
- **Akun Hutang (Hutang Gaji / *Accrued Expenses*):** Pengakuan beban gaji bulan Juli tetap bisa dicatat agar laporan RKAS akurat, sementara hutang gajinya masuk pos Kewajiban sampai uang benar-benar ditransfer dari bank.
- **Fitur Tutup Kas Harian (*Daily Cash Closing*):** Kasir mencocokkan fisik uang di brankas dengan catatan sistem setiap sore sehingga tidak ada lagi selisih tutup buku.

### 4. Pencatatan Pengeluaran, Kontrol Pagu, & Audit Trail Sederhana
- **Sesuai Alur Operasional Sekolah (Operator Utama: Admin TU):** Tidak memakai birokrasi berjenjang yang terlalu rumit; **Admin TU** langsung mencatat pengeluaran berdasarkan kode COA + rekening sumber dana + opsional lampiran foto bukti/nota/invoice.
- **Kontrol Pagu & Jejak Audit:** Sistem otomatis menampilkan sisa pagu anggaran + peringatan *over-budget* bila melebihi RKAS, dan mencatat *audit trail* (siapa menginput, kapan, dari rekening mana dibayar). Pembatalan menggunakan mekanisme *Void/Koreksi* (bukan hapus permanen) dan periode bulanan bisa dikunci setelah laporan disetujui Kepala Sekolah / Yayasan.

### 5. Dashboard Eksekutif & Pelaporan 1-Klik (Siap Cetak & Audit)
- **Executive Overview & Notifikasi Petugas TU:** Grafik Arus Kas Masuk vs Keluar bulanan, Rasio Serapan Anggaran per Bidang (`510` s.d. `600`), Kesehatan Likuiditas Per Rekening Bank, serta **Notifikasi Transaksi Real-Time di Halaman Kepala Sekolah** lengkap dengan identitas petugas TU yang bertugas (seperti akun *Bu Ida* / *Bu Nia* dari Master Pengguna) dan status baca.
- **Laporan Umur Piutang (*Aging Report*):** Daftar siswa yang menunggak SPP `> tanggal 10` atau cicilan Infaq Pembangunan, lengkap dengan tombol kirim pengingat manual (`wa.me`) / cetak rekap.
- **Cetak Laporan Resmi PDF & Excel (`.xlsx`) Persis Format Yayasan (Tanpa CSV):** Satu klik menghasilkan laporan bulanan & tahunan siap cetak/presentasi dalam format **PDF** maupun **Excel `.xlsx` berdesain rapi** (kop lembaga, *styling* tabel, format Rupiah `#,##0`, rumus `SUM` aktif, lebar kolom pas, serta **blok tanda tangan otomatis diambil dari user aktif role `Kepsek` & `Ketua Yayasan` di Master User**), tanpa ekspor CSV mentah dan tanpa edit manual di Excel.

### 6. Catatan Operasional Pembayaran Transfer & Posisi ASSALAMPAY
- **Pembayaran Transfer Tetap Dicatat Admin TU:** Wali murid yang membayar via transfer bank menunjukkan bukti transfer ke TU, lalu Admin TU mencatat pembayarannya secara langsung di SIAAP (memilih metode Transfer + rekening tujuan + referensi bukti) tanpa memerlukan sistem integrasi mutasi bank otomatis yang terlalu tinggi/rumit.
- **Catatan Opsi ASSALAMPAY:** Dalam diskusi awal sempat disinggung potensi integrasi dengan **ASSALAMPAY** di server terpisah. Untuk implementasi SIAAP saat ini, sistem difokuskan berdiri mandiri, sederhana, dan tangguh untuk **Admin TU (Xojo + SQLite lokal)** dengan **Raspberry Pi (`/siaap/` + `siaap_db`)** sebagai pusat sinkronisasi, backup, dan laporan Web.

---

## 4. Rekomendasi Langkah Eksekusi Bertahap

1. **Fase 1 — Penataan Master Data Dinamis (COA, Jenis Transaksi, Promo, & Saldo Awal):** Membangun Master COA `510–600` (bersih dari duplikat), **Master Jenis Transaksi (CRUD penuh: tambah/ubah/hapus)**, Master Kategori Tarif & Diskon (termasuk aturan potongan TK Kreatif Cendekia), saldo riil tiap bank/brankas, serta piutang UKM.
2. **Fase 2 — Modul Tagihan Siswa (SPP & Angsuran) + Buku Kas Keluar/Masuk:** Menggantikan pencatatan buku manual harian di meja Bendahara dan TU, termasuk cetak kwitansi & tutup kas harian.
3. **Fase 3 — Dashboard Pimpinan & Laporan RKAS Otomatis:** Menghasilkan laporan PDF bulanan/tahunan 1-klik bagi Kepala Sekolah dan Kepala Yayasan.

---

## 5. Daftar Lengkap Master Data Dinamis (100% Dikelola Sekolah — Zero Hardcode)

Agar developer tidak perlu menginput nilai/nama statis ke dalam kode program (dan aplikasi bisa diadaptasi penuh oleh pihak sekolah sendiri melalui menu UI maupun **Impor/Ekspor Excel `.xlsx` berformat rapi — tanpa CSV**), seluruh entitas berikut wajib berbentuk **Master Data Dinamis (CRUD)**:

| No | Nama Master | Data yang Dikelola Sekolah Sendiri (Tanpa Hardcode di Kode) |
| :--- | :--- | :--- |
| **1** | **Master Identitas Aplikasi, Lembaga, Logo, & Kop Laporan** | **Nama singkat & nama lengkap aplikasi**, *tagline*, **logo & favicon** (upload PNG/JPG/WEBP/ICO/GIF + *cache-buster* versi), nama sekolah/yayasan, alamat, kontak, kota cetak, serta template kop laporan PDF/Excel `.xlsx`/Xojo (tidak ada nama aplikasi/instansi/logo yang di-hardcode di tampilan). |
| **2** | **Master User & Penanda Tangan Laporan (RBAC)** | Kelola akun sekaligus pejabat penanda tangan laporan (memakai pilihan role: **`Admin TU`**, **`Kepsek`**, **`Ketua Yayasan`**, dan **`SuperAdmin`**), lengkap dengan nama & gelar, NIP/NIY, jabatan cetak, penanda penanda tangan aktif, status aktif/nonaktif (aman saat pergantian Kepala Sekolah, Ketua Yayasan, maupun petugas TU seperti *Bu Ida* & *Bu Nia*). |
| **3** | **Master Tahun Ajaran & Kunci Periode** | Daftar tahun ajaran (`2026/2027`, dst.), tanggal mulai–selesai, status aktif, dan status kunci (*open/locked*) per bulan tutup buku. |
| **4** | **Master Tingkat, Kelas, & Rombel** | Daftar tingkat/kelas (`1A`, `1B`, dst.), wali kelas, dan fitur naik kelas massal tiap ganti tahun ajaran. |
| **5** | **Master Kategori Siswa / Golongan Tarif** | Kategori bebas (misal *Reguler*, *Alumni Internal*, *Anak Guru*, *Beasiswa/Yatim*, *Pindahan*) — tidak pakai enum kaku di kode. |
| **6** | **Master Asal Sekolah / Sumber PPDB** | Daftar TK/sekolah asal (misal *TK Kreatif Cendekia*) + penanda internal/eksternal yayasan untuk mencegah typo saat aturan diskon berjalan. |
| **7** | **Master Data Siswa & Wali Murid** | Biodata siswa, NIS/NISN, kelas, kategori tarif, asal sekolah, status aktif/lulus/mutasi, kontak wali murid (+ fitur Impor/Ekspor Excel `.xlsx` rapi). |
| **8** | **Master Bagan Akun (COA) & Pagu RKAS** | Struktur pohon COA bebas level, kode & nama akun, serta nominal **pagu anggaran RKAS per Tahun Ajaran** (+ Impor/Ekspor Excel `.xlsx` rapi dan kontrol batas *over-budget*). |
| **9** | **Master Jenis Transaksi & Matriks Tarif** | Semua jenis pemasukan siswa, pemasukan umum, pengeluaran, mutasi, & hutang/piutang; beserta sifat penagihan (`Sekali`/`Bulanan`/`Tahunan`/`Angsuran`/`Insidental`), trigger otomatis, relasi COA, dan **tarif per Tahun Ajaran × Kategori Siswa × Kelas**. |
| **10** | **Master Aturan Diskon / Keringanan** | Nama promo/potongan, nominal (`Rp`) atau persentase (`%`), jenis transaksi target, syarat asal sekolah/kategori siswa, dan rentang tanggal berlaku. |
| **11** | **Master Rekening Kas & Bank** | Daftar kas tunai/brankas, rekening bank, dompet digital, nomor rekening, atas nama, saldo awal, dan status aktif/tutup. |
| **12** | **Master Metode Pembayaran** | Tunai, Transfer Bank, QRIS, Loket BMT/AssalamPay, dll., lengkap dengan aturan wajib lampiran bukti dan rekening tujuan default. |
| **13** | **Master Mitra / Unit / Vendor / Penerima** | Daftar unit peminjam (misal UKM/Koperasi), supplier/vendor pengadaan barang & jasa, donatur, serta daftar staf/guru penerima gaji/honor. |
| **14** | **Master Format Penomoran Dokumen** | Pola penomoran otomatis yang bisa disesuaikan sekolah (contoh format Kuitansi, Pengajuan Belanja, Jurnal Koreksi/Void). |
| **15** | **Master Template Pesan Tagihan** | Teks pesan pengingat tagihan / kuitansi dengan placeholder dinamis (`{nama_siswa}`, `{nominal}`, `{jatuh_tempo}`) yang bisa diedit sekolah sendiri (untuk tombol `wa.me` maupun WA Gateway di tahap lanjutan). |
| **16** | **Master Pengaturan Printer & Template Struk** | Daftar profil printer per loket/perangkat (nama profil, jalur `USB Raw` / `Bluetooth COM` / `Driver Windows`, nama printer / `COM port`, baud rate, ukuran `58mm`/`80mm`/`A4`, karakter per baris, `auto-cut`, *cash drawer*, *feed lines*, mode QR, jumlah *copy*) + isi header/footer struk yang bisa ditambah/ubah/hapus tanpa edit kode (dipilih oleh masing-masing PC klien). |

> **Prinsip Instalasi Bersih:** Aplikasi cukup menyediakan **1 akun Superadmin awal** + tabel master siap pakai (opsional tersedia template impor/contoh yang seluruhnya dapat diedit atau dihapus sekolah), sehingga tidak ada nama orang, tarif, akun bank, atau kode anggaran yang terkunci mati di dalam kode.
