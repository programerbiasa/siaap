#tag Module
Protected Module SessionManager
	#tag Method, Flags = &h0
		Function Login(username As String, password As String, ByRef statusMessage As String) As Boolean
		  // Coba login online ke server SIAAP; jika server offline/mati lampu, otomatis fallback ke cache SQLite lokal
		  If username.Trim = "" Or password = "" Then
		    statusMessage = "Username dan kata sandi wajib diisi."
		    Return False
		  End If

		  Var errMsg As String = ""
		  Var isNetworkError As Boolean = False
		  Var onlineRes As Dictionary = ServerApiClient.LoginOnline(username, password, errMsg, isNetworkError)

		  If onlineRes <> Nil Then
		    Var u As Dictionary = onlineRes.Value("user")
		    ActiveToken = onlineRes.Lookup("token", "").StringValue
		    UserID = u.Lookup("id", 0).IntegerValue
		    UserUUID = u.Lookup("uuid", "").StringValue
		    Username = u.Lookup("username", "").StringValue
		    NamaLengkap = u.Lookup("nama_lengkap", "").StringValue
		    Jabatan = u.Lookup("jabatan", "").StringValue
		    Role = u.Lookup("role", "admin_tu").StringValue
		    IsLoggedIn = True
		    IsOfflineMode = False
		    LocalDB.SetState("last_username", Username)
		    statusMessage = "Login berhasil (Online)."
		    Return True
		  End If

		  // Jika server memang tidak terjangkau, coba verifikasi akun terhadap cache SQLite lokal
		  If isNetworkError Then
		    Var offlineUser As Dictionary = LocalDB.VerifyOfflineLogin(username, password)
		    If offlineUser <> Nil Then
		      ActiveToken = LocalDB.GetState("active_token", "")
		      UserID = offlineUser.Lookup("id", 0).IntegerValue
		      UserUUID = offlineUser.Lookup("uuid", "").StringValue
		      Username = offlineUser.Lookup("username", "").StringValue
		      NamaLengkap = offlineUser.Lookup("nama_lengkap", "").StringValue
		      Jabatan = offlineUser.Lookup("jabatan", "").StringValue
		      Role = offlineUser.Lookup("role", "admin_tu").StringValue
		      IsLoggedIn = True
		      IsOfflineMode = True
		      statusMessage = "Masuk dalam Mode Offline (server sedang tidak terjangkau)."
		      Return True
		    End If
		    statusMessage = "Server tidak terjangkau dan akun belum pernah login di komputer ini."
		    Return False
		  End If

		  statusMessage = errMsg
		  Return False
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Sub Logout()
		  IsLoggedIn = False
		  IsOfflineMode = False
		  ActiveToken = ""
		  UserID = 0
		  UserUUID = ""
		  Username = ""
		  NamaLengkap = ""
		  Jabatan = ""
		  Role = ""
		End Sub
	#tag EndMethod

	#tag Property, Flags = &h0
		ActiveToken As String
	#tag EndProperty

	#tag Property, Flags = &h0
		IsLoggedIn As Boolean
	#tag EndProperty

	#tag Property, Flags = &h0
		IsOfflineMode As Boolean
	#tag EndProperty

	#tag Property, Flags = &h0
		Jabatan As String
	#tag EndProperty

	#tag Property, Flags = &h0
		NamaLengkap As String
	#tag EndProperty

	#tag Property, Flags = &h0
		Role As String
	#tag EndProperty

	#tag Property, Flags = &h0
		UserID As Integer
	#tag EndProperty

	#tag Property, Flags = &h0
		Username As String
	#tag EndProperty

	#tag Property, Flags = &h0
		UserUUID As String
	#tag EndProperty
End Module
#tag EndModule
