#tag Module
Protected Module LocalDB
	#tag Method, Flags = &h0
		Function Connect() As Boolean
		  // Membuka atau membuat database SQLite lokal di %APPDATA%\SIAAP\siaap_local.sqlite
		  If DB <> Nil And DB.IsConnected Then
		    Return True
		  End If

		  Var appDir As FolderItem = SpecialFolder.ApplicationData.Child("SIAAP")
		  If Not appDir.Exists Then
		    appDir.CreateFolder
		  End If

		  Var dbFile As FolderItem = appDir.Child("siaap_local.sqlite")
		  DB = New SQLiteDatabase
		  DB.DatabaseFile = dbFile

		  Try
		    If Not dbFile.Exists Then
		      DB.CreateDatabase
		    Else
		      DB.Connect
		    End If

		    // Pragma wajib ketahanan mati lampu (WAL + FULL + Foreign Keys)
		    DB.ExecuteSQL("PRAGMA journal_mode = WAL;")
		    DB.ExecuteSQL("PRAGMA synchronous = FULL;")
		    DB.ExecuteSQL("PRAGMA foreign_keys = ON;")

		    EnsureSchema
		    EnsureDefaultState
		    Return True
		  Catch err As DatabaseException
		    LastError = "Gagal membuka SQLite lokal: " + err.Message
		    Return False
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub EnsureSchema()
		  // Membuat tabel inti offline-first (branding, logo BLOB, user, master, sync_outbox)
		  Var stmts() As String

		  stmts.Add("CREATE TABLE IF NOT EXISTS sync_state (kunci TEXT PRIMARY KEY, nilai TEXT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS local_assets (kunci TEXT PRIMARY KEY, version TEXT NOT NULL DEFAULT '1', mime_type TEXT NULL, data_blob BLOB NOT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS pengaturan (kunci TEXT PRIMARY KEY, nilai TEXT NULL, keterangan TEXT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, username TEXT NOT NULL UNIQUE, password TEXT NOT NULL DEFAULT '', pin_hash TEXT NULL, nama_lengkap TEXT NOT NULL, nip_niy TEXT NULL, jabatan TEXT NULL, role TEXT NOT NULL DEFAULT 'admin_tu', is_default_signatory INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS tahun_ajaran (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama TEXT NOT NULL, tanggal_mulai TEXT NOT NULL, tanggal_selesai TEXT NOT NULL, is_active INTEGER NOT NULL DEFAULT 0, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS periode_akuntansi (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, tahun_ajaran_id INTEGER NULL, tahun INTEGER NOT NULL, bulan INTEGER NOT NULL, nama_periode TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'OPEN', updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS coa_accounts (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, parent_id INTEGER NULL, kode_akun TEXT NOT NULL UNIQUE, nama_akun TEXT NOT NULL, tipe TEXT NOT NULL, level INTEGER NOT NULL DEFAULT 1, is_header INTEGER NOT NULL DEFAULT 0, urutan INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS jenis_transaksi (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama TEXT NOT NULL, arah TEXT NOT NULL, coa_id INTEGER NULL, sifat_penagihan TEXT NOT NULL DEFAULT 'INSIDENTAL', trigger_otomatis TEXT NOT NULL DEFAULT 'MANUAL', nominal_default NUMERIC NOT NULL DEFAULT 0, max_termin_angsuran INTEGER NOT NULL DEFAULT 1, jatuh_tempo_hari INTEGER NULL, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS rekening_kas_bank (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_akun TEXT NOT NULL, jenis TEXT NOT NULL DEFAULT 'TUNAI', nama_bank TEXT NULL, nomor_rekening TEXT NULL, atas_nama TEXT NULL, saldo_awal NUMERIC NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS metode_pembayaran (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_metode TEXT NOT NULL, rekening_default_id INTEGER NULL, wajib_referensi INTEGER NOT NULL DEFAULT 0, wajib_bukti_foto INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS format_nomor_dokumen (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode_dokumen TEXT NOT NULL UNIQUE, prefix TEXT NOT NULL, pola TEXT NOT NULL, padding INTEGER NOT NULL DEFAULT 4, reset_mode TEXT NOT NULL DEFAULT 'MONTHLY', last_period TEXT NULL, last_seq INTEGER NOT NULL DEFAULT 0, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS kelas (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_kelas TEXT NOT NULL, tingkat INTEGER NOT NULL, wali_kelas TEXT NULL, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS kategori_siswa (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_kategori TEXT NOT NULL, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS asal_sekolah (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, nama_sekolah TEXT NOT NULL UNIQUE, is_internal_yayasan INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS printer_profiles (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, nama_profil TEXT NOT NULL, jalur_koneksi TEXT NOT NULL DEFAULT 'USB_RAW', target_port_nama TEXT NULL, baud_rate INTEGER NOT NULL DEFAULT 9600, lebar_kertas TEXT NOT NULL DEFAULT '58MM', char_per_line INTEGER NOT NULL DEFAULT 32, auto_cut INTEGER NOT NULL DEFAULT 1, open_cash_drawer INTEGER NOT NULL DEFAULT 0, feed_lines INTEGER NOT NULL DEFAULT 3, cetak_qr INTEGER NOT NULL DEFAULT 0, default_copy INTEGER NOT NULL DEFAULT 1, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS receipt_templates (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_template TEXT NOT NULL, header_lines TEXT NULL, footer_lines TEXT NULL, tampilkan_logo INTEGER NOT NULL DEFAULT 1, tampilkan_petugas INTEGER NOT NULL DEFAULT 1, is_default INTEGER NOT NULL DEFAULT 0, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS sync_outbox (id INTEGER PRIMARY KEY AUTOINCREMENT, idempotency_key TEXT NOT NULL UNIQUE, entity_type TEXT NOT NULL, entity_uuid TEXT NOT NULL, payload_json TEXT NOT NULL, attachment_local_path TEXT NULL, operator_user_id INTEGER NULL, operator_name TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'PENDING', retry_count INTEGER NOT NULL DEFAULT 0, last_error TEXT NULL, created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')), synced_at TEXT NULL);")
		  stmts.Add("CREATE INDEX IF NOT EXISTS idx_sqlite_outbox_status ON sync_outbox (status, id);")

		  For Each sql As String In stmts
		    DB.ExecuteSQL(sql)
		  Next
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub EnsureDefaultState()
		  // Default rilis LAN sekolah (tanpa hardcode IP remote developer)
		  If GetState("server_url", "") = "" Then
		    SetState("server_url", "http://192.168.1.254/siaap")
		  End If
		  If GetState("device_code", "") = "" Then
		    SetState("device_code", "TU-PC1")
		  End If
		  If GetSetting("singkatan_aplikasi", "") = "" Then
		    SetSetting("singkatan_aplikasi", "SIAAP", "Default lokal sebelum sinkron")
		    SetSetting("nama_aplikasi", "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan", "Default lokal")
		    SetSetting("nama_instansi", "SD Kreatif Cendekia", "Default lokal")
		    SetSetting("logo_version", "0", "Belum diunduh")
		  End If
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Function GetState(key As String, defaultValue As String = "") As String
		  If Not Connect Then Return defaultValue
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT nilai FROM sync_state WHERE kunci = ? LIMIT 1", key)
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var v As String = rs.Column("nilai").StringValue
		      rs.Close
		      If v <> "" Then Return v
		    End If
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		  Return defaultValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SetState(key As String, value As String)
		  If Not Connect Then Return
		  Try
		    DB.ExecuteSQL("INSERT INTO sync_state (kunci, nilai, updated_at) VALUES (?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET nilai = excluded.nilai, updated_at = datetime('now', 'localtime')", key, value)
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Function GetSetting(key As String, defaultValue As String = "") As String
		  If Not Connect Then Return defaultValue
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT nilai FROM pengaturan WHERE kunci = ? LIMIT 1", key)
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var v As String = rs.Column("nilai").StringValue
		      rs.Close
		      If v <> "" Then Return v
		    End If
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		  Return defaultValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SetSetting(key As String, value As String, keterangan As String = "")
		  If Not Connect Then Return
		  Try
		    DB.ExecuteSQL("INSERT INTO pengaturan (kunci, nilai, keterangan, updated_at) VALUES (?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET nilai = excluded.nilai, keterangan = excluded.keterangan, updated_at = datetime('now', 'localtime')", key, value, keterangan)
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SaveBranding(brandingDict As Dictionary)
		  // Simpan seluruh branding nama & lembaga dari server ke SQLite lokal
		  If brandingDict = Nil Or Not Connect Then Return

		  If brandingDict.HasKey("short_name") Then SetSetting("singkatan_aplikasi", brandingDict.Value("short_name").StringValue)
		  If brandingDict.HasKey("full_name") Then SetSetting("nama_aplikasi", brandingDict.Value("full_name").StringValue)
		  If brandingDict.HasKey("tagline") Then SetSetting("tagline_aplikasi", brandingDict.Value("tagline").StringValue)
		  If brandingDict.HasKey("instansi") Then SetSetting("nama_instansi", brandingDict.Value("instansi").StringValue)
		  If brandingDict.HasKey("yayasan") Then SetSetting("nama_yayasan", brandingDict.Value("yayasan").StringValue)
		  If brandingDict.HasKey("alamat") Then SetSetting("alamat_instansi", brandingDict.Value("alamat").StringValue)
		  If brandingDict.HasKey("telepon") Then SetSetting("telepon_instansi", brandingDict.Value("telepon").StringValue)
		  If brandingDict.HasKey("email") Then SetSetting("email_instansi", brandingDict.Value("email").StringValue)
		  If brandingDict.HasKey("kota_cetak") Then SetSetting("kota_cetak", brandingDict.Value("kota_cetak").StringValue)
		  If brandingDict.HasKey("logo_version") Then SetSetting("logo_version_server", brandingDict.Value("logo_version").StringValue)
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SaveLogoBlob(logoBytes As MemoryBlock, version As String, mimeType As String = "image/png")
		  // Simpan file biner logo langsung ke SQLite (tabel local_assets) agar 100% tersedia saat offline
		  If logoBytes = Nil Or logoBytes.Size = 0 Or Not Connect Then Return
		  Try
		    DB.ExecuteSQL("INSERT INTO local_assets (kunci, version, mime_type, data_blob, updated_at) VALUES ('app_logo', ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET version = excluded.version, mime_type = excluded.mime_type, data_blob = excluded.data_blob, updated_at = datetime('now', 'localtime')", version, mimeType, logoBytes)
		    SetSetting("logo_version", version, "Versi logo tersimpan lokal di SQLite")
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Function LoadLogoPicture() As Picture
		  // Muat logo dari SQLite lokal (tanpa perlu koneksi ke server)
		  If Not Connect Then Return Nil
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT data_blob FROM local_assets WHERE kunci = 'app_logo' LIMIT 1")
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var mb As MemoryBlock = rs.Column("data_blob").BlobValue
		      rs.Close
		      If mb <> Nil And mb.Size > 0 Then
		        Return Picture.FromData(mb)
		      End If
		    End If
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		  Return Nil
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Function GetCachedLogoVersion() As String
		  If Not Connect Then Return "0"
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT version FROM local_assets WHERE kunci = 'app_logo' LIMIT 1")
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var v As String = rs.Column("version").StringValue
		      rs.Close
		      Return v
		    End If
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		  Return "0"
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SaveOfflineUserCredentials(userDict As Dictionary, plainPassword As String)
		  // Simpan akun & hash lokal salted SHA-256 saat login online berhasil, agar bisa login saat offline/mati lampu
		  If userDict = Nil Or Not Connect Then Return

		  Var uname As String = userDict.Lookup("username", "").StringValue.Lowercase.Trim
		  If uname = "" Then Return

		  Var localHash As String = HashOfflinePassword(uname, plainPassword)

		  Try
		    DB.ExecuteSQL("INSERT INTO users (id, uuid, username, password, nama_lengkap, jabatan, role, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, 1, datetime('now', 'localtime')) ON CONFLICT(username) DO UPDATE SET id = excluded.id, uuid = excluded.uuid, password = excluded.password, nama_lengkap = excluded.nama_lengkap, jabatan = excluded.jabatan, role = excluded.role, is_active = 1, updated_at = datetime('now', 'localtime')", _
		      userDict.Lookup("id", 0).IntegerValue, _
		      userDict.Lookup("uuid", "").StringValue, _
		      uname, _
		      localHash, _
		      userDict.Lookup("nama_lengkap", uname).StringValue, _
		      userDict.Lookup("jabatan", "").StringValue, _
		      userDict.Lookup("role", "admin_tu").StringValue)
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Function VerifyOfflineLogin(username As String, plainPassword As String) As Dictionary
		  // Verifikasi login offline terhadap cache SQLite lokal saat server/listrik padam
		  If Not Connect Then Return Nil
		  Var uname As String = username.Lowercase.Trim
		  Var expectedHash As String = HashOfflinePassword(uname, plainPassword)

		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT id, uuid, username, password, nama_lengkap, jabatan, role FROM users WHERE username = ? AND is_active = 1 LIMIT 1", uname)
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var storedHash As String = rs.Column("password").StringValue
		      If storedHash <> "" And storedHash = expectedHash Then
		        Var d As New Dictionary
		        d.Value("id") = rs.Column("id").IntegerValue
		        d.Value("uuid") = rs.Column("uuid").StringValue
		        d.Value("username") = rs.Column("username").StringValue
		        d.Value("nama_lengkap") = rs.Column("nama_lengkap").StringValue
		        d.Value("jabatan") = rs.Column("jabatan").StringValue
		        d.Value("role") = rs.Column("role").StringValue
		        rs.Close
		        Return d
		      End If
		      rs.Close
		    End If
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		  Return Nil
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Function HashOfflinePassword(username As String, plainPassword As String) As String
		  Var raw As String = username.Lowercase.Trim + ":" + plainPassword + ":SIAAP_OFFLINE_V1"
		  Return EncodeHex(Crypto.SHA256(raw))
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub UpsertPulledMasterData(dataDict As Dictionary)
		  // Simpan seluruh master hasil GET /api/v1/sync/pull ke SQLite lokal dalam 1 transaksi atomik
		  If dataDict = Nil Or Not Connect Then Return

		  Try
		    DB.BeginTransaction

		    // 1. Pengaturan
		    If dataDict.HasKey("pengaturan") Then
		      Var rows() As Variant = dataDict.Value("pengaturan")
		      For Each rowVar As Variant In rows
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO pengaturan (kunci, nilai, keterangan, updated_at) VALUES (?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET nilai = excluded.nilai, keterangan = excluded.keterangan, updated_at = datetime('now', 'localtime')", _
		          r.Lookup("kunci", "").StringValue, _
		          r.Lookup("nilai", "").StringValue, _
		          r.Lookup("keterangan", "").StringValue)
		      Next
		    End If

		    // 2. Users (pertahankan password hash offline lokal yang sudah ada!)
		    If dataDict.HasKey("users") Then
		      Var rows() As Variant = dataDict.Value("users")
		      For Each rowVar As Variant In rows
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO users (id, uuid, username, password, nama_lengkap, nip_niy, jabatan, role, is_default_signatory, is_active, updated_at) VALUES (?, ?, ?, '', ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(username) DO UPDATE SET id = excluded.id, uuid = excluded.uuid, nama_lengkap = excluded.nama_lengkap, nip_niy = excluded.nip_niy, jabatan = excluded.jabatan, role = excluded.role, is_default_signatory = excluded.is_default_signatory, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          r.Lookup("id", 0).IntegerValue, _
		          r.Lookup("uuid", "").StringValue, _
		          r.Lookup("username", "").StringValue, _
		          r.Lookup("nama_lengkap", "").StringValue, _
		          r.Lookup("nip_niy", "").StringValue, _
		          r.Lookup("jabatan", "").StringValue, _
		          r.Lookup("role", "admin_tu").StringValue, _
		          r.Lookup("is_default_signatory", 0).IntegerValue, _
		          r.Lookup("is_active", 1).IntegerValue)
		      Next
		    End If

		    // 3. Rekening Kas & Bank
		    If dataDict.HasKey("rekening_kas_bank") Then
		      Var rows() As Variant = dataDict.Value("rekening_kas_bank")
		      For Each rowVar As Variant In rows
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO rekening_kas_bank (id, uuid, kode, nama_akun, jenis, nama_bank, nomor_rekening, atas_nama, saldo_awal, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama_akun = excluded.nama_akun, jenis = excluded.jenis, nama_bank = excluded.nama_bank, nomor_rekening = excluded.nomor_rekening, atas_nama = excluded.atas_nama, saldo_awal = excluded.saldo_awal, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          r.Lookup("id", 0).IntegerValue, _
		          r.Lookup("uuid", "").StringValue, _
		          r.Lookup("kode", "").StringValue, _
		          r.Lookup("nama_akun", "").StringValue, _
		          r.Lookup("jenis", "TUNAI").StringValue, _
		          r.Lookup("nama_bank", "").StringValue, _
		          r.Lookup("nomor_rekening", "").StringValue, _
		          r.Lookup("atas_nama", "").StringValue, _
		          r.Lookup("saldo_awal", 0).CurrencyValue, _
		          r.Lookup("is_active", 1).IntegerValue)
		      Next
		    End If

		    // 4. Jenis Transaksi Dinamis
		    If dataDict.HasKey("jenis_transaksi") Then
		      Var rows() As Variant = dataDict.Value("jenis_transaksi")
		      For Each rowVar As Variant In rows
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO jenis_transaksi (id, uuid, kode, nama, arah, coa_id, sifat_penagihan, trigger_otomatis, nominal_default, max_termin_angsuran, jatuh_tempo_hari, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama = excluded.nama, arah = excluded.arah, coa_id = excluded.coa_id, sifat_penagihan = excluded.sifat_penagihan, trigger_otomatis = excluded.trigger_otomatis, nominal_default = excluded.nominal_default, max_termin_angsuran = excluded.max_termin_angsuran, jatuh_tempo_hari = excluded.jatuh_tempo_hari, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          r.Lookup("id", 0).IntegerValue, _
		          r.Lookup("uuid", "").StringValue, _
		          r.Lookup("kode", "").StringValue, _
		          r.Lookup("nama", "").StringValue, _
		          r.Lookup("arah", "PEMASUKAN_SISWA").StringValue, _
		          r.Lookup("coa_id", Nil), _
		          r.Lookup("sifat_penagihan", "INSIDENTAL").StringValue, _
		          r.Lookup("trigger_otomatis", "MANUAL").StringValue, _
		          r.Lookup("nominal_default", 0).CurrencyValue, _
		          r.Lookup("max_termin_angsuran", 1).IntegerValue, _
		          r.Lookup("jatuh_tempo_hari", Nil), _
		          r.Lookup("is_active", 1).IntegerValue)
		      Next
		    End If

		    // 5. Tahun Ajaran
		    If dataDict.HasKey("tahun_ajaran") Then
		      Var rows() As Variant = dataDict.Value("tahun_ajaran")
		      For Each rowVar As Variant In rows
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO tahun_ajaran (id, uuid, kode, nama, tanggal_mulai, tanggal_selesai, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama = excluded.nama, tanggal_mulai = excluded.tanggal_mulai, tanggal_selesai = excluded.tanggal_selesai, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          r.Lookup("id", 0).IntegerValue, _
		          r.Lookup("uuid", "").StringValue, _
		          r.Lookup("kode", "").StringValue, _
		          r.Lookup("nama", "").StringValue, _
		          r.Lookup("tanggal_mulai", "").StringValue, _
		          r.Lookup("tanggal_selesai", "").StringValue, _
		          r.Lookup("is_active", 0).IntegerValue)
		      Next
		    End If

		    // 6. Format Nomor Dokumen
		    If dataDict.HasKey("format_nomor_dokumen") Then
		      Var rows() As Variant = dataDict.Value("format_nomor_dokumen")
		      For Each rowVar As Variant In rows
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO format_nomor_dokumen (id, uuid, kode_dokumen, prefix, pola, padding, reset_mode, last_period, last_seq, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET prefix = excluded.prefix, pola = excluded.pola, padding = excluded.padding, reset_mode = excluded.reset_mode, updated_at = datetime('now', 'localtime')", _
		          r.Lookup("id", 0).IntegerValue, _
		          r.Lookup("uuid", "").StringValue, _
		          r.Lookup("kode_dokumen", "").StringValue, _
		          r.Lookup("prefix", "").StringValue, _
		          r.Lookup("pola", "").StringValue, _
		          r.Lookup("padding", 4).IntegerValue, _
		          r.Lookup("reset_mode", "MONTHLY").StringValue, _
		          r.Lookup("last_period", "").StringValue, _
		          r.Lookup("last_seq", 0).IntegerValue)
		      Next
		    End If

		    DB.CommitTransaction
		    SetState("last_master_sync_at", DateTime.Now.SQLDateTime)
		  Catch err As DatabaseException
		    DB.RollbackTransaction
		    LastError = "Gagal menyimpan master ke SQLite: " + err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Property, Flags = &h0
		DB As SQLiteDatabase
	#tag EndProperty

	#tag Property, Flags = &h0
		LastError As String
	#tag EndProperty
End Module
#tag EndModule
