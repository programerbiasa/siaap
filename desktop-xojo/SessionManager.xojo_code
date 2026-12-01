#tag Module
Protected Module SessionManager
	#tag Property, Flags = &h0
		Public ActiveToken As String
	#tag EndProperty

	#tag Property, Flags = &h0
		Public IsLoggedIn As Boolean
	#tag EndProperty

	#tag Property, Flags = &h0
		Public IsOfflineMode As Boolean
	#tag EndProperty

	#tag Property, Flags = &h0
		Public Jabatan As String
	#tag EndProperty

	#tag Property, Flags = &h0
		Public NamaLengkap As String
	#tag EndProperty

	#tag Property, Flags = &h0
		Public Role As String
	#tag EndProperty

	#tag Property, Flags = &h0
		Public UserID As Integer
	#tag EndProperty

	#tag Property, Flags = &h0
		Public Username As String
	#tag EndProperty

	#tag Property, Flags = &h0
		Public UserUUID As String
	#tag EndProperty

	#tag Method, Flags = &h0
		Public Function Login(username As String, password As String, ByRef statusMessage As String) As Boolean
		  // Coba login online ke server SIAAP; jika server offline/mati lampu, otomatis fallback ke cache SQLite lokal
		  If username.Trim = "" Or password = "" Then
		    statusMessage = "Username dan kata sandi wajib diisi."
		    Return False
		  End If

		  Var errMsg As String = ""
		  Var isNetworkError As Boolean = False
		  Var onlineRes As Dictionary = ServerApiClient.LoginOnline(username, password, errMsg, isNetworkError)

		  If onlineRes <> Nil And onlineRes.HasKey("user") And onlineRes.Value("user") IsA Dictionary Then
		    Var u As Dictionary = onlineRes.Value("user")
		    ActiveToken = LocalDB.JsonStr(onlineRes, "token", "")
		    UserID = LocalDB.JsonInt(u, "id", 0)
		    UserUUID = LocalDB.JsonStr(u, "uuid", "")
		    Username = LocalDB.JsonStr(u, "username", "")
		    NamaLengkap = LocalDB.JsonStr(u, "nama_lengkap", "")
		    Jabatan = LocalDB.JsonStr(u, "jabatan", "")
		    Role = LocalDB.JsonStr(u, "role", "admin_tu")
		    IsLoggedIn = True
		    IsOfflineMode = False
		    LocalDB.SetState("last_username", Username)
		    statusMessage = "Login berhasil (Online)."
		    Return True
		  End If

		  // Jika server tidak terjangkau, verifikasi akun terhadap cache SQLite lokal
		  If isNetworkError Then
		    Var offlineUser As Dictionary = LocalDB.VerifyOfflineLogin(username, password)
		    If offlineUser <> Nil Then
		      ActiveToken = LocalDB.GetState("active_token", "")
		      UserID = LocalDB.JsonInt(offlineUser, "id", 0)
		      UserUUID = LocalDB.JsonStr(offlineUser, "uuid", "")
		      Username = LocalDB.JsonStr(offlineUser, "username", "")
		      NamaLengkap = LocalDB.JsonStr(offlineUser, "nama_lengkap", "")
		      Jabatan = LocalDB.JsonStr(offlineUser, "jabatan", "")
		      Role = LocalDB.JsonStr(offlineUser, "role", "admin_tu")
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
		Public Sub Logout()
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
End Module
#tag EndModule
