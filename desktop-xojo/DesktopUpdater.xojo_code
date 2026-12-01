#tag Module
Protected Module DesktopUpdater
	#tag Constant, Name = kAppVersion, Type = String, Dynamic = False, Default = \"1.0.0", Scope = Public
	#tag EndConstant

	#tag Method, Flags = &h0
		Public Function CheckLocalServerUpdate(ByRef updateInfo As Dictionary) As Boolean
		  // HANYA menghubungi server lokal (Raspberry Pi / localhost) — TIDAK PERNAH ke internet/GitHub!
		  updateInfo = Nil
		  Var baseUrl As String = ServerApiClient.GetBaseUrl
		  If Not ServerApiClient.CheckPortFast(baseUrl, 1.5) Then Return False

		  Var endpoint As String = baseUrl + "/api/v1/desktop/latest?current_version=" + kAppVersion
		  Var conn As New URLConnection
		  conn.RequestHeader("Accept") = "application/json"

		  Try
		    Var raw As String = conn.SendSync("GET", endpoint, 4)
		    If conn.HTTPStatusCode <> 200 Then Return False

		    Var parsedVar As Variant = ParseJSON(raw)
		    If Not (parsedVar IsA Dictionary) Then Return False
		    Var parsed As Dictionary = parsedVar

		    If LocalDB.JsonBool(parsed, "available", False) And LocalDB.JsonBool(parsed, "update_required", False) Then
		      updateInfo = parsed
		      Return True
		    End If
		  Catch err As RuntimeException
		    // Abaikan diam-diam saat server offline
		  End Try
		  Return False
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function DownloadAndLaunchInstaller(updateInfo As Dictionary, ByRef errMsg As String) As Boolean
		  // Unduh file installer .exe (Inno Setup) dari server lokal LAN lalu jalankan pembaruan
		  errMsg = ""
		  If updateInfo = Nil Then
		    errMsg = "Informasi update tidak valid."
		    Return False
		  End If

		  Var downloadUrl As String = LocalDB.JsonStr(updateInfo, "download_url", "")
		  Var filename As String = LocalDB.JsonStr(updateInfo, "filename", "SIAAP-Desktop-Setup.exe")
		  If downloadUrl = "" Then
		    errMsg = "URL unduhan installer lokal kosong."
		    Return False
		  End If

		  Var targetFile As FolderItem = SpecialFolder.Temporary.Child(filename)
		  Var conn As New URLConnection

		  Try
		    conn.SendSync("GET", downloadUrl, targetFile, 60)
		    If conn.HTTPStatusCode <> 200 Or Not targetFile.Exists Or targetFile.Length = 0 Then
		      errMsg = "Gagal mengunduh installer dari server lokal (HTTP " + conn.HTTPStatusCode.ToString + ")."
		      Return False
		    End If

		    // Jalankan installer Inno Setup dengan mode /SILENT /CLOSEAPPLICATIONS
		    Var sh As New Shell
		    sh.ExecuteMode = Shell.ExecuteModes.Asynchronous
		    sh.Execute("""" + targetFile.NativePath + """ /SILENT /CLOSEAPPLICATIONS")
		    Return True
		  Catch err As RuntimeException
		    errMsg = "Gagal menjalankan installer pembaruan: " + err.Message
		    Return False
		  End Try
		End Function
	#tag EndMethod
End Module
#tag EndModule
