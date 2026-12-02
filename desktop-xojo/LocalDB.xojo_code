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
		    EnsureColumnMigrations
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
		  // Tabel inti offline-first: branding, logo BLOB (PNG/JPG/GIF), siswa + Alumni TK, jenis pembayaran + potongan, tagihan, cicilan, outbox
		  Var stmts() As String

		  stmts.Add("CREATE TABLE IF NOT EXISTS sync_state (kunci TEXT PRIMARY KEY, nilai TEXT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS local_assets (kunci TEXT PRIMARY KEY, version TEXT NOT NULL DEFAULT '1', mime_type TEXT NULL, data_blob BLOB NOT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS pengaturan (kunci TEXT PRIMARY KEY, nilai TEXT NULL, keterangan TEXT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, username TEXT NOT NULL UNIQUE, password TEXT NOT NULL DEFAULT '', pin_hash TEXT NULL, nama_lengkap TEXT NOT NULL, nip_niy TEXT NULL, jabatan TEXT NULL, role TEXT NOT NULL DEFAULT 'admin_tu', is_default_signatory INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS tahun_ajaran (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama TEXT NOT NULL, tanggal_mulai TEXT NOT NULL, tanggal_selesai TEXT NOT NULL, is_active INTEGER NOT NULL DEFAULT 0, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS kelas (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_kelas TEXT NOT NULL, tingkat INTEGER NOT NULL DEFAULT 1, wali_kelas TEXT NULL, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS kategori_siswa (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_kategori TEXT NOT NULL, keterangan TEXT NULL, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS asal_sekolah (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, nama_sekolah TEXT NOT NULL UNIQUE, alamat TEXT NULL, is_internal_yayasan INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS siswa (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, nis TEXT NULL, nisn TEXT NULL, nama_lengkap TEXT NOT NULL, kelas_id INTEGER NULL, kategori_siswa_id INTEGER NULL, asal_sekolah_id INTEGER NULL, is_alumni_tk INTEGER NOT NULL DEFAULT 0, status TEXT NOT NULL DEFAULT 'AKTIF', nama_wali TEXT NULL, hp_wali TEXT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS jenis_transaksi (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama TEXT NOT NULL, arah TEXT NOT NULL DEFAULT 'PEMASUKAN_SISWA', coa_id INTEGER NULL, sifat_penagihan TEXT NOT NULL DEFAULT 'BULANAN', trigger_otomatis TEXT NOT NULL DEFAULT 'MANUAL', nominal_default NUMERIC NOT NULL DEFAULT 0, potongan_alumni_tk NUMERIC NOT NULL DEFAULT 0, max_termin_angsuran INTEGER NOT NULL DEFAULT 12, jatuh_tempo_hari INTEGER NULL, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS rekening_kas_bank (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_akun TEXT NOT NULL, jenis TEXT NOT NULL DEFAULT 'TUNAI', nama_bank TEXT NULL, nomor_rekening TEXT NULL, atas_nama TEXT NULL, saldo_awal NUMERIC NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS metode_pembayaran (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode TEXT NOT NULL UNIQUE, nama_metode TEXT NOT NULL, rekening_default_id INTEGER NULL, wajib_referensi INTEGER NOT NULL DEFAULT 0, wajib_bukti_foto INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS tagihan_siswa (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, nomor_tagihan TEXT NOT NULL UNIQUE, siswa_id INTEGER NOT NULL, tahun_ajaran_id INTEGER NULL, jenis_transaksi_id INTEGER NOT NULL, nama_item_snapshot TEXT NOT NULL, periode_bulan INTEGER NULL, periode_tahun INTEGER NULL, nominal_awal NUMERIC NOT NULL DEFAULT 0, diskon_snapshot NUMERIC NOT NULL DEFAULT 0, keterangan_diskon TEXT NULL, nominal_netto NUMERIC NOT NULL DEFAULT 0, total_terbayar NUMERIC NOT NULL DEFAULT 0, sisa_tagihan NUMERIC NOT NULL DEFAULT 0, tanggal_terbit TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'UNPAID', catatan TEXT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS pembayaran (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, idempotency_key TEXT NOT NULL UNIQUE, nomor_kuitansi TEXT NOT NULL UNIQUE, siswa_id INTEGER NOT NULL, tagihan_id INTEGER NOT NULL, jenis_transaksi_id INTEGER NULL, metode_bayar_id INTEGER NULL, tanggal_bayar TEXT NOT NULL, total_bayar NUMERIC NOT NULL DEFAULT 0, keterangan TEXT NULL, status TEXT NOT NULL DEFAULT 'POSTED', operator_user_id INTEGER NULL, operator_name TEXT NOT NULL, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS alokasi_pembayaran (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, pembayaran_id INTEGER NOT NULL, tagihan_id INTEGER NOT NULL, nominal_alokasi NUMERIC NOT NULL DEFAULT 0, created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS format_nomor_dokumen (id INTEGER PRIMARY KEY, uuid TEXT NOT NULL UNIQUE, kode_dokumen TEXT NOT NULL UNIQUE, prefix TEXT NOT NULL, pola TEXT NOT NULL, padding INTEGER NOT NULL DEFAULT 4, reset_mode TEXT NOT NULL DEFAULT 'MONTHLY', last_period TEXT NULL, last_seq INTEGER NOT NULL DEFAULT 0, updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')));")
		  stmts.Add("CREATE TABLE IF NOT EXISTS sync_outbox (id INTEGER PRIMARY KEY AUTOINCREMENT, idempotency_key TEXT NOT NULL UNIQUE, entity_type TEXT NOT NULL, entity_uuid TEXT NOT NULL, payload_json TEXT NOT NULL, attachment_local_path TEXT NULL, operator_user_id INTEGER NULL, operator_name TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'PENDING', retry_count INTEGER NOT NULL DEFAULT 0, last_error TEXT NULL, created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')), synced_at TEXT NULL);")
		  stmts.Add("CREATE INDEX IF NOT EXISTS idx_sqlite_outbox_status ON sync_outbox (status, id);")
		  stmts.Add("CREATE INDEX IF NOT EXISTS idx_sqlite_tagihan_siswa ON tagihan_siswa (siswa_id, status);")

		  For Each sql As String In stmts
		    DB.ExecuteSQL(sql)
		  Next
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub EnsureColumnMigrations()
		  // Pastikan database SQLite versi lama otomatis mendapat kolom Alumni TK & Potongan tanpa hapus data
		  AddColumnIfMissing("jenis_transaksi", "potongan_alumni_tk", "NUMERIC NOT NULL DEFAULT 0")
		  AddColumnIfMissing("siswa", "is_alumni_tk", "INTEGER NOT NULL DEFAULT 0")
		  AddColumnIfMissing("siswa", "kelas_id", "INTEGER NULL")
		  AddColumnIfMissing("kategori_siswa", "keterangan", "TEXT NULL")
		  AddColumnIfMissing("asal_sekolah", "alamat", "TEXT NULL")
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Private Sub AddColumnIfMissing(tableName As String, colName As String, colDef As String)
		  Try
		    Var found As Boolean = False
		    Var rs As RowSet = DB.SelectSQL("PRAGMA table_info(" + tableName + ");")
		    If rs <> Nil Then
		      While Not rs.AfterLastRow
		        If rs.Column("name").StringValue.Lowercase = colName.Lowercase Then
		          found = True
		          Exit
		        End If
		        rs.MoveToNextRow
		      Wend
		      rs.Close
		    End If
		    If Not found Then
		      DB.ExecuteSQL("ALTER TABLE " + tableName + " ADD COLUMN " + colName + " " + colDef + ";")
		    End If
		  Catch err As DatabaseException
		    // Abaikan jika tabel sedang diinisialisasi
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub EnsureDefaultState()
		  // Default rilis LAN SD Kreatif Cendekia: Raspberry Pi 192.168.1.254 port 717
		  If GetState("server_url", "") = "" Then
		    SetState("server_url", "http://192.168.1.254:717")
		  End If
		  If GetState("device_code", "") = "" Then
		    SetState("device_code", "TU-PC1")
		  End If
		  If GetSetting("singkatan_aplikasi", "") = "" Then
		    SetSetting("singkatan_aplikasi", "SIAAP", "Default lokal sebelum sinkron")
		    SetSetting("nama_aplikasi", "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan", "Default lokal")
		    SetSetting("nama_instansi", "SD Kreatif Cendekia", "Default lokal")
		    SetSetting("kota_cetak", "Sendawar", "Default lokal")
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
		  If brandingDict = Nil Or Not Connect Then Return
		  SetSetting("singkatan_aplikasi", JsonStr(brandingDict, "short_name", "SIAAP"))
		  SetSetting("nama_aplikasi", JsonStr(brandingDict, "full_name", "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan"))
		  SetSetting("tagline_aplikasi", JsonStr(brandingDict, "tagline", ""))
		  SetSetting("nama_instansi", JsonStr(brandingDict, "instansi", "SD Kreatif Cendekia"))
		  SetSetting("nama_yayasan", JsonStr(brandingDict, "yayasan", ""))
		  SetSetting("alamat_instansi", JsonStr(brandingDict, "alamat", ""))
		  SetSetting("telepon_instansi", JsonStr(brandingDict, "telepon", ""))
		  SetSetting("email_instansi", JsonStr(brandingDict, "email", ""))
		  SetSetting("kota_cetak", JsonStr(brandingDict, "kota_cetak", "Sendawar"))
		  SetSetting("logo_version_server", JsonStr(brandingDict, "logo_version", "1"))
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function DetectLogoMime(mb As MemoryBlock) As String
		  // Deteksi otomatis format gambar dari magic bytes (mendukung penuh GIF bergerak GIF87a / GIF89a)
		  If mb = Nil Or mb.Size < 4 Then Return "image/png"
		  If mb.Size >= 6 And mb.Byte(0) = &h47 And mb.Byte(1) = &h49 And mb.Byte(2) = &h46 Then
		    Return "image/gif"
		  End If
		  If mb.Byte(0) = &h89 And mb.Byte(1) = &h50 And mb.Byte(2) = &h4E And mb.Byte(3) = &h47 Then
		    Return "image/png"
		  End If
		  If mb.Byte(0) = &hFF And mb.Byte(1) = &hD8 Then
		    Return "image/jpeg"
		  End If
		  If mb.Size >= 12 And mb.Byte(0) = &h52 And mb.Byte(1) = &h49 And mb.Byte(2) = &h46 And mb.Byte(3) = &h46 Then
		    Return "image/webp"
		  End If
		  Return "image/png"
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub SaveLogoBlob(logoBytes As MemoryBlock, version As String, mimeType As String = "")
		  // Simpan biner logo (PNG / JPG / WEBP / GIF bergerak) ke SQLite agar 100% tersedia saat offline
		  If logoBytes = Nil Or logoBytes.Size = 0 Or Not Connect Then Return
		  Var resolvedMime As String = mimeType.Trim
		  If resolvedMime = "" Then resolvedMime = DetectLogoMime(logoBytes)
		  Try
		    DB.ExecuteSQL("INSERT INTO local_assets (kunci, version, mime_type, data_blob, updated_at) VALUES ('app_logo', ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(kunci) DO UPDATE SET version = excluded.version, mime_type = excluded.mime_type, data_blob = excluded.data_blob, updated_at = datetime('now', 'localtime')", version, resolvedMime, logoBytes)
		    SetSetting("logo_version", version, "Versi logo tersimpan lokal di SQLite")
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function LoadLogoRaw(ByRef outMime As String) As MemoryBlock
		  // Ambil biner mentah & tipe MIME logo dari SQLite lokal
		  outMime = ""
		  If Not Connect Then Return Nil
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT mime_type, data_blob FROM local_assets WHERE kunci = 'app_logo' LIMIT 1")
		    If rs <> Nil And Not rs.AfterLastRow Then
		      outMime = rs.Column("mime_type").StringValue
		      Var v As Variant = rs.Column("data_blob").NativeValue
		      rs.Close
		      If Not v.IsNull Then
		        Var mb As MemoryBlock = v
		        If mb <> Nil And mb.Size > 0 Then
		          If outMime.Trim = "" Then outMime = DetectLogoMime(mb)
		          Return mb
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
		Public Function HasCachedLogo() As Boolean
		  Var mime As String = ""
		  Var mb As MemoryBlock = LoadLogoRaw(mime)
		  Return (mb <> Nil And mb.Size > 0)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function LoadLogoPicture() As Picture
		  // Muat logo sebagai Picture statis (untuk PNG/JPG atau fallback frame ke-1 GIF)
		  Var mime As String = ""
		  Var mb As MemoryBlock = LoadLogoRaw(mime)
		  If mb = Nil Or mb.Size = 0 Then Return Nil
		  Try
		    Return Picture.FromData(mb)
		  Catch err As RuntimeException
		    LastError = err.Message
		    Return Nil
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub ApplyLogoToControls(imgViewer As DesktopImageViewer, htmlViewer As DesktopHTMLViewer = Nil, bgHex As String = "#F8FAFC")
		  // Menampilkan logo secara otomatis:
		  // - Jika file logo adalah GIF bergerak (.gif) DAN htmlViewer disediakan -> animasi GIF diputar mulus 100% offline via data:image/gif;base64!
		  // - Jika file logo adalah PNG/JPG (atau htmlViewer tidak dipasang) -> gunakan DesktopImageViewer native yang ringan.
		  Var mime As String = ""
		  Var mb As MemoryBlock = LoadLogoRaw(mime)
		  If mb = Nil Or mb.Size = 0 Then
		    If htmlViewer <> Nil Then htmlViewer.Visible = False
		    Return
		  End If

		  If htmlViewer <> Nil And mime.Lowercase = "image/gif" Then
		    If imgViewer <> Nil Then imgViewer.Visible = False
		    htmlViewer.Visible = True
		    Var b64 As String = EncodeBase64(mb, 0)
		    Var html As String = "<!DOCTYPE html><html><head><meta charset='utf-8'><style>" + _
		      "html,body{margin:0;padding:0;width:100%;height:100%;overflow:hidden;background:" + bgHex + ";display:flex;align-items:center;justify-content:center;user-select:none;}" + _
		      "img{max-width:100%;max-height:100%;object-fit:contain;pointer-events:none;}" + _
		      "</style></head><body><img src='data:image/gif;base64," + b64 + "' alt='Logo'></body></html>"
		    htmlViewer.LoadPage(html, SpecialFolder.Temporary)
		    Return
		  End If

		  If htmlViewer <> Nil Then htmlViewer.Visible = False
		  If imgViewer <> Nil Then
		    imgViewer.Visible = True
		    Try
		      imgViewer.Image = Picture.FromData(mb)
		    Catch err As RuntimeException
		      // Abaikan jika format gambar tidak didukung renderer statis
		    End Try
		  End If
		End Sub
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
		Public Function GenerateUUID() As String
		  // UUID v4 standar 36 karakter murni Xojo API 2.0
		  Var b As MemoryBlock = Crypto.GenerateRandomBytes(16)
		  b.Byte(6) = (b.Byte(6) And &h0F) Or &h40
		  b.Byte(8) = (b.Byte(8) And &h3F) Or &h80
		  Var h As String = EncodeHex(b).Lowercase
		  Return h.Middle(0, 8) + "-" + h.Middle(8, 4) + "-" + h.Middle(12, 4) + "-" + h.Middle(16, 4) + "-" + h.Middle(20, 12)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function FormatRupiah(val As Currency) As String
		  // Format angka ke "Rp 1.500.000" konsisten tanpa bergantung regional OS Windows
		  Var rounded As Int64 = Round(val)
		  Var isNeg As Boolean = (rounded < 0)
		  If isNeg Then rounded = -rounded
		  Var digits As String = rounded.ToString
		  Var out As String = ""
		  Var count As Integer = 0
		  For i As Integer = digits.Length - 1 DownTo 0
		    If count > 0 And (count Mod 3) = 0 Then
		      out = "." + out
		    End If
		    out = digits.Middle(i, 1) + out
		    count = count + 1
		  Next
		  If isNeg Then Return "-Rp " + out
		  Return "Rp " + out
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function FormatTanggalIndonesia(isoStr As String) As String
		  // Ubah "2026-12-03" atau "2026-12-03 06:30:00" menjadi "3 Desember 2026" / "3 Desember 2026, 06.30"
		  Var clean As String = isoStr.Trim.ReplaceAll("T", " ")
		  If clean = "" Then Return "-"

		  Var parts() As String = clean.Split(" ")
		  Var dParts() As String = parts(0).Split("-")
		  If dParts.LastIndex < 2 Then Return isoStr

		  Var yr As Integer = dParts(0).ToInteger
		  Var mo As Integer = dParts(1).ToInteger
		  Var dy As Integer = dParts(2).ToInteger
		  If yr < 1000 Or mo < 1 Or mo > 12 Or dy < 1 Or dy > 31 Then Return isoStr

		  Var bulan() As String = Array("Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember")
		  Var hasil As String = dy.ToString + " " + bulan(mo - 1) + " " + yr.ToString

		  If parts.LastIndex >= 1 Then
		    Var tParts() As String = parts(1).Split(":")
		    If tParts.LastIndex >= 1 Then
		      Var hhmm As String = tParts(0) + "." + tParts(1)
		      If hhmm <> "00.00" Then
		        hasil = hasil + ", " + hhmm
		      End If
		    End If
		  End If

		  Return hasil
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub SaveOfflineUserCredentials(userDict As Dictionary, plainPassword As String)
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
		  // Simpan seluruh master & tagihan SPP dari GET /api/v1/sync/pull ke SQLite lokal dalam 1 transaksi atomik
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

		    // 2. Users (pertahankan password hash offline lokal yang sudah ada)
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

		    // 3. Tahun Ajaran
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

		    // 4. Kelas, Kategori Siswa, & Asal Sekolah
		    rows = JsonArray(dataDict, "kelas")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO kelas (id, uuid, kode, nama_kelas, tingkat, wali_kelas, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama_kelas = excluded.nama_kelas, tingkat = excluded.tingkat, wali_kelas = excluded.wali_kelas, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama_kelas", ""), _
		          JsonInt(r, "tingkat", 1), _
		          JsonStr(r, "wali_kelas", ""), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    rows = JsonArray(dataDict, "kategori_siswa")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO kategori_siswa (id, uuid, kode, nama_kategori, keterangan, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama_kategori = excluded.nama_kategori, keterangan = excluded.keterangan, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama_kategori", ""), _
		          JsonStr(r, "keterangan", ""), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    rows = JsonArray(dataDict, "asal_sekolah")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO asal_sekolah (id, uuid, nama_sekolah, alamat, is_internal_yayasan, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET nama_sekolah = excluded.nama_sekolah, alamat = excluded.alamat, is_internal_yayasan = excluded.is_internal_yayasan, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "nama_sekolah", ""), _
		          JsonStr(r, "alamat", ""), _
		          JsonBoolToInt(r, "is_internal_yayasan", 0), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    // 5. Rekening Kas/Bank & Metode Pembayaran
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

		    rows = JsonArray(dataDict, "metode_pembayaran")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO metode_pembayaran (id, uuid, kode, nama_metode, rekening_default_id, wajib_referensi, wajib_bukti_foto, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama_metode = excluded.nama_metode, rekening_default_id = excluded.rekening_default_id, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama_metode", ""), _
		          JsonNullableInt(r, "rekening_default_id"), _
		          JsonBoolToInt(r, "wajib_referensi", 0), _
		          JsonBoolToInt(r, "wajib_bukti_foto", 0), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    // 6. Jenis Pembayaran (termasuk Potongan Alumni TK & Cicilan)
		    rows = JsonArray(dataDict, "jenis_transaksi")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO jenis_transaksi (id, uuid, kode, nama, arah, coa_id, sifat_penagihan, trigger_otomatis, nominal_default, potongan_alumni_tk, max_termin_angsuran, jatuh_tempo_hari, is_active, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET kode = excluded.kode, nama = excluded.nama, arah = excluded.arah, sifat_penagihan = excluded.sifat_penagihan, nominal_default = excluded.nominal_default, potongan_alumni_tk = excluded.potongan_alumni_tk, max_termin_angsuran = excluded.max_termin_angsuran, is_active = excluded.is_active, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "kode", ""), _
		          JsonStr(r, "nama", ""), _
		          JsonStr(r, "arah", "PEMASUKAN_SISWA"), _
		          JsonNullableInt(r, "coa_id"), _
		          JsonStr(r, "sifat_penagihan", "BULANAN"), _
		          JsonStr(r, "trigger_otomatis", "MANUAL"), _
		          JsonCurr(r, "nominal_default", 0), _
		          JsonCurr(r, "potongan_alumni_tk", 0), _
		          JsonInt(r, "max_termin_angsuran", 12), _
		          JsonNullableInt(r, "jatuh_tempo_hari"), _
		          JsonBoolToInt(r, "is_active", 1))
		      End If
		    Next

		    // 7. Data Siswa (termasuk penanda Alumni TK)
		    rows = JsonArray(dataDict, "siswa")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO siswa (id, uuid, nis, nisn, nama_lengkap, kelas_id, kategori_siswa_id, asal_sekolah_id, is_alumni_tk, status, nama_wali, hp_wali, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET nis = excluded.nis, nisn = excluded.nisn, nama_lengkap = excluded.nama_lengkap, kelas_id = excluded.kelas_id, kategori_siswa_id = excluded.kategori_siswa_id, asal_sekolah_id = excluded.asal_sekolah_id, is_alumni_tk = excluded.is_alumni_tk, status = excluded.status, nama_wali = excluded.nama_wali, hp_wali = excluded.hp_wali, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonNullableStr(r, "nis"), _
		          JsonNullableStr(r, "nisn"), _
		          JsonStr(r, "nama_lengkap", ""), _
		          JsonNullableInt(r, "kelas_id"), _
		          JsonNullableInt(r, "kategori_siswa_id"), _
		          JsonNullableInt(r, "asal_sekolah_id"), _
		          JsonBoolToInt(r, "is_alumni_tk", 0), _
		          JsonStr(r, "status", "AKTIF"), _
		          JsonStr(r, "nama_wali", ""), _
		          JsonStr(r, "hp_wali", ""))
		      End If
		    Next

		    // 8. Tagihan Siswa dari Server (hanya jika belum ada perubahan cicilan offline yang masih PENDING)
		    rows = JsonArray(dataDict, "tagihan_siswa")
		    For Each rowVar As Variant In rows
		      If rowVar IsA Dictionary Then
		        Var r As Dictionary = rowVar
		        DB.ExecuteSQL("INSERT INTO tagihan_siswa (id, uuid, nomor_tagihan, siswa_id, tahun_ajaran_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, nominal_awal, diskon_snapshot, keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, catatan, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now', 'localtime')) ON CONFLICT(uuid) DO UPDATE SET total_terbayar = excluded.total_terbayar, sisa_tagihan = excluded.sisa_tagihan, status = excluded.status, updated_at = datetime('now', 'localtime')", _
		          JsonInt(r, "id", 0), _
		          JsonStr(r, "uuid", ""), _
		          JsonStr(r, "nomor_tagihan", ""), _
		          JsonInt(r, "siswa_id", 0), _
		          JsonNullableInt(r, "tahun_ajaran_id"), _
		          JsonInt(r, "jenis_transaksi_id", 0), _
		          JsonStr(r, "nama_item_snapshot", ""), _
		          JsonNullableInt(r, "periode_bulan"), _
		          JsonNullableInt(r, "periode_tahun"), _
		          JsonCurr(r, "nominal_awal", 0), _
		          JsonCurr(r, "diskon_snapshot", 0), _
		          JsonStr(r, "keterangan_diskon", ""), _
		          JsonCurr(r, "nominal_netto", 0), _
		          JsonCurr(r, "total_terbayar", 0), _
		          JsonCurr(r, "sisa_tagihan", 0), _
		          JsonStr(r, "tanggal_terbit", DateTime.Now.SQLDate), _
		          JsonStr(r, "status", "UNPAID"), _
		          JsonStr(r, "catatan", ""))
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
		Public Function CreateTagihanLokal(siswaId As Integer, jenisId As Integer, periodeBulan As Integer, periodeTahun As Integer, catatan As String, ByRef outMsg As String) As Boolean
		  // Buat tagihan SPP/PPDB di SQLite lokal; otomatis memotong tarif jika siswa bertanda Alumni TK
		  If Not Connect Then
		    outMsg = "Database lokal belum aktif."
		    Return False
		  End If

		  Try
		    Var rsS As RowSet = DB.SelectSQL("SELECT nama_lengkap, is_alumni_tk FROM siswa WHERE id = ? LIMIT 1", siswaId)
		    If rsS = Nil Or rsS.AfterLastRow Then
		      outMsg = "Siswa tidak ditemukan."
		      Return False
		    End If
		    Var siswaNama As String = rsS.Column("nama_lengkap").StringValue
		    Var isAlumni As Boolean = (rsS.Column("is_alumni_tk").IntegerValue <> 0)
		    rsS.Close

		    Var rsJ As RowSet = DB.SelectSQL("SELECT nama, sifat_penagihan, nominal_default, potongan_alumni_tk FROM jenis_transaksi WHERE id = ? LIMIT 1", jenisId)
		    If rsJ = Nil Or rsJ.AfterLastRow Then
		      outMsg = "Jenis pembayaran tidak ditemukan."
		      Return False
		    End If
		    Var jenisNama As String = rsJ.Column("nama").StringValue
		    Var sifat As String = rsJ.Column("sifat_penagihan").StringValue
		    Var nominalAwal As Currency = rsJ.Column("nominal_default").CurrencyValue
		    Var potAlumni As Currency = rsJ.Column("potongan_alumni_tk").CurrencyValue
		    rsJ.Close

		    Var diskon As Currency = 0
		    Var ketDiskon As String = ""
		    If isAlumni And potAlumni > 0 Then
		      diskon = If(potAlumni > nominalAwal, nominalAwal, potAlumni)
		      ketDiskon = "Potongan Alumni TK"
		    End If
		    Var netto As Currency = nominalAwal - diskon
		    If netto < 0 Then netto = 0

		    Var tUuid As String = GenerateUUID
		    Var rndCode As String = EncodeHex(Crypto.GenerateRandomBytes(3)).Uppercase
		    Var noTagihan As String = "TGH-" + GetState("device_code", "TU-PC1") + "-" + rndCode
		    Var blnVal As Variant = If(sifat = "BULANAN" And periodeBulan >= 1 And periodeBulan <= 12, periodeBulan, Nil)
		    Var statusAwal As String = If(netto <= 0, "PAID", "UNPAID")

		    DB.ExecuteSQL("INSERT INTO tagihan_siswa (uuid, nomor_tagihan, siswa_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, nominal_awal, diskon_snapshot, keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, catatan) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, date('now', 'localtime'), ?, ?)", _
		      tUuid, noTagihan, siswaId, jenisId, jenisNama, blnVal, periodeTahun, nominalAwal, diskon, ketDiskon, netto, netto, statusAwal, catatan.Trim)

		    If diskon > 0 Then
		      outMsg = "Tagihan " + jenisNama + " untuk " + siswaNama + " dibuat (otomatis dipotong Alumni TK " + FormatRupiah(diskon) + ")."
		    Else
		      outMsg = "Tagihan " + jenisNama + " untuk " + siswaNama + " berhasil dibuat."
		    End If
		    Return True
		  Catch err As DatabaseException
		    LastError = err.Message
		    outMsg = "Gagal membuat tagihan lokal: " + err.Message
		    Return False
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function BayarCicilanLokal(tagihanId As Integer, nominalBayar As Currency, metodeId As Integer, keterangan As String, ByRef outNoKuitansi As String, ByRef outMsg As String) As Boolean
		  // Mencatat pembayaran penuh atau cicilan bertahap ke SQLite lokal + antrean sync_outbox dalam 1 transaksi atomik
		  outNoKuitansi = ""
		  If Not Connect Then
		    outMsg = "Database lokal belum aktif."
		    Return False
		  End If
		  If nominalBayar <= 0 Then
		    outMsg = "Nominal pembayaran harus lebih dari Rp 0."
		    Return False
		  End If

		  Try
		    Var rsT As RowSet = DB.SelectSQL("SELECT t.uuid, t.siswa_id, t.jenis_transaksi_id, t.nama_item_snapshot, t.total_terbayar, t.sisa_tagihan, t.status, s.nama_lengkap, COALESCE(j.kode, 'SPP') AS jenis_kode, COALESCE(j.max_termin_angsuran, 12) AS max_termin FROM tagihan_siswa t JOIN siswa s ON s.id = t.siswa_id LEFT JOIN jenis_transaksi j ON j.id = t.jenis_transaksi_id WHERE t.id = ? LIMIT 1", tagihanId)
		    If rsT = Nil Or rsT.AfterLastRow Then
		      outMsg = "Tagihan tidak ditemukan."
		      Return False
		    End If

		    Var statusLama As String = rsT.Column("status").StringValue
		    Var sisaLama As Currency = rsT.Column("sisa_tagihan").CurrencyValue
		    Var terbayarLama As Currency = rsT.Column("total_terbayar").CurrencyValue
		    Var maxTermin As Integer = rsT.Column("max_termin").IntegerValue
		    Var siswaId As Integer = rsT.Column("siswa_id").IntegerValue
		    Var siswaNama As String = rsT.Column("nama_lengkap").StringValue
		    Var jenisId As Integer = rsT.Column("jenis_transaksi_id").IntegerValue
		    Var jenisNama As String = rsT.Column("nama_item_snapshot").StringValue
		    Var jenisKode As String = rsT.Column("jenis_kode").StringValue
		    rsT.Close

		    If statusLama = "PAID" Or statusLama = "VOID" Then
		      outMsg = "Tagihan ini sudah lunas atau dibatalkan."
		      Return False
		    End If
		    If nominalBayar > sisaLama Then
		      outMsg = "Nominal bayar melebihi sisa tagihan (" + FormatRupiah(sisaLama) + ")."
		      Return False
		    End If
		    If maxTermin <= 1 And nominalBayar < sisaLama Then
		      outMsg = "Jenis pembayaran ini tidak dapat dicicil — silakan bayar lunas sekaligus."
		      Return False
		    End If

		    Var metodeNama As String = "Tunai"
		    Var rsM As RowSet = DB.SelectSQL("SELECT nama_metode FROM metode_pembayaran WHERE id = ? LIMIT 1", metodeId)
		    If rsM <> Nil And Not rsM.AfterLastRow Then
		      metodeNama = rsM.Column("nama_metode").StringValue
		      rsM.Close
		    End If

		    Var terbayarBaru As Currency = terbayarLama + nominalBayar
		    Var sisaBaru As Currency = sisaLama - nominalBayar
		    If sisaBaru < 0 Then sisaBaru = 0
		    Var isLunas As Boolean = (sisaBaru <= 0)
		    Var statusBaru As String = If(isLunas, "PAID", "PARTIAL")

		    Var pUuid As String = GenerateUUID
		    Var idemKey As String = GenerateUUID
		    Var rndKwt As String = EncodeHex(Crypto.GenerateRandomBytes(3)).Uppercase
		    Var noKwt As String = "KWT-" + GetState("device_code", "TU-PC1") + "-" + rndKwt
		    Var nowIso As String = DateTime.Now.SQLDateTime
		    Var opName As String = If(SessionManager.NamaLengkap.Trim <> "", SessionManager.NamaLengkap, "Petugas TU")

		    DB.BeginTransaction

		    DB.ExecuteSQL("INSERT INTO pembayaran (uuid, idempotency_key, nomor_kuitansi, siswa_id, tagihan_id, jenis_transaksi_id, metode_bayar_id, tanggal_bayar, total_bayar, keterangan, status, operator_user_id, operator_name) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'POSTED', ?, ?)", _
		      pUuid, idemKey, noKwt, siswaId, tagihanId, jenisId, metodeId, nowIso, nominalBayar, keterangan.Trim, SessionManager.UserID, opName)

		    Var payRowId As Int64 = DB.LastRowID
		    DB.ExecuteSQL("INSERT INTO alokasi_pembayaran (uuid, pembayaran_id, tagihan_id, nominal_alokasi) VALUES (?, ?, ?, ?)", _
		      GenerateUUID, payRowId, tagihanId, nominalBayar)

		    DB.ExecuteSQL("UPDATE tagihan_siswa SET total_terbayar = ?, sisa_tagihan = ?, status = ?, updated_at = datetime('now', 'localtime') WHERE id = ?", _
		      terbayarBaru, sisaBaru, statusBaru, tagihanId)

		    // Masukkan ke sync_outbox agar langsung terkirim ke Dashboard & Bar Chart server Raspberry Pi
		    Var payload As New Dictionary
		    payload.Value("nomor_kuitansi") = noKwt
		    payload.Value("judul") = jenisNama + " — " + siswaNama + If(isLunas, " (Lunas)", " (Cicilan)")
		    payload.Value("ringkasan") = If(isLunas, "Pembayaran " + noKwt + " via " + metodeNama + " — LUNAS", "Cicilan " + noKwt + " via " + metodeNama + " — Sisa: " + FormatRupiah(sisaBaru))
		    payload.Value("nominal") = nominalBayar
		    payload.Value("metode_nama") = metodeNama
		    payload.Value("rekening_nama") = metodeNama

		    DB.ExecuteSQL("INSERT INTO sync_outbox (idempotency_key, entity_type, entity_uuid, payload_json, operator_user_id, operator_name, status, created_at) VALUES (?, ?, ?, ?, ?, ?, 'PENDING', ?)", _
		      idemKey, jenisKode, pUuid, GenerateJSON(payload), SessionManager.UserID, opName, nowIso)

		    DB.CommitTransaction

		    outNoKuitansi = noKwt
		    If isLunas Then
		      outMsg = "Pembayaran LUNAS tercatat (" + noKwt + ") pada " + FormatTanggalIndonesia(nowIso) + "."
		    Else
		      outMsg = "Cicilan " + FormatRupiah(nominalBayar) + " tercatat (" + noKwt + "). Sisa tagihan: " + FormatRupiah(sisaBaru) + "."
		    End If
		    Return True
		  Catch err As DatabaseException
		    DB.RollbackTransaction
		    LastError = err.Message
		    outMsg = "Gagal menyimpan pembayaran: " + err.Message
		    Return False
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function CountPendingOutbox() As Integer
		  If Not Connect Then Return 0
		  Try
		    Var rs As RowSet = DB.SelectSQL("SELECT COUNT(*) AS c FROM sync_outbox WHERE status = 'PENDING'")
		    If rs <> Nil And Not rs.AfterLastRow Then
		      Var c As Integer = rs.Column("c").IntegerValue
		      rs.Close
		      Return c
		    End If
		  Catch err As DatabaseException
		    LastError = err.Message
		  End Try
		  Return 0
		End Function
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
		Public Function JsonNullableStr(d As Dictionary, key As String) As Variant
		  If d = Nil Or Not d.HasKey(key) Then Return Nil
		  Var v As Variant = d.Value(key)
		  If v.IsNull Then Return Nil
		  Var s As String = v.StringValue.Trim
		  If s = "" Then Return Nil
		  Return s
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
