#tag Module
Protected Module ServerApiClient
	#tag Method, Flags = &h0
		Public Function NormalizeUrl(rawUrl As String) As String
		  Var u As String = rawUrl.Trim
		  If u = "" Then Return "http://192.168.1.254:717"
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
		  Return NormalizeUrl(LocalDB.GetState("server_url", "http://192.168.1.254:717"))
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
		  // Uji koneksi ke server SIAAP lokal (Raspberry Pi 192.168.1.254:717 / localhost:717) dan simpan branding + logo (termasuk GIF) ke SQLite
		  isDbOnline = False
		  Var baseUrl As String = NormalizeUrl(targetUrl)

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
		  // Unduh logo (PNG / JPG / WEBP / GIF bergerak) ke SQLite jika versinya berubah
		  If brandDict = Nil Then Return
		  Var logoUrl As String = LocalDB.JsonStr(brandDict, "logo_url", "").Trim
		  Var remoteVer As String = LocalDB.JsonStr(brandDict, "logo_version", "1").Trim
		  If logoUrl = "" Then Return

		  If LocalDB.GetCachedLogoVersion = remoteVer And LocalDB.HasCachedLogo Then
		    Return
		  End If

		  Var conn As New URLConnection
		  Try
		    Var imgData As String = conn.SendSync("GET", logoUrl, 5)
		    If conn.HTTPStatusCode = 200 And imgData.Bytes > 0 Then
		      Var mb As MemoryBlock = imgData
		      Var mime As String = LocalDB.DetectLogoMime(mb)
		      LocalDB.SaveLogoBlob(mb, remoteVer, mime)
		    End If
		  Catch err As RuntimeException
		    // Abaikan jika gagal unduh logo; gunakan cache lokal sebelumnya
		  End Try
		End Sub
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function LoginOnline(username As String, password As String, ByRef errMsg As String, ByRef isNetworkError As Boolean) As Dictionary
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

		      // Kirim antrean offline yang belum terkirim lebih dulu, lalu tarik master & tagihan terbaru
		      Call PushOutbox(token)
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
		  // Tarik seluruh pengaturan, branding, siswa (Alumni TK), jenis pembayaran (potongan), & tagihan SPP ke SQLite lokal
		  Var token As String = bearerToken
		  If token = "" Then token = LocalDB.GetState("active_token", "")
		  If token = "" Then Return False
		  If Not CheckPortFast(GetBaseUrl, 1.5) Then Return False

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

	#tag Method, Flags = &h0
		Public Function PushOutbox(bearerToken As String = "") As Integer
		  // Kirim antrean pembayaran/cicilan dari sync_outbox ke POST /api/v1/sync/push secara idempotent
		  If Not LocalDB.Connect Then Return 0
		  Var token As String = bearerToken
		  If token = "" Then token = LocalDB.GetState("active_token", "")
		  If token = "" Then Return 0

		  Var baseUrl As String = GetBaseUrl
		  If Not CheckPortFast(baseUrl, 1.5) Then Return 0

		  Var items() As Variant
		  Try
		    Var rs As RowSet = LocalDB.DB.SelectSQL("SELECT idempotency_key, entity_type, entity_uuid, payload_json, operator_name, created_at FROM sync_outbox WHERE status = 'PENDING' ORDER BY id ASC LIMIT 25")
		    If rs <> Nil Then
		      While Not rs.AfterLastRow
		        Var itemDict As New Dictionary
		        itemDict.Value("idempotency_key") = rs.Column("idempotency_key").StringValue
		        itemDict.Value("entity_type") = rs.Column("entity_type").StringValue
		        itemDict.Value("entity_uuid") = rs.Column("entity_uuid").StringValue
		        itemDict.Value("operator_name") = rs.Column("operator_name").StringValue
		        itemDict.Value("client_created_at") = rs.Column("created_at").StringValue

		        Var pVar As Variant = ParseJSON(rs.Column("payload_json").StringValue)
		        If pVar IsA Dictionary Then
		          itemDict.Value("payload") = pVar
		        Else
		          itemDict.Value("payload") = New Dictionary
		        End If
		        items.Add(itemDict)
		        rs.MoveToNextRow
		      Wend
		      rs.Close
		    End If
		  Catch err As RuntimeException
		    Return 0
		  End Try

		  If items.LastIndex < 0 Then Return 0

		  Var reqBody As New Dictionary
		  reqBody.Value("device_code") = LocalDB.GetState("device_code", "TU-PC1")
		  reqBody.Value("source_channel") = If(SessionManager.IsOfflineMode, "XOJO_OFFLINE_SYNC", "XOJO_ONLINE")
		  reqBody.Value("items") = items

		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"
		  conn.RequestHeader("Authorization") = "Bearer " + token
		  conn.SetRequestContent(GenerateJSON(reqBody), "application/json")

		  Var syncedCount As Integer = 0
		  Try
		    Var raw As String = conn.SendSync("POST", baseUrl + "/api/v1/sync/push", 8)
		    If conn.HTTPStatusCode <> 200 Then Return 0

		    Var parsedVar As Variant = ParseJSON(raw)
		    If Not (parsedVar IsA Dictionary) Then Return 0
		    Var parsed As Dictionary = parsedVar

		    Var results() As Variant = LocalDB.JsonArray(parsed, "results")
		    For Each resVar As Variant In results
		      If resVar IsA Dictionary Then
		        Var r As Dictionary = resVar
		        Var key As String = LocalDB.JsonStr(r, "idempotency_key", "")
		        Var st As String = LocalDB.JsonStr(r, "status", "")
		        If key <> "" And (st = "SYNCED" Or st = "DUPLICATE_IGNORED") Then
		          LocalDB.DB.ExecuteSQL("UPDATE sync_outbox SET status = 'SYNCED', synced_at = datetime('now', 'localtime') WHERE idempotency_key = ?", key)
		          syncedCount = syncedCount + 1
		        End If
		      End If
		    Next
		  Catch err As RuntimeException
		    Return syncedCount
		  End Try

		  Return syncedCount
		End Function
	#tag EndMethod
End Module
#tag EndModule
