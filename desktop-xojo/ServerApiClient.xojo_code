#tag Module
Protected Module ServerApiClient
	#tag Method, Flags = &h0
		Function NormalizeUrl(rawUrl As String) As String
		  Var u As String = rawUrl.Trim
		  If u = "" Then Return "http://192.168.1.254/siaap"
		  If Not u.BeginsWith("http://") And Not u.BeginsWith("https://") Then
		    u = "http://" + u
		  End If
		  While u.EndsWith("/")
		    u = u.Left(u.Length - 1)
		  Wend
		  Return u
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Function GetBaseUrl() As String
		  Return NormalizeUrl(LocalDB.GetState("server_url", "http://192.168.1.254/siaap"))
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SaveBaseUrl(rawUrl As String)
		  LocalDB.SetState("server_url", NormalizeUrl(rawUrl))
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Function CheckHost(targetUrl As String, ByRef statusMessage As String, ByRef isDbOnline As Boolean) As Boolean
		  // Uji koneksi ke server SIAAP lokal (LAN / localhost) dan langsung simpan branding + logo ke SQLite
		  isDbOnline = False
		  Var baseUrl As String = NormalizeUrl(targetUrl)
		  Var endpoint As String = baseUrl + "/api/server-status"

		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"

		  Try
		    Var raw As String = conn.SendSync("GET", endpoint, 3)
		    If conn.HTTPStatusCode <> 200 Then
		      statusMessage = "Server merespons HTTP " + conn.HTTPStatusCode.ToString
		      Return False
		    End If

		    Var parsed As Dictionary = ParseJSON(raw)
		    If parsed = Nil Then
		      statusMessage = "Respons server bukan JSON SIAAP yang valid."
		      Return False
		    End If

		    // Cek status database siaap_db
		    If parsed.HasKey("db") And parsed.Value("db") IsA Dictionary Then
		      Var dbDict As Dictionary = parsed.Value("db")
		      isDbOnline = dbDict.Lookup("online", False).BooleanValue
		    End If

		    // Simpan branding & unduh logo ke SQLite lokal agar tersedia saat offline
		    If parsed.HasKey("branding") And parsed.Value("branding") IsA Dictionary Then
		      Var brandDict As Dictionary = parsed.Value("branding")
		      LocalDB.SaveBranding(brandDict)
		      SyncLogoIfNeeded(brandDict)
		    End If

		    Var appName As String = parsed.Lookup("app", "SIAAP").StringValue
		    If isDbOnline Then
		      statusMessage = "Terhubung ke " + appName + " (" + baseUrl + ") — Database aktif."
		      Return True
		    Else
		      statusMessage = "Server web aktif, tetapi database siaap_db belum online."
		      Return False
		    End If
		  Catch err As RuntimeException
		    statusMessage = "Server tidak terjangkau (" + baseUrl + "). Mode Offline aktif."
		    Return False
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub SyncLogoIfNeeded(brandDict As Dictionary)
		  // Unduh logo hanya jika logo_url tersedia dan versinya lebih baru dari cache SQLite
		  If brandDict = Nil Then Return
		  Var logoUrl As String = brandDict.Lookup("logo_url", "").StringValue.Trim
		  Var remoteVer As String = brandDict.Lookup("logo_version", "1").StringValue.Trim
		  If logoUrl = "" Then Return

		  If LocalDB.GetCachedLogoVersion = remoteVer And LocalDB.LoadLogoPicture <> Nil Then
		    Return
		  End If

		  Var conn As New URLConnection
		  Try
		    Var imgData As String = conn.SendSync("GET", logoUrl, 5)
		    If conn.HTTPStatusCode = 200 And imgData.Bytes > 0 Then
		      Var mb As MemoryBlock = imgData
		      LocalDB.SaveLogoBlob(mb, remoteVer)
		    End If
		  Catch err As RuntimeException
		    // Abaikan jika gagal unduh logo; gunakan cache lokal sebelumnya
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Function LoginOnline(username As String, password As String, ByRef errMsg As String, ByRef isNetworkError As Boolean) As Dictionary
		  // Autentikasi ke server SIAAP lokal (POST /api/v1/auth/login)
		  isNetworkError = False
		  errMsg = ""
		  Var baseUrl As String = GetBaseUrl
		  Var endpoint As String = baseUrl + "/api/v1/auth/login"

		  Var reqBody As New Dictionary
		  reqBody.Value("username") = username.Trim
		  reqBody.Value("password") = password
		  reqBody.Value("device_name") = LocalDB.GetState("device_code", "TU-PC1")

		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"
		  conn.SetRequestContent(GenerateJSON(reqBody), "application/json")

		  Try
		    Var raw As String = conn.SendSync("POST", endpoint, 5)
		    Var parsed As Dictionary = ParseJSON(raw)

		    If conn.HTTPStatusCode = 200 And parsed <> Nil And parsed.Lookup("status", "").StringValue = "success" Then
		      Var token As String = parsed.Lookup("token", "").StringValue
		      Var userDict As Dictionary = parsed.Value("user")

		      LocalDB.SetState("active_token", token)
		      LocalDB.SaveOfflineUserCredentials(userDict, password)

		      If parsed.HasKey("branding") And parsed.Value("branding") IsA Dictionary Then
		        Var brandDict As Dictionary = parsed.Value("branding")
		        LocalDB.SaveBranding(brandDict)
		        SyncLogoIfNeeded(brandDict)
		      End If

		      // Tarik seluruh master data terbaru ke SQLite lokal
		      Call PullMasterData(token)

		      Return parsed
		    Else
		      If parsed <> Nil And parsed.HasKey("message") Then
		        errMsg = parsed.Value("message").StringValue
		      Else
		        errMsg = "Login ditolak server (HTTP " + conn.HTTPStatusCode.ToString + ")."
		      End If
		      Return Nil
		    End If
		  Catch err As RuntimeException
		    isNetworkError = True
		    errMsg = "Server tidak terjangkau: " + err.Message
		    Return Nil
		  End Try
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Function PullMasterData(bearerToken As String = "") As Boolean
		  // Tarik seluruh pengaturan, branding, user, rekening, jenis transaksi, tahun ajaran ke SQLite lokal
		  Var token As String = bearerToken
		  If token = "" Then token = LocalDB.GetState("active_token", "")
		  If token = "" Then Return False

		  Var endpoint As String = GetBaseUrl + "/api/v1/sync/pull"
		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"
		  conn.RequestHeader("Authorization") = "Bearer " + token

		  Try
		    Var raw As String = conn.SendSync("GET", endpoint, 8)
		    If conn.HTTPStatusCode <> 200 Then Return False

		    Var parsed As Dictionary = ParseJSON(raw)
		    If parsed = Nil Or parsed.Lookup("status", "").StringValue <> "success" Then Return False

		    If parsed.HasKey("branding") And parsed.Value("branding") IsA Dictionary Then
		      Var brandDict As Dictionary = parsed.Value("branding")
		      LocalDB.SaveBranding(brandDict)
		      SyncLogoIfNeeded(brandDict)
		    End If

		    If parsed.HasKey("data") And parsed.Value("data") IsA Dictionary Then
		      LocalDB.UpsertPulledMasterData(parsed.Value("data"))
		    End If

		    Return True
		  Catch err As RuntimeException
		    Return False
		  End Try
		End Function
	#tag EndMethod
End Module
#tag EndModule
