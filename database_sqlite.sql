-- =========================================================================
-- SKRIP SKEMA SQLITE LOKAL (APLIKASI DESKTOP XOJO — OFFLINE FIRST)
-- Sistem Informasi dan Aplikasi Administrasi Perbendaharaan (SIAAP)
-- Catatan: Menjalankan WAL mode & synchronous FULL untuk ketahanan mati lampu.
-- =========================================================================

PRAGMA journal_mode = WAL;
PRAGMA synchronous = FULL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS `sync_state` (
    `kunci` TEXT PRIMARY KEY,
    `nilai` TEXT NULL,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `local_assets` (
    `kunci` TEXT PRIMARY KEY,
    `version` TEXT NOT NULL DEFAULT '1',
    `mime_type` TEXT NULL,
    `data_blob` BLOB NOT NULL,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `local_printer_binding` (
    `id` INTEGER PRIMARY KEY CHECK (`id` = 1),
    `printer_profile_uuid` TEXT NULL,
    `override_jalur` TEXT NULL,
    `override_target` TEXT NULL,
    `override_baud_rate` INTEGER NULL,
    `override_lebar_kertas` TEXT NULL,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `pengaturan` (
    `kunci` TEXT PRIMARY KEY,
    `nilai` TEXT NULL,
    `keterangan` TEXT NULL,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `users` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `username` TEXT NOT NULL UNIQUE,
    `password` TEXT NOT NULL,
    `pin_hash` TEXT NULL,
    `nama_lengkap` TEXT NOT NULL,
    `nip_niy` TEXT NULL,
    `jabatan` TEXT NULL,
    `role` TEXT NOT NULL DEFAULT 'admin_tu',
    `is_default_signatory` INTEGER NOT NULL DEFAULT 0,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `tahun_ajaran` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama` TEXT NOT NULL,
    `tanggal_mulai` TEXT NOT NULL,
    `tanggal_selesai` TEXT NOT NULL,
    `is_active` INTEGER NOT NULL DEFAULT 0,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `periode_akuntansi` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `tahun_ajaran_id` INTEGER NULL,
    `tahun` INTEGER NOT NULL,
    `bulan` INTEGER NOT NULL,
    `nama_periode` TEXT NOT NULL,
    `status` TEXT NOT NULL DEFAULT 'OPEN',
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    UNIQUE (`tahun`, `bulan`)
);

CREATE TABLE IF NOT EXISTS `printer_profiles` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `nama_profil` TEXT NOT NULL,
    `jalur_koneksi` TEXT NOT NULL DEFAULT 'USB_RAW',
    `target_port_nama` TEXT NULL,
    `baud_rate` INTEGER NOT NULL DEFAULT 9600,
    `lebar_kertas` TEXT NOT NULL DEFAULT '58mm',
    `karakter_per_baris` INTEGER NOT NULL DEFAULT 32,
    `auto_cut` INTEGER NOT NULL DEFAULT 0,
    `open_cash_drawer` INTEGER NOT NULL DEFAULT 0,
    `feed_lines` INTEGER NOT NULL DEFAULT 3,
    `qr_mode` TEXT NOT NULL DEFAULT 'TEXT_ONLY',
    `jumlah_copy` INTEGER NOT NULL DEFAULT 1,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `receipt_templates` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `nama_template` TEXT NOT NULL,
    `header_text` TEXT NULL,
    `footer_text` TEXT NULL,
    `tampil_logo` INTEGER NOT NULL DEFAULT 1,
    `tampil_qr` INTEGER NOT NULL DEFAULT 1,
    `tampil_petugas` INTEGER NOT NULL DEFAULT 1,
    `karakter_garis` TEXT NOT NULL DEFAULT '-',
    `is_default` INTEGER NOT NULL DEFAULT 0,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `kelas` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama_kelas` TEXT NOT NULL,
    `tingkat` INTEGER NOT NULL DEFAULT 1,
    `urutan` INTEGER NOT NULL DEFAULT 1,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `kategori_siswa` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama_kategori` TEXT NOT NULL,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `asal_sekolah` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `nama_sekolah` TEXT NOT NULL UNIQUE,
    `is_internal_yayasan` INTEGER NOT NULL DEFAULT 0,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `siswa` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `nis` TEXT NULL UNIQUE,
    `nisn` TEXT NULL,
    `no_pendaftaran` TEXT NULL,
    `nama_lengkap` TEXT NOT NULL,
    `jenis_kelamin` TEXT NULL,
    `tahun_ajaran_masuk_uuid` TEXT NULL,
    `kelas_id` INTEGER NULL,
    `kategori_siswa_id` INTEGER NULL,
    `asal_sekolah_id` INTEGER NULL,
    `is_alumni_tk` INTEGER NOT NULL DEFAULT 0,
    `kelas_uuid` TEXT NULL,
    `kategori_siswa_uuid` TEXT NULL,
    `asal_sekolah_uuid` TEXT NULL,
    `tanggal_formulir_kembali` TEXT NULL,
    `status` TEXT NOT NULL DEFAULT 'CALON_PPDB',
    `nama_wali` TEXT NULL,
    `hp_wali` TEXT NULL,
    `alamat` TEXT NULL,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `mitra_pihak` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NULL UNIQUE,
    `nama_mitra` TEXT NOT NULL,
    `jenis` TEXT NOT NULL DEFAULT 'LAINNYA',
    `kontak` TEXT NULL,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `coa_accounts` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `parent_uuid` TEXT NULL,
    `kode_akun` TEXT NOT NULL UNIQUE,
    `nama_akun` TEXT NOT NULL,
    `tipe` TEXT NOT NULL,
    `level` INTEGER NOT NULL DEFAULT 1,
    `is_header` INTEGER NOT NULL DEFAULT 0,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `rkas_anggaran` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `tahun_ajaran_uuid` TEXT NOT NULL,
    `coa_uuid` TEXT NOT NULL,
    `pagu_anggaran` NUMERIC NOT NULL DEFAULT 0,
    `mode_kontrol` TEXT NOT NULL DEFAULT 'PERINGATAN',
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `jenis_transaksi` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama` TEXT NOT NULL,
    `arah` TEXT NOT NULL,
    `coa_uuid` TEXT NULL,
    `sifat_penagihan` TEXT NOT NULL DEFAULT 'INSIDENTAL',
    `trigger_otomatis` TEXT NOT NULL DEFAULT 'MANUAL',
    `nominal_default` NUMERIC NOT NULL DEFAULT 0,
    `potongan_alumni_tk` NUMERIC NOT NULL DEFAULT 0,
    `max_termin_angsuran` INTEGER NOT NULL DEFAULT 1,
    `jatuh_tempo_hari` INTEGER NULL,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `matriks_tarif` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `jenis_transaksi_uuid` TEXT NOT NULL,
    `tahun_ajaran_uuid` TEXT NULL,
    `kategori_siswa_uuid` TEXT NULL,
    `kelas_uuid` TEXT NULL,
    `nominal` NUMERIC NOT NULL,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `aturan_diskon` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama_diskon` TEXT NOT NULL,
    `jenis_transaksi_uuid` TEXT NULL,
    `tipe_potongan` TEXT NOT NULL DEFAULT 'NOMINAL',
    `nilai_potongan` NUMERIC NOT NULL DEFAULT 0,
    `syarat_asal_sekolah_uuid` TEXT NULL,
    `syarat_internal_yayasan` INTEGER NULL,
    `syarat_kategori_siswa_uuid` TEXT NULL,
    `berlaku_mulai` TEXT NULL,
    `berlaku_selesai` TEXT NULL,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `rekening_kas_bank` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama_akun` TEXT NOT NULL,
    `jenis` TEXT NOT NULL DEFAULT 'TUNAI',
    `nomor_rekening` TEXT NULL,
    `saldo_awal` NUMERIC NOT NULL DEFAULT 0,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `metode_pembayaran` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode` TEXT NOT NULL UNIQUE,
    `nama_metode` TEXT NOT NULL,
    `rekening_default_uuid` TEXT NULL,
    `wajib_referensi` INTEGER NOT NULL DEFAULT 0,
    `wajib_bukti_foto` INTEGER NOT NULL DEFAULT 0,
    `is_active` INTEGER NOT NULL DEFAULT 1,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `tagihan_siswa` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `nomor_tagihan` TEXT NOT NULL UNIQUE,
    `siswa_uuid` TEXT NOT NULL,
    `tahun_ajaran_uuid` TEXT NOT NULL,
    `jenis_transaksi_uuid` TEXT NOT NULL,
    `coa_uuid` TEXT NULL,
    `nama_item_snapshot` TEXT NOT NULL,
    `periode_bulan` INTEGER NULL,
    `periode_tahun` INTEGER NULL,
    `nominal_awal` NUMERIC NOT NULL,
    `diskon_snapshot` NUMERIC NOT NULL DEFAULT 0,
    `nominal_netto` NUMERIC NOT NULL,
    `total_terbayar` NUMERIC NOT NULL DEFAULT 0,
    `sisa_tagihan` NUMERIC NOT NULL,
    `tanggal_terbit` TEXT NOT NULL,
    `tanggal_jatuh_tempo` TEXT NULL,
    `status` TEXT NOT NULL DEFAULT 'UNPAID',
    `operator_user_id` INTEGER NULL,
    `operator_name` TEXT NULL,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `pembayaran` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `idempotency_key` TEXT NOT NULL UNIQUE,
    `nomor_kuitansi` TEXT NOT NULL UNIQUE,
    `kategori_penerimaan` TEXT NOT NULL DEFAULT 'SISWA',
    `siswa_uuid` TEXT NULL,
    `mitra_uuid` TEXT NULL,
    `jenis_transaksi_uuid` TEXT NULL,
    `coa_uuid` TEXT NULL,
    `rekening_uuid` TEXT NOT NULL,
    `metode_bayar_uuid` TEXT NOT NULL,
    `tanggal_bayar` TEXT NOT NULL,
    `total_bayar` NUMERIC NOT NULL,
    `uang_diterima` NUMERIC NOT NULL DEFAULT 0,
    `kembalian` NUMERIC NOT NULL DEFAULT 0,
    `nomor_referensi` TEXT NULL,
    `bukti_local_path` TEXT NULL,
    `keterangan` TEXT NULL,
    `status` TEXT NOT NULL DEFAULT 'POSTED',
    `operator_user_id` INTEGER NULL,
    `operator_name` TEXT NOT NULL,
    `device_code` TEXT NULL,
    `sync_status` TEXT NOT NULL DEFAULT 'PENDING',
    `created_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `alokasi_pembayaran` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `pembayaran_uuid` TEXT NOT NULL,
    `tagihan_uuid` TEXT NOT NULL,
    `nominal_alokasi` NUMERIC NOT NULL,
    `created_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `pengeluaran` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `idempotency_key` TEXT NOT NULL UNIQUE,
    `nomor_dokumen` TEXT NOT NULL UNIQUE,
    `tahun_ajaran_uuid` TEXT NULL,
    `coa_uuid` TEXT NOT NULL,
    `jenis_transaksi_uuid` TEXT NULL,
    `mitra_uuid` TEXT NULL,
    `rekening_uuid` TEXT NULL,
    `metode_bayar_uuid` TEXT NULL,
    `tanggal_transaksi` TEXT NOT NULL,
    `uraian` TEXT NOT NULL,
    `nominal` NUMERIC NOT NULL,
    `is_over_budget` INTEGER NOT NULL DEFAULT 0,
    `nomor_referensi` TEXT NULL,
    `lampiran_local_path` TEXT NULL,
    `status` TEXT NOT NULL DEFAULT 'POSTED',
    `operator_user_id` INTEGER NULL,
    `operator_name` TEXT NOT NULL,
    `device_code` TEXT NULL,
    `sync_status` TEXT NOT NULL DEFAULT 'PENDING',
    `created_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `mutasi_internal` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `idempotency_key` TEXT NOT NULL UNIQUE,
    `nomor_mutasi` TEXT NOT NULL UNIQUE,
    `dari_rekening_uuid` TEXT NOT NULL,
    `ke_rekening_uuid` TEXT NOT NULL,
    `tanggal_mutasi` TEXT NOT NULL,
    `nominal` NUMERIC NOT NULL,
    `keterangan` TEXT NULL,
    `status` TEXT NOT NULL DEFAULT 'POSTED',
    `operator_user_id` INTEGER NULL,
    `operator_name` TEXT NOT NULL,
    `device_code` TEXT NULL,
    `sync_status` TEXT NOT NULL DEFAULT 'PENDING',
    `created_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `sync_outbox` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `idempotency_key` TEXT NOT NULL UNIQUE,
    `entity_type` TEXT NOT NULL,
    `entity_uuid` TEXT NOT NULL,
    `payload_json` TEXT NOT NULL,
    `attachment_local_path` TEXT NULL,
    `operator_user_id` INTEGER NULL,
    `operator_name` TEXT NOT NULL,
    `status` TEXT NOT NULL DEFAULT 'PENDING',
    `retry_count` INTEGER NOT NULL DEFAULT 0,
    `last_error` TEXT NULL,
    `created_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    `synced_at` TEXT NULL
);

CREATE TABLE IF NOT EXISTS `format_nomor_dokumen` (
    `id` INTEGER PRIMARY KEY,
    `uuid` TEXT NOT NULL UNIQUE,
    `kode_dokumen` TEXT NOT NULL UNIQUE,
    `prefix` TEXT NOT NULL,
    `pola` TEXT NOT NULL,
    `padding` INTEGER NOT NULL DEFAULT 4,
    `reset_mode` TEXT NOT NULL DEFAULT 'MONTHLY',
    `last_period` TEXT NULL,
    `last_seq` INTEGER NOT NULL DEFAULT 0,
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE TABLE IF NOT EXISTS `termin_angsuran` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `tagihan_uuid` TEXT NOT NULL,
    `termin_ke` INTEGER NOT NULL,
    `tanggal_jatuh_tempo` TEXT NOT NULL,
    `nominal_rencana` NUMERIC NOT NULL,
    `nominal_terbayar` NUMERIC NOT NULL DEFAULT 0,
    `status` TEXT NOT NULL DEFAULT 'UNPAID',
    `updated_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
    UNIQUE (`tagihan_uuid`, `termin_ke`)
);

CREATE TABLE IF NOT EXISTS `tutup_kas_harian` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `uuid` TEXT NOT NULL UNIQUE,
    `idempotency_key` TEXT NOT NULL UNIQUE,
    `rekening_uuid` TEXT NOT NULL,
    `tanggal_tutup` TEXT NOT NULL,
    `saldo_sistem` NUMERIC NOT NULL,
    `saldo_fisik` NUMERIC NOT NULL,
    `selisih` NUMERIC NOT NULL,
    `rincian_pecahan_json` TEXT NULL,
    `catatan` TEXT NULL,
    `operator_user_id` INTEGER NULL,
    `operator_name` TEXT NOT NULL,
    `device_code` TEXT NULL,
    `sync_status` TEXT NOT NULL DEFAULT 'PENDING',
    `created_at` TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE INDEX IF NOT EXISTS `idx_sqlite_outbox_status` ON `sync_outbox` (`status`, `id`);
CREATE INDEX IF NOT EXISTS `idx_sqlite_siswa_nama` ON `siswa` (`nama_lengkap`);
CREATE INDEX IF NOT EXISTS `idx_sqlite_tagihan_siswa` ON `tagihan_siswa` (`siswa_uuid`, `status`);
