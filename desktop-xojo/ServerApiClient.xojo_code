#tag Module
Protected Module ServerApiClient
	#tag Method, Flags = &h0
		Public Function NormalizeUrl(rawUrl As String) As String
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
		Public Function GetBaseUrl() As String
		  Return NormalizeUrl(LocalDB.GetState("server_url", "http://192.168.1.254/siaap"))
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Sub SaveBaseUrl(rawUrl As String)
		  LocalDB.SetState("server_url", NormalizeUrl(rawUrl))
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function CheckPortFast(rawUrl As String, timeoutSeconds As Double = 1.5) As Boolean
		  // Uji cepat port TCP sebelum HTTP agar Windows tidak hang 15-20 detik saat server mati lampu
		  Var u As String = NormalizeUrl(rawUrl)
		  Var isHttps As Boolean = u.BeginsWith("https://")
		  Var withoutScheme As String = u.Replace("https://", "").Replace("http://", "")

		  Var slashPos As Integer = withoutScheme.IndexOf("/")
		  Var hostPort As String = withoutScheme
		  If slashPos >= 0 Then
		    hostPort = withoutScheme.Left(slashPos)
		  End If

		  Var host As String = hostPort
		  Var port As Integer = If(isHttps, 443, 80)
		  Var colonPos As Integer = hostPort.IndexOf(":")
		  If colonPos >= 0 Then
		    host = hostPort.Left(colonPos)
		    port = hostPort.Middle(colonPos + 1).ToInteger
		    If port <= 0 Then port = If(isHttps, 443, 80)
		  End If

		  If host.Trim = "" Then Return False

		  Var sock As New TCPSocket
		  sock.Address = host
		  sock.Port = port
		  sock.Connect

		  Var startMicro As Double = System.Microseconds
		  Var maxMicro As Double = timeoutSeconds * 1000000.0
		  While Not sock.IsConnected And sock.LastErrorCode = 0 And (System.Microseconds - startMicro) < maxMicro
		    sock.Poll
		  Wend

		  Var ok As Boolean = sock.IsConnected
		  sock.Close
		  Return ok
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function CheckHost(targetUrl As String, ByRef statusMessage As String, ByRef isDbOnline As Boolean) As Boolean
		  // Uji koneksi ke server SIAAP lokal (LAN / localhost) dan langsung simpan branding + logo ke SQLite
		  isDbOnline = False
		  Var baseUrl As String = NormalizeUrl(targetUrl)

		  // 1. Cek cepat port TCP (maks 1.5 detik) agar UI tidak macet saat listrik/WiFi padam
		  If Not CheckPortFast(baseUrl, 1.5) Then
		    statusMessage = "Server tidak terjangkau (" + baseUrl + "). Mode Offline aktif."
		    Return False
		  End If

		  Var endpoint As String = baseUrl + "/api/server-status"
		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"

		  Try
		    Var raw As String = conn.SendSync("GET", endpoint, 4)
		    If conn.HTTPStatusCode <> 200 Then
		      statusMessage = "Server merespons HTTP " + conn.HTTPStatusCode.ToString
		      Return False
		    End If

		    Var parsedVar As Variant = ParseJSON(raw)
		    If Not (parsedVar IsA Dictionary) Then
		      statusMessage = "Respons server bukan JSON SIAAP yang valid."
		      Return False
		    End If
		    Var parsed As Dictionary = parsedVar

		    If parsed.HasKey("db") And parsed.Value("db") IsA Dictionary Then
		      Var dbDict As Dictionary = parsed.Value("db")
		      isDbOnline = LocalDB.JsonBool(dbDict, "online", False)
		    End If

		    // Simpan branding & unduh logo ke SQLite lokal agar tersedia saat offline
		    If parsed.HasKey("branding") And parsed.Value("branding") IsA Dictionary Then
		      Var brandDict As Dictionary = parsed.Value("branding")
		      LocalDB.SaveBranding(brandDict)
		      SyncLogoIfNeeded(brandDict)
		    End If

		    Var appName As String = LocalDB.JsonStr(parsed, "app", "SIAAP")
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
		Public Sub SyncLogoIfNeeded(brandDict As Dictionary)
		  // Unduh logo hanya jika logo_url tersedia dan versinya berbeda dari cache SQLite
		  If brandDict = Nil Then Return
		  Var logoUrl As String = LocalDB.JsonStr(brandDict, "logo_url", "").Trim
		  Var remoteVer As String = LocalDB.JsonStr(brandDict, "logo_version", "1").Trim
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
		Public Function LoginOnline(username As String, password As String, ByRef errMsg As String, ByRef isNetworkError As Boolean) As Dictionary
		  // Autentikasi ke server SIAAP lokal (POST /api/v1/auth/login)
		  isNetworkError = False
		  errMsg = ""
		  Var baseUrl As String = GetBaseUrl

		  If Not CheckPortFast(baseUrl, 1.5) Then
		    isNetworkError = True
		    errMsg = "Server tidak terjangkau (" + baseUrl + ")."
		    Return Nil
		  End If

		  Var endpoint As String = baseUrl + "/api/v1/auth/login"
		  Var reqBody As New Dictionary
		  reqBody.Value("username") = username.Trim
		  reqBody.Value("password") = password
		  reqBody.Value("device_name") = LocalDB.GetState("device_code", "TU-PC1")

		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"
		  conn.SetRequestContent(GenerateJSON(reqBody), "application/json")

		  Try
		    Var raw As String = conn.SendSync("POST", endpoint, 6)
		    Var parsedVar As Variant = ParseJSON(raw)
		    Var parsed As Dictionary = Nil
		    If parsedVar IsA Dictionary Then parsed = parsedVar

		    If conn.HTTPStatusCode = 200 And parsed <> Nil And LocalDB.JsonStr(parsed, "status", "") = "success" Then
		      Var token As String = LocalDB.JsonStr(parsed, "token", "")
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
		        errMsg = LocalDB.JsonStr(parsed, "message", "Login gagal.")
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
		Public Function PullMasterData(bearerToken As String = "") As Boolean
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

		    Var parsedVar As Variant = ParseJSON(raw)
		    If Not (parsedVar IsA Dictionary) Then Return False
		    Var parsed As Dictionary = parsedVar

		    If LocalDB.JsonStr(parsed, "status", "") <> "success" Then Return False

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
