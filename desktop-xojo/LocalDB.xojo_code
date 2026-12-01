#tag Module
Protected Module LocalDB
	#tag Property, Flags = &h0
		Public DB As SQLiteDatabase
	#tag EndProperty

	#tag Property, Flags = &h0
		Public IsConnected As Boolean = False
	#tag EndProperty

	#tag Property, Flags = &h0
		Public LastError As String
	#tag EndProperty

	#tag Method, Flags = &h0
		Public Function Connect() As Boolean
		  // Membuka atau membuat database SQLite lokal di %APPDATA%\SIAAP\siaap_local.sqlite
		  If DB <> Nil And IsConnected Then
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

		    IsConnected = True
		    EnsureSchema
		    EnsureDefaultState
		    Return True
		  Catch err As DatabaseException
		    IsConnected = False
		    LastError = "Gagal membuka SQLite lokal: " + err.Message
		    Return False
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub EnsureSchema()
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
		Public Sub EnsureDefaultState()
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
		Public Function GetState(key As String, defaultValue As String = "") As String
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
		Public Sub SetState(key As String, value As String)
		  If Not Connect Then Return
		  Try
		    DB.ExecuteSQL("INSERT INTO sync_state (kunci, nilai, updated_at) VALUES (?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET nilai = excluded.nilai, updated_at = datetime('now', 'localtime')", key, value)
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function GetSetting(key As String, defaultValue As String = "") As String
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
		Public Sub SetSetting(key As String, value As String, keterangan As String = "")
		  If Not Connect Then Return
		  Try
		    DB.ExecuteSQL("INSERT INTO pengaturan (kunci, nilai, keterangan, updated_at) VALUES (?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET nilai = excluded.nilai, keterangan = excluded.keterangan, updated_at = datetime('now', 'localtime')", key, value, keterangan)
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub SaveBranding(brandingDict As Dictionary)
		  // Simpan seluruh branding nama & lembaga dari server ke SQLite lokal (aman terhadap nilai null)
		  If brandingDict = Nil Or Not Connect Then Return

		  SetSetting("singkatan_aplikasi", JsonStr(brandingDict, "short_name", "SIAAP"))
		  SetSetting("nama_aplikasi", JsonStr(brandingDict, "full_name", "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan"))
		  SetSetting("tagline_aplikasi", JsonStr(brandingDict, "tagline", ""))
		  SetSetting("nama_instansi", JsonStr(brandingDict, "instansi", "SD Kreatif Cendekia"))
		  SetSetting("nama_yayasan", JsonStr(brandingDict, "yayasan", ""))
		  SetSetting("alamat_instansi", JsonStr(brandingDict, "alamat", ""))
		  SetSetting("telepon_instansi", JsonStr(brandingDict, "telepon", ""))
		  SetSetting("email_instansi", JsonStr(brandingDict, "email", ""))
		  SetSetting("kota_cetak", JsonStr(brandingDict, "kota_cetak", ""))
		  SetSetting("logo_version_server", JsonStr(brandingDict, "logo_version", "1"))
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub SaveLogoBlob(logoBytes As MemoryBlock, version As String, mimeType As String = "image/png")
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
		Public Function LoadLogoPicture() As Picture
		  // Muat logo biner dari SQLite lokal menggunakan DatabaseColumn.NativeValue (API 2.0)
		  If Not Connect Then Return Nil
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT data_blob FROM local_assets WHERE kunci = 'app_logo' LIMIT 1")
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var v As Variant = rs.Column("data_blob").NativeValue
		      rs.Close
		      If Not v.IsNull Then
		        Var mb As MemoryBlock = v
		        If mb <> Nil And mb.Size > 0 Then
		          Return Picture.FromData(mb)
		        End If
		      End If
		    End If
		  Catch err As RuntimeException
		    LastError = err.Message
		  End Try
		  Return Nil
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function GetCachedLogoVersion() As String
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
		Public Sub SaveOfflineUserCredentials(userDict As Dictionary, plainPassword As String)
		  // Simpan akun & hash lokal salted SHA-256 saat login online berhasil, agar bisa login saat offline/mati lampu
		  If userDict = Nil Or Not Connect Then Return

		  Var uname As String = JsonStr(userDict, "username", "").Lowercase.Trim
		  If uname = "" Then Return

		  Var localHash As String = HashOfflinePassword(uname, plainPassword)

		  Try
		    DB.ExecuteSQL("INSERT INTO users (id, uuid, username, password, nama_lengkap, jabatan, role, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, 1, datetime('now', 'localtime')) ON CONFLICT(username) DO UPDATE SET id = excluded.id, uuid = excluded.uuid, password = excluded.password, nama_lengkap = excluded.nama_lengkap, jabatan = excluded.jabatan, role = excluded.role, is_active = 1, updated_at = datetime('now', 'localtime')", _
		      JsonInt(userDict, "id", 0), _
		      JsonStr(userDict, "uuid", ""), _
		      uname, _
		      localHash, _
		      JsonStr(userDict, "nama_lengkap", uname), _
		      JsonStr(userDict, "jabatan", ""), _
		      JsonStr(userDict, "role", "admin_tu"))
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function VerifyOfflineLogin(username As String, plainPassword As String) As Dictionary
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
		Public Function HashOfflinePassword(username As String, plainPassword As String) As String
		  Var raw As String = username.Lowercase.Trim + ":" + plainPassword + ":SIAAP_OFFLINE_V1"
		  Return EncodeHex(Crypto.SHA256(raw))
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub UpsertPulledMasterData(dataDict As Dictionary)
		  // Simpan seluruh master hasil GET /api/v1/sync/pull ke SQLite lokal dalam 1 transaksi atomik
		  If dataDict = Nil Or Not Connect Then Return

		  Try
		    DB.BeginTransaction

		    // 1. Pengaturan
		    Var rows() As Variant = JsonArray(dataDict, "pengaturan")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO pengaturan (kunci, nilai, keterangan, updated_at) VALUES (?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET nilai = excluded.nilai, keterangan = excluded.keterangan, updated_at = datetime('now', 'localtime')", _
		          JsonStr(r, "kunci", ""), _
		          JsonStr(r, "nilai", ""), _
		          JsonStr(r, "keterangan", ""))
		      End If
		    Next

		    // 2. Users (pertahankan password hash offline lokal yang sudah ada!)
		    rows = JsonArray(dataDict, "users")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO users (id, uuid, username, password, nama_lengkap, nip_niy, jabatan, role, is_default_signatory, is_active, updated_at) VALUES (?, ?, ?, '', ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(username) DO UPDATE SET id = excluded.id, uuid = excluded.uuid, nama_lengkap = excluded.nama_lengkap, nip_niy = excluded.nip_niy, jabatan = excluded.jabatan, role = excluded.role, is_default_signatory = excluded.is_default_signatory, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "username", ""), _
		          JsonStr(r, "nama_lengkap", ""), _
		          JsonStr(r, "nip_niy", ""), _
		          JsonStr(r, "jabatan", ""), _
		          JsonStr(r, "role", "admin_tu"), _
		          JsonBoolToInt(r, "is_default_signatory", 0), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    // 3. Rekening Kas & Bank
		    rows = JsonArray(dataDict, "rekening_kas_bank")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO rekening_kas_bank (id, uuid, kode, nama_akun, jenis, nama_bank, nomor_rekening, atas_nama, saldo_awal, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama_akun = excluded.nama_akun, jenis = excluded.jenis, nama_bank = excluded.nama_bank, nomor_rekening = excluded.nomor_rekening, atas_nama = excluded.atas_nama, saldo_awal = excluded.saldo_awal, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama_akun", ""), _
		          JsonStr(r, "jenis", "TUNAI"), _
		          JsonStr(r, "nama_bank", ""), _
		          JsonStr(r, "nomor_rekening", ""), _
		          JsonStr(r, "atas_nama", ""), _
		          JsonCurr(r, "saldo_awal", 0), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    // 4. Jenis Transaksi Dinamis
		    rows = JsonArray(dataDict, "jenis_transaksi")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO jenis_transaksi (id, uuid, kode, nama, arah, coa_id, sifat_penagihan, trigger_otomatis, nominal_default, max_termin_angsuran, jatuh_tempo_hari, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama = excluded.nama, arah = excluded.arah, coa_id = excluded.coa_id, sifat_penagihan = excluded.sifat_penagihan, trigger_otomatis = excluded.trigger_otomatis, nominal_default = excluded.nominal_default, max_termin_angsuran = excluded.max_termin_angsuran, jatuh_tempo_hari = excluded.jatuh_tempo_hari, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama", ""), _
		          JsonStr(r, "arah", "PEMASUKAN_SISWA"), _
		          JsonNullableInt(r, "coa_id"), _
		          JsonStr(r, "sifat_penagihan", "INSIDENTAL"), _
		          JsonStr(r, "trigger_otomatis", "MANUAL"), _
		          JsonCurr(r, "nominal_default", 0), _
		          JsonInt(r, "max_termin_angsuran", 1), _
		          JsonNullableInt(r, "jatuh_tempo_hari"), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    // 5. Tahun Ajaran
		    rows = JsonArray(dataDict, "tahun_ajaran")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO tahun_ajaran (id, uuid, kode, nama, tanggal_mulai, tanggal_selesai, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama = excluded.nama, tanggal_mulai = excluded.tanggal_mulai, tanggal_selesai = excluded.tanggal_selesai, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama", ""), _
		          JsonStr(r, "tanggal_mulai", ""), _
		          JsonStr(r, "tanggal_selesai", ""), _
		          JsonBoolToInt(r, "is_active", 0))
		      End If
		    Next

		    // 6. Format Nomor Dokumen
		    rows = JsonArray(dataDict, "format_nomor_dokumen")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO format_nomor_dokumen (id, uuid, kode_dokumen, prefix, pola, padding, reset_mode, last_period, last_seq, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET prefix = excluded.prefix, pola = excluded.pola, padding = excluded.padding, reset_mode = excluded.reset_mode, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode_dokumen", ""), _
		          JsonStr(r, "prefix", ""), _
		          JsonStr(r, "pola", ""), _
		          JsonInt(r, "padding", 4), _
		          JsonStr(r, "reset_mode", "MONTHLY"), _
		          JsonStr(r, "last_period", ""), _
		          JsonInt(r, "last_seq", 0))
		      End If
		    Next

		    DB.CommitTransaction
		    SetState("last_master_sync_at", DateTime.Now.SQLDateTime)
		  Catch err As DatabaseException
		    DB.RollbackTransaction
		    LastError = "Gagal menyimpan master ke SQLite: " + err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonStr(d As Dictionary, key As String, defaultValue As String = "") As String
		  If d = Nil Or Not d.HasKey(key) Then Return defaultValue
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return defaultValue
		  Return v.StringValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonInt(d As Dictionary, key As String, defaultValue As Integer = 0) As Integer
		  If d = Nil Or Not d.HasKey(key) Then Return defaultValue
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return defaultValue
		  Return v.IntegerValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonCurr(d As Dictionary, key As String, defaultValue As Currency = 0) As Currency
		  If d = Nil Or Not d.HasKey(key) Then Return defaultValue
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return defaultValue
		  Return v.CurrencyValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonBool(d As Dictionary, key As String, defaultValue As Boolean = False) As Boolean
		  If d = Nil Or Not d.HasKey(key) Then Return defaultValue
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return defaultValue
		  Return v.BooleanValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonBoolToInt(d As Dictionary, key As String, defaultValue As Integer = 0) As Integer
		  If d = Nil Or Not d.HasKey(key) Then Return defaultValue
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return defaultValue
		  If v.Type = Variant.TypeBoolean Then
		    If v.BooleanValue Then Return 1 Else Return 0
		  End If
		  Return v.IntegerValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonNullableInt(d As Dictionary, key As String) As Variant
		  If d = Nil Or Not d.HasKey(key) Then Return Nil
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return Nil
		  Return v.IntegerValue
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function JsonArray(d As Dictionary, key As String) As Variant()
		  Var empty() As Variant
		  If d = Nil Or Not d.HasKey(key) Then Return empty
		  Var v As Variant = d.Value(key)
		  If v.IsNull Or Not v.IsArray Then Return empty
		  Var arr() As Variant = v
		  Return arr
		End Function
	#tag EndMethod
End Module
#tag EndModule
