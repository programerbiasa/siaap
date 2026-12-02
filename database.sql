-- =========================================================================
-- SKRIP SKEMA LENGKAP DATABASE SIAAP (MariaDB / MySQL)
-- Sistem Informasi dan Aplikasi Administrasi Perbendaharaan
-- Database : siaap_db
-- Target   : Raspberry Pi SSD (/data/mysql/)
-- Catatan  : Seluruh master (COA, Jenis Transaksi, Tarif, Promo, Rekening,
--            Printer, User/Kepsek/Ketua Yayasan, Identitas/Logo) dinamis
--            dan dikelola dari UI oleh sekolah (Zero Hardcode).
-- =========================================================================

CREATE DATABASE IF NOT EXISTS `siaap_db`
    CHARACTER SET utf8mb4
    COLLATE utf8mb4_unicode_ci;

USE `siaap_db`;

SET NAMES utf8mb4;

-- =========================================================================
-- CLUSTER 1: PENGATURAN, BRANDING, PRINTER, PERIODE, USER, NOTIF, & AUDIT
-- =========================================================================

CREATE TABLE IF NOT EXISTS `pengaturan` (
    `kunci` VARCHAR(64) NOT NULL PRIMARY KEY,
    `nilai` TEXT NULL,
    `keterangan` VARCHAR(255) NULL,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `users` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `username` VARCHAR(50) NOT NULL UNIQUE,
    `password` VARCHAR(255) NOT NULL,
    `pin_hash` VARCHAR(255) NULL,
    `nama_lengkap` VARCHAR(120) NOT NULL,
    `nip_niy` VARCHAR(50) NULL,
    `jabatan` VARCHAR(100) NULL,
    `role` ENUM('superadmin', 'admin_tu', 'kepsek', 'ketua_yayasan') NOT NULL DEFAULT 'admin_tu',
    `is_default_signatory` TINYINT(1) NOT NULL DEFAULT 0,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `active_session_token` VARCHAR(255) NULL,
    `active_device_name` VARCHAR(150) NULL,
    `last_active_at` DATETIME NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    INDEX `idx_users_role_active` (`role`, `is_active`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `tahun_ajaran` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(20) NOT NULL UNIQUE,
    `nama` VARCHAR(100) NOT NULL,
    `tanggal_mulai` DATE NOT NULL,
    `tanggal_selesai` DATE NOT NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 0,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `periode_akuntansi` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `tahun_ajaran_id` INT UNSIGNED NULL,
    `tahun` SMALLINT UNSIGNED NOT NULL,
    `bulan` TINYINT UNSIGNED NOT NULL,
    `nama_periode` VARCHAR(50) NOT NULL,
    `status` ENUM('OPEN', 'LOCKED') NOT NULL DEFAULT 'OPEN',
    `locked_at` DATETIME NULL,
    `locked_by` INT UNSIGNED NULL,
    `catatan` VARCHAR(255) NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_periode_tahun_bulan` (`tahun`, `bulan`),
    CONSTRAINT `fk_periode_ta` FOREIGN KEY (`tahun_ajaran_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_periode_locked_by` FOREIGN KEY (`locked_by`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `format_nomor_dokumen` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode_dokumen` VARCHAR(30) NOT NULL UNIQUE,
    `prefix` VARCHAR(30) NOT NULL,
    `pola` VARCHAR(100) NOT NULL,
    `padding` TINYINT UNSIGNED NOT NULL DEFAULT 4,
    `reset_mode` ENUM('NONE', 'MONTHLY', 'YEARLY') NOT NULL DEFAULT 'MONTHLY',
    `last_period` VARCHAR(10) NULL,
    `last_seq` INT UNSIGNED NOT NULL DEFAULT 0,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `printer_profiles` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `nama_profil` VARCHAR(100) NOT NULL,
    `jalur_koneksi` ENUM('USB_RAW', 'BLUETOOTH_COM', 'WINDOWS_DRIVER', 'WEB_PRINT') NOT NULL DEFAULT 'USB_RAW',
    `target_port_nama` VARCHAR(150) NULL,
    `baud_rate` INT UNSIGNED NOT NULL DEFAULT 9600,
    `lebar_kertas` ENUM('58mm', '80mm', 'A4') NOT NULL DEFAULT '58mm',
    `karakter_per_baris` TINYINT UNSIGNED NOT NULL DEFAULT 32,
    `auto_cut` TINYINT(1) NOT NULL DEFAULT 0,
    `open_cash_drawer` TINYINT(1) NOT NULL DEFAULT 0,
    `feed_lines` TINYINT UNSIGNED NOT NULL DEFAULT 3,
    `qr_mode` ENUM('NATIVE', 'BITMAP', 'TEXT_ONLY') NOT NULL DEFAULT 'TEXT_ONLY',
    `jumlah_copy` TINYINT UNSIGNED NOT NULL DEFAULT 1,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `receipt_templates` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `nama_template` VARCHAR(100) NOT NULL,
    `header_text` TEXT NULL,
    `footer_text` TEXT NULL,
    `tampil_logo` TINYINT(1) NOT NULL DEFAULT 1,
    `tampil_qr` TINYINT(1) NOT NULL DEFAULT 1,
    `tampil_petugas` TINYINT(1) NOT NULL DEFAULT 1,
    `karakter_garis` CHAR(1) NOT NULL DEFAULT '-',
    `is_default` TINYINT(1) NOT NULL DEFAULT 0,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `template_pesan` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(50) NOT NULL UNIQUE,
    `nama_template` VARCHAR(100) NOT NULL,
    `isi_pesan` TEXT NOT NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `notifikasi_aktivitas` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `tipe_aktivitas` VARCHAR(50) NOT NULL,
    `judul` VARCHAR(180) NOT NULL,
    `ringkasan` TEXT NULL,
    `nominal` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `rekening_nama` VARCHAR(120) NULL,
    `metode_nama` VARCHAR(80) NULL,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NOT NULL,
    `source_channel` ENUM('XOJO_ONLINE', 'XOJO_OFFLINE_SYNC', 'WEB') NOT NULL DEFAULT 'XOJO_ONLINE',
    `entity_type` VARCHAR(60) NULL,
    `entity_uuid` CHAR(36) NULL,
    `occurred_at` DATETIME NOT NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_notif_occurred` (`occurred_at`),
    INDEX `idx_notif_operator` (`operator_user_id`),
    CONSTRAINT `fk_notif_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `notifikasi_baca` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `notifikasi_id` BIGINT UNSIGNED NOT NULL,
    `user_id` INT UNSIGNED NOT NULL,
    `read_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_notif_read_user` (`notifikasi_id`, `user_id`),
    CONSTRAINT `fk_notif_baca_notif` FOREIGN KEY (`notifikasi_id`) REFERENCES `notifikasi_aktivitas`(`id`) ON DELETE CASCADE,
    CONSTRAINT `fk_notif_baca_user` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `audit_logs` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NULL,
    `channel` ENUM('WEB', 'XOJO') NOT NULL DEFAULT 'WEB',
    `device_code` VARCHAR(50) NULL,
    `aksi` VARCHAR(60) NOT NULL,
    `entity_type` VARCHAR(60) NOT NULL,
    `entity_uuid` CHAR(36) NULL,
    `data_sebelum` JSON NULL,
    `data_sesudah` JSON NULL,
    `keterangan` VARCHAR(255) NULL,
    `ip_address` VARCHAR(45) NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_audit_entity` (`entity_type`, `entity_uuid`),
    INDEX `idx_audit_created` (`created_at`),
    CONSTRAINT `fk_audit_user` FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- =========================================================================
-- CLUSTER 2: SUBJEK, AKADEMIK, & MITRA / PIHAK TERKAIT
-- =========================================================================

CREATE TABLE IF NOT EXISTS `kelas` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(20) NOT NULL UNIQUE,
    `nama_kelas` VARCHAR(60) NOT NULL,
    `tingkat` TINYINT UNSIGNED NOT NULL DEFAULT 1,
    `wali_kelas` VARCHAR(120) NULL,
    `urutan` TINYINT UNSIGNED NOT NULL DEFAULT 1,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `kategori_siswa` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(30) NOT NULL UNIQUE,
    `nama_kategori` VARCHAR(100) NOT NULL,
    `keterangan` VARCHAR(255) NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `asal_sekolah` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `nama_sekolah` VARCHAR(150) NOT NULL UNIQUE,
    `is_internal_yayasan` TINYINT(1) NOT NULL DEFAULT 0,
    `alamat` VARCHAR(255) NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `siswa` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `nis` VARCHAR(30) NULL UNIQUE,
    `nisn` VARCHAR(30) NULL,
    `no_pendaftaran` VARCHAR(40) NULL,
    `nama_lengkap` VARCHAR(150) NOT NULL,
    `jenis_kelamin` ENUM('L', 'P') NULL,
    `tempat_lahir` VARCHAR(80) NULL,
    `tanggal_lahir` DATE NULL,
    `tahun_ajaran_masuk_id` INT UNSIGNED NULL,
    `kelas_id` INT UNSIGNED NULL,
    `kategori_siswa_id` INT UNSIGNED NULL,
    `asal_sekolah_id` INT UNSIGNED NULL,
    `is_alumni_tk` TINYINT(1) NOT NULL DEFAULT 0,
    `tanggal_formulir_kembali` DATE NULL,
    `status` ENUM('CALON_PPDB', 'AKTIF', 'LULUS', 'PINDAH', 'BATAL') NOT NULL DEFAULT 'CALON_PPDB',
    `nama_wali` VARCHAR(150) NULL,
    `hp_wali` VARCHAR(30) NULL,
    `alamat` TEXT NULL,
    `catatan` TEXT NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    INDEX `idx_siswa_nama` (`nama_lengkap`),
    INDEX `idx_siswa_status_kelas` (`status`, `kelas_id`),
    INDEX `idx_siswa_nisn` (`nisn`),
    CONSTRAINT `fk_siswa_ta_masuk` FOREIGN KEY (`tahun_ajaran_masuk_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_siswa_kelas` FOREIGN KEY (`kelas_id`) REFERENCES `kelas`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_siswa_kategori` FOREIGN KEY (`kategori_siswa_id`) REFERENCES `kategori_siswa`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_siswa_asal` FOREIGN KEY (`asal_sekolah_id`) REFERENCES `asal_sekolah`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `riwayat_kelas` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `siswa_id` INT UNSIGNED NOT NULL,
    `tahun_ajaran_id` INT UNSIGNED NOT NULL,
    `kelas_id` INT UNSIGNED NOT NULL,
    `kategori_siswa_id` INT UNSIGNED NULL,
    `status_akhir` ENUM('AKTIF', 'NAIK', 'TINGGAL', 'LULUS', 'PINDAH') NOT NULL DEFAULT 'AKTIF',
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_riwayat_siswa_ta` (`siswa_id`, `tahun_ajaran_id`),
    CONSTRAINT `fk_riwayat_siswa` FOREIGN KEY (`siswa_id`) REFERENCES `siswa`(`id`) ON DELETE CASCADE,
    CONSTRAINT `fk_riwayat_ta` FOREIGN KEY (`tahun_ajaran_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_riwayat_kelas` FOREIGN KEY (`kelas_id`) REFERENCES `kelas`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_riwayat_kategori` FOREIGN KEY (`kategori_siswa_id`) REFERENCES `kategori_siswa`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `mitra_pihak` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(30) NULL UNIQUE,
    `nama_mitra` VARCHAR(150) NOT NULL,
    `jenis` ENUM('UNIT_INTERNAL', 'VENDOR', 'PEGAWAI', 'DONATUR', 'LAINNYA') NOT NULL DEFAULT 'LAINNYA',
    `kontak` VARCHAR(50) NULL,
    `alamat` VARCHAR(255) NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- =========================================================================
-- CLUSTER 3: BAGAN AKUN (COA), RKAS, & ATURAN DINAMIS
-- =========================================================================

CREATE TABLE IF NOT EXISTS `coa_accounts` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `parent_id` INT UNSIGNED NULL,
    `kode_akun` VARCHAR(40) NOT NULL UNIQUE,
    `nama_akun` VARCHAR(180) NOT NULL,
    `tipe` ENUM('ASET', 'KEWAJIBAN', 'EKUITAS', 'PENDAPATAN', 'BELANJA') NOT NULL,
    `level` TINYINT UNSIGNED NOT NULL DEFAULT 1,
    `is_header` TINYINT(1) NOT NULL DEFAULT 0,
    `urutan` INT NOT NULL DEFAULT 0,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    INDEX `idx_coa_parent_urutan` (`parent_id`, `urutan`),
    CONSTRAINT `fk_coa_parent` FOREIGN KEY (`parent_id`) REFERENCES `coa_accounts`(`id`) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rkas_anggaran` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `tahun_ajaran_id` INT UNSIGNED NOT NULL,
    `coa_id` INT UNSIGNED NOT NULL,
    `pagu_anggaran` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `mode_kontrol` ENUM('PERINGATAN', 'BLOKIR', 'BEBAS') NOT NULL DEFAULT 'PERINGATAN',
    `keterangan` VARCHAR(255) NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_rkas_ta_coa` (`tahun_ajaran_id`, `coa_id`),
    CONSTRAINT `fk_rkas_ta` FOREIGN KEY (`tahun_ajaran_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_rkas_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `jenis_transaksi` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(40) NOT NULL UNIQUE,
    `nama` VARCHAR(150) NOT NULL,
    `arah` ENUM('PEMASUKAN_SISWA', 'PEMASUKAN_UMUM', 'PENGELUARAN', 'MUTASI_INTERNAL', 'HUTANG_PIUTANG') NOT NULL,
    `coa_id` INT UNSIGNED NULL,
    `sifat_penagihan` ENUM('SEKALI', 'BULANAN', 'TAHUNAN', 'ANGSURAN', 'INSIDENTAL') NOT NULL DEFAULT 'INSIDENTAL',
    `trigger_otomatis` ENUM('MANUAL', 'PPDB_AMBIL_FORM', 'PPDB_KEMBALI_FORM', 'AWAL_BULAN', 'AWAL_TAHUN_AJARAN') NOT NULL DEFAULT 'MANUAL',
    `nominal_default` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `potongan_alumni_tk` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `max_termin_angsuran` TINYINT UNSIGNED NOT NULL DEFAULT 1,
    `jatuh_tempo_hari` TINYINT UNSIGNED NULL,
    `urutan` INT NOT NULL DEFAULT 0,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    INDEX `idx_jenis_arah_active` (`arah`, `is_active`),
    CONSTRAINT `fk_jenis_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `matriks_tarif` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `jenis_transaksi_id` INT UNSIGNED NOT NULL,
    `tahun_ajaran_id` INT UNSIGNED NULL,
    `kategori_siswa_id` INT UNSIGNED NULL,
    `kelas_id` INT UNSIGNED NULL,
    `nominal` DECIMAL(15,2) NOT NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    CONSTRAINT `fk_tarif_jenis` FOREIGN KEY (`jenis_transaksi_id`) REFERENCES `jenis_transaksi`(`id`) ON DELETE CASCADE,
    CONSTRAINT `fk_tarif_ta` FOREIGN KEY (`tahun_ajaran_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_tarif_kat` FOREIGN KEY (`kategori_siswa_id`) REFERENCES `kategori_siswa`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_tarif_kelas` FOREIGN KEY (`kelas_id`) REFERENCES `kelas`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `aturan_diskon` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(40) NOT NULL UNIQUE,
    `nama_diskon` VARCHAR(150) NOT NULL,
    `jenis_transaksi_id` INT UNSIGNED NULL,
    `tipe_potongan` ENUM('NOMINAL', 'PERSEN') NOT NULL DEFAULT 'NOMINAL',
    `nilai_potongan` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `syarat_asal_sekolah_id` INT UNSIGNED NULL,
    `syarat_internal_yayasan` TINYINT(1) NULL,
    `syarat_kategori_siswa_id` INT UNSIGNED NULL,
    `berlaku_mulai` DATE NULL,
    `berlaku_selesai` DATE NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    CONSTRAINT `fk_diskon_jenis` FOREIGN KEY (`jenis_transaksi_id`) REFERENCES `jenis_transaksi`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_diskon_asal` FOREIGN KEY (`syarat_asal_sekolah_id`) REFERENCES `asal_sekolah`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_diskon_kat` FOREIGN KEY (`syarat_kategori_siswa_id`) REFERENCES `kategori_siswa`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- =========================================================================
-- CLUSTER 4: TAGIHAN, ANGSURAN, PEMBAYARAN, & PIUTANG/HUTANG
-- =========================================================================

CREATE TABLE IF NOT EXISTS `rekening_kas_bank` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(30) NOT NULL UNIQUE,
    `nama_akun` VARCHAR(120) NOT NULL,
    `jenis` ENUM('TUNAI', 'BANK', 'DOMPET_DIGITAL') NOT NULL DEFAULT 'TUNAI',
    `nama_bank` VARCHAR(80) NULL,
    `nomor_rekening` VARCHAR(60) NULL,
    `atas_nama` VARCHAR(120) NULL,
    `saldo_awal` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `tanggal_saldo_awal` DATE NULL,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `metode_pembayaran` (
    `id` INT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `kode` VARCHAR(30) NOT NULL UNIQUE,
    `nama_metode` VARCHAR(80) NOT NULL,
    `rekening_default_id` INT UNSIGNED NULL,
    `wajib_referensi` TINYINT(1) NOT NULL DEFAULT 0,
    `wajib_bukti_foto` TINYINT(1) NOT NULL DEFAULT 0,
    `is_active` TINYINT(1) NOT NULL DEFAULT 1,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    `deleted_at` DATETIME NULL,
    CONSTRAINT `fk_metode_rekening` FOREIGN KEY (`rekening_default_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `tagihan_siswa` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `nomor_tagihan` VARCHAR(60) NOT NULL UNIQUE,
    `siswa_id` INT UNSIGNED NOT NULL,
    `tahun_ajaran_id` INT UNSIGNED NOT NULL,
    `jenis_transaksi_id` INT UNSIGNED NOT NULL,
    `coa_id` INT UNSIGNED NULL,
    `nama_item_snapshot` VARCHAR(150) NOT NULL,
    `periode_bulan` TINYINT UNSIGNED NULL,
    `periode_tahun` SMALLINT UNSIGNED NULL,
    `nominal_awal` DECIMAL(15,2) NOT NULL,
    `diskon_snapshot` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `keterangan_diskon` VARCHAR(180) NULL,
    `nominal_netto` DECIMAL(15,2) NOT NULL,
    `total_terbayar` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `sisa_tagihan` DECIMAL(15,2) NOT NULL,
    `tanggal_terbit` DATE NOT NULL,
    `tanggal_jatuh_tempo` DATE NULL,
    `status` ENUM('UNPAID', 'PARTIAL', 'PAID', 'VOID') NOT NULL DEFAULT 'UNPAID',
    `is_tunggakan_lalu` TINYINT(1) NOT NULL DEFAULT 0,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NULL,
    `catatan` VARCHAR(255) NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX `idx_tagihan_siswa_status` (`siswa_id`, `status`),
    INDEX `idx_tagihan_tempo_status` (`tanggal_jatuh_tempo`, `status`),
    INDEX `idx_tagihan_periode` (`periode_tahun`, `periode_bulan`),
    CONSTRAINT `fk_tagihan_siswa` FOREIGN KEY (`siswa_id`) REFERENCES `siswa`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_tagihan_ta` FOREIGN KEY (`tahun_ajaran_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_tagihan_jenis` FOREIGN KEY (`jenis_transaksi_id`) REFERENCES `jenis_transaksi`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_tagihan_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_tagihan_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `termin_angsuran` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `tagihan_id` BIGINT UNSIGNED NOT NULL,
    `termin_ke` TINYINT UNSIGNED NOT NULL,
    `tanggal_jatuh_tempo` DATE NOT NULL,
    `nominal_rencana` DECIMAL(15,2) NOT NULL,
    `nominal_terbayar` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `status` ENUM('UNPAID', 'PARTIAL', 'PAID', 'VOID') NOT NULL DEFAULT 'UNPAID',
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY `uq_termin_tagihan_ke` (`tagihan_id`, `termin_ke`),
    CONSTRAINT `fk_termin_tagihan` FOREIGN KEY (`tagihan_id`) REFERENCES `tagihan_siswa`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `pembayaran` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `idempotency_key` CHAR(36) NOT NULL UNIQUE,
    `nomor_kuitansi` VARCHAR(60) NOT NULL UNIQUE,
    `kategori_penerimaan` ENUM('SISWA', 'UMUM') NOT NULL DEFAULT 'SISWA',
    `siswa_id` INT UNSIGNED NULL,
    `mitra_id` INT UNSIGNED NULL,
    `jenis_transaksi_id` INT UNSIGNED NULL,
    `coa_id` INT UNSIGNED NULL,
    `rekening_id` INT UNSIGNED NOT NULL,
    `metode_bayar_id` INT UNSIGNED NOT NULL,
    `tanggal_bayar` DATETIME NOT NULL,
    `total_bayar` DECIMAL(15,2) NOT NULL,
    `uang_diterima` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `kembalian` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `nomor_referensi` VARCHAR(100) NULL,
    `bukti_path` VARCHAR(255) NULL,
    `keterangan` VARCHAR(255) NULL,
    `status` ENUM('POSTED', 'VOID') NOT NULL DEFAULT 'POSTED',
    `void_reason` VARCHAR(255) NULL,
    `voided_at` DATETIME NULL,
    `voided_by` INT UNSIGNED NULL,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NOT NULL,
    `device_code` VARCHAR(40) NULL,
    `synced_at` DATETIME NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX `idx_bayar_tanggal_status` (`tanggal_bayar`, `status`),
    INDEX `idx_bayar_siswa` (`siswa_id`),
    INDEX `idx_bayar_operator_tanggal` (`operator_user_id`, `tanggal_bayar`),
    CONSTRAINT `fk_bayar_siswa` FOREIGN KEY (`siswa_id`) REFERENCES `siswa`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_bayar_mitra` FOREIGN KEY (`mitra_id`) REFERENCES `mitra_pihak`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_bayar_jenis` FOREIGN KEY (`jenis_transaksi_id`) REFERENCES `jenis_transaksi`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_bayar_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_bayar_rekening` FOREIGN KEY (`rekening_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_bayar_metode` FOREIGN KEY (`metode_bayar_id`) REFERENCES `metode_pembayaran`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_bayar_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_bayar_voided_by` FOREIGN KEY (`voided_by`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `alokasi_pembayaran` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `pembayaran_id` BIGINT UNSIGNED NOT NULL,
    `tagihan_id` BIGINT UNSIGNED NOT NULL,
    `termin_id` BIGINT UNSIGNED NULL,
    `nominal_alokasi` DECIMAL(15,2) NOT NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_alokasi_pembayaran` (`pembayaran_id`),
    INDEX `idx_alokasi_tagihan` (`tagihan_id`),
    CONSTRAINT `fk_alokasi_bayar` FOREIGN KEY (`pembayaran_id`) REFERENCES `pembayaran`(`id`) ON DELETE CASCADE,
    CONSTRAINT `fk_alokasi_tagihan` FOREIGN KEY (`tagihan_id`) REFERENCES `tagihan_siswa`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_alokasi_termin` FOREIGN KEY (`termin_id`) REFERENCES `termin_angsuran`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `piutang_hutang_eksternal` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `jenis` ENUM('PIUTANG', 'HUTANG') NOT NULL,
    `kode_dokumen` VARCHAR(60) NOT NULL UNIQUE,
    `mitra_id` INT UNSIGNED NULL,
    `coa_id` INT UNSIGNED NULL,
    `uraian` VARCHAR(255) NOT NULL,
    `tanggal_catat` DATE NOT NULL,
    `tanggal_jatuh_tempo` DATE NULL,
    `nominal_pokok` DECIMAL(15,2) NOT NULL,
    `total_selesai` DECIMAL(15,2) NOT NULL DEFAULT 0.00,
    `sisa_saldo` DECIMAL(15,2) NOT NULL,
    `status` ENUM('OPEN', 'PARTIAL', 'SETTLED', 'VOID') NOT NULL DEFAULT 'OPEN',
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NOT NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX `idx_ph_jenis_status` (`jenis`, `status`),
    CONSTRAINT `fk_ph_mitra` FOREIGN KEY (`mitra_id`) REFERENCES `mitra_pihak`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_ph_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_ph_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- =========================================================================
-- CLUSTER 5: PENGELUARAN, MUTASI INTERNAL, LEDGER, TUTUP KAS, & SYNC
-- =========================================================================

CREATE TABLE IF NOT EXISTS `pengeluaran` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `idempotency_key` CHAR(36) NOT NULL UNIQUE,
    `nomor_dokumen` VARCHAR(60) NOT NULL UNIQUE,
    `tahun_ajaran_id` INT UNSIGNED NULL,
    `coa_id` INT UNSIGNED NOT NULL,
    `jenis_transaksi_id` INT UNSIGNED NULL,
    `mitra_id` INT UNSIGNED NULL,
    `rekening_id` INT UNSIGNED NULL,
    `metode_bayar_id` INT UNSIGNED NULL,
    `tanggal_transaksi` DATETIME NOT NULL,
    `uraian` VARCHAR(255) NOT NULL,
    `nominal` DECIMAL(15,2) NOT NULL,
    `is_over_budget` TINYINT(1) NOT NULL DEFAULT 0,
    `is_accrual_hutang` TINYINT(1) NOT NULL DEFAULT 0,
    `piutang_hutang_id` BIGINT UNSIGNED NULL,
    `nomor_referensi` VARCHAR(100) NULL,
    `status` ENUM('POSTED', 'VOID') NOT NULL DEFAULT 'POSTED',
    `void_reason` VARCHAR(255) NULL,
    `voided_at` DATETIME NULL,
    `voided_by` INT UNSIGNED NULL,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NOT NULL,
    `device_code` VARCHAR(40) NULL,
    `synced_at` DATETIME NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX `idx_keluar_tanggal_status` (`tanggal_transaksi`, `status`),
    INDEX `idx_keluar_coa` (`coa_id`),
    INDEX `idx_keluar_operator` (`operator_user_id`),
    CONSTRAINT `fk_keluar_ta` FOREIGN KEY (`tahun_ajaran_id`) REFERENCES `tahun_ajaran`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_keluar_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_keluar_jenis` FOREIGN KEY (`jenis_transaksi_id`) REFERENCES `jenis_transaksi`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_keluar_mitra` FOREIGN KEY (`mitra_id`) REFERENCES `mitra_pihak`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_keluar_rekening` FOREIGN KEY (`rekening_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_keluar_metode` FOREIGN KEY (`metode_bayar_id`) REFERENCES `metode_pembayaran`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_keluar_ph` FOREIGN KEY (`piutang_hutang_id`) REFERENCES `piutang_hutang_eksternal`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_keluar_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_keluar_voided_by` FOREIGN KEY (`voided_by`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `lampiran_pengeluaran` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `pengeluaran_id` BIGINT UNSIGNED NOT NULL,
    `nama_file_asli` VARCHAR(255) NOT NULL,
    `storage_path` VARCHAR(255) NOT NULL,
    `mime_type` VARCHAR(80) NOT NULL,
    `ukuran_bytes` INT UNSIGNED NOT NULL DEFAULT 0,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT `fk_lampiran_keluar` FOREIGN KEY (`pengeluaran_id`) REFERENCES `pengeluaran`(`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `mutasi_internal` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `idempotency_key` CHAR(36) NOT NULL UNIQUE,
    `nomor_mutasi` VARCHAR(60) NOT NULL UNIQUE,
    `dari_rekening_id` INT UNSIGNED NOT NULL,
    `ke_rekening_id` INT UNSIGNED NOT NULL,
    `tanggal_mutasi` DATETIME NOT NULL,
    `nominal` DECIMAL(15,2) NOT NULL,
    `nomor_referensi` VARCHAR(100) NULL,
    `keterangan` VARCHAR(255) NULL,
    `status` ENUM('POSTED', 'VOID') NOT NULL DEFAULT 'POSTED',
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NOT NULL,
    `device_code` VARCHAR(40) NULL,
    `synced_at` DATETIME NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX `idx_mutasi_tanggal` (`tanggal_mutasi`, `status`),
    CONSTRAINT `fk_mutasi_dari` FOREIGN KEY (`dari_rekening_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_mutasi_ke` FOREIGN KEY (`ke_rekening_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_mutasi_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `jurnal_kas` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `rekening_id` INT UNSIGNED NOT NULL,
    `coa_id` INT UNSIGNED NULL,
    `tanggal_posting` DATETIME NOT NULL,
    `tipe_sumber` ENUM('SALDO_AWAL', 'PEMBAYARAN', 'PENGELUARAN', 'MUTASI_KELUAR', 'MUTASI_MASUK', 'PIUTANG_BAYAR', 'HUTANG_BAYAR', 'VOID_REVERSAL') NOT NULL,
    `sumber_uuid` CHAR(36) NULL,
    `arah` ENUM('MASUK', 'KELUAR') NOT NULL,
    `nominal` DECIMAL(15,2) NOT NULL,
    `uraian` VARCHAR(255) NOT NULL,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_jurnal_rek_tgl` (`rekening_id`, `tanggal_posting`),
    INDEX `idx_jurnal_sumber` (`sumber_uuid`),
    CONSTRAINT `fk_jurnal_rek` FOREIGN KEY (`rekening_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_jurnal_coa` FOREIGN KEY (`coa_id`) REFERENCES `coa_accounts`(`id`) ON DELETE SET NULL,
    CONSTRAINT `fk_jurnal_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `tutup_kas_harian` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `uuid` CHAR(36) NOT NULL UNIQUE,
    `idempotency_key` CHAR(36) NOT NULL UNIQUE,
    `rekening_id` INT UNSIGNED NOT NULL,
    `tanggal_tutup` DATE NOT NULL,
    `saldo_sistem` DECIMAL(15,2) NOT NULL,
    `saldo_fisik` DECIMAL(15,2) NOT NULL,
    `selisih` DECIMAL(15,2) NOT NULL,
    `rincian_pecahan` JSON NULL,
    `catatan` VARCHAR(255) NULL,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NOT NULL,
    `device_code` VARCHAR(40) NULL,
    `synced_at` DATETIME NULL,
    `created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_tutup_kas_tgl` (`tanggal_tutup`, `rekening_id`),
    CONSTRAINT `fk_tutup_rek` FOREIGN KEY (`rekening_id`) REFERENCES `rekening_kas_bank`(`id`) ON DELETE RESTRICT,
    CONSTRAINT `fk_tutup_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sync_logs` (
    `id` BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    `idempotency_key` CHAR(36) NOT NULL UNIQUE,
    `device_code` VARCHAR(40) NOT NULL,
    `entity_type` VARCHAR(60) NOT NULL,
    `entity_uuid` CHAR(36) NOT NULL,
    `operator_user_id` INT UNSIGNED NULL,
    `operator_name` VARCHAR(120) NULL,
    `status` ENUM('SYNCED', 'DUPLICATE_IGNORED', 'FAILED') NOT NULL DEFAULT 'SYNCED',
    `pesan` VARCHAR(255) NULL,
    `client_created_at` DATETIME NULL,
    `synced_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX `idx_sync_device_time` (`device_code`, `synced_at`),
    CONSTRAINT `fk_sync_operator` FOREIGN KEY (`operator_user_id`) REFERENCES `users`(`id`) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- =========================================================================
-- DATA AWAL MINIMAL (INSTALASI BERSIH — SEMUA NILAI & MASTER DIKELOLA SEKOLAH)
-- =========================================================================

INSERT INTO `pengaturan` (`kunci`, `nilai`, `keterangan`) VALUES
('singkatan_aplikasi', 'SIAAP', 'Singkatan aplikasi (dapat diubah dari Master Identitas)'),
('nama_aplikasi', 'Sistem Informasi dan Aplikasi Administrasi Perbendaharaan', 'Nama lengkap aplikasi (dapat diubah dari Master Identitas)'),
('tagline_aplikasi', 'Administrasi Keuangan & Perbendaharaan Sekolah', 'Tagline singkat aplikasi'),
('nama_instansi', 'SD Kreatif Cendekia', 'Nama sekolah / instansi'),
('nama_yayasan', '', 'Nama yayasan pengelola'),
('alamat_instansi', '', 'Alamat resmi lembaga untuk kop laporan'),
('telepon_instansi', '', 'Nomor telepon resmi untuk kop laporan & struk'),
('email_instansi', '', 'Email resmi lembaga'),
('kota_cetak', '', 'Kota penanggalan pada blok tanda tangan laporan'),
('app_path', '/siaap/', 'Path URL aplikasi pada web server'),
('logo_aplikasi', 'assets/images/logo.png', 'Path relatif logo aplikasi & kop laporan'),
('logo_version', '1', 'Versi cache-buster logo untuk sinkronisasi Web dan Xojo'),
('github_repo', 'programerbiasa/siaap', 'Repositori GitHub sumber rilis SIAAP (owner/repo)'),
('github_web_prefix', 'web-v', 'Prefix tag rilis Web Laravel pada GitHub Releases'),
('github_desktop_prefix', 'desktop-v', 'Prefix tag rilis Desktop Xojo (.exe) pada GitHub Releases')
ON DUPLICATE KEY UPDATE `kunci` = `kunci`;

INSERT IGNORE INTO `users` (
    `uuid`, `username`, `password`, `nama_lengkap`, `jabatan`, `role`, `is_default_signatory`, `is_active`
) VALUES (
    '00000000-0000-4000-8000-000000000001',
    'superadmin',
    '$2y$10$27MHbuh/rG7WVS2HoM6RpuzZTZ2dgMa9Ll1cIlOwCEDcOMmVWDCGe',
    'SuperAdmin Sistem',
    'Administrator Sistem',
    'superadmin',
    0,
    1
);

INSERT IGNORE INTO `format_nomor_dokumen` (`uuid`, `kode_dokumen`, `prefix`, `pola`, `padding`, `reset_mode`) VALUES
('00000000-0000-4000-8000-000000000101', 'KUITANSI', 'KWT', '{PREFIX}-{DEVICE}-{YYYY}{MM}-{SEQ}', 4, 'MONTHLY'),
('00000000-0000-4000-8000-000000000102', 'INVOICE', 'INV', '{PREFIX}-{YYYY}{MM}-{SEQ}', 4, 'MONTHLY'),
('00000000-0000-4000-8000-000000000103', 'PENGELUARAN', 'BKK', '{PREFIX}-{DEVICE}-{YYYY}{MM}-{SEQ}', 4, 'MONTHLY'),
('00000000-0000-4000-8000-000000000104', 'MUTASI', 'MTS', '{PREFIX}-{DEVICE}-{YYYY}{MM}-{SEQ}', 4, 'MONTHLY'),
('00000000-0000-4000-8000-000000000105', 'VOID', 'REV', '{PREFIX}-{YYYY}{MM}-{SEQ}', 4, 'MONTHLY'),
('00000000-0000-4000-8000-000000000106', 'PIUTANG_HUTANG', 'PHK', '{PREFIX}-{YYYY}{MM}-{SEQ}', 4, 'YEARLY');
