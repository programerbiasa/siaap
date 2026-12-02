#tag Module
Protected Module UITheme
	#tag Constant, Name = BgWindowHex, Type = String, Dynamic = False, Default = \"#F8FAFC", Scope = Public
	#tag EndConstant

	#tag Constant, Name = BgCardHex, Type = String, Dynamic = False, Default = \"#FFFFFF", Scope = Public
	#tag EndConstant

	#tag Constant, Name = BgHeaderDarkHex, Type = String, Dynamic = False, Default = \"#0F172A", Scope = Public
	#tag EndConstant

	#tag Method, Flags = &h0
		Public Function BgWindow() As Color
		  // Latar jendela bersih (Slate-50)
		  Return Color.RGB(248, 250, 252)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function BgCard() As Color
		  // Latar kartu / panel putih
		  Return Color.RGB(255, 255, 255)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function BgHeaderDark() As Color
		  // Header gelap (Slate-900)
		  Return Color.RGB(15, 23, 42)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function Primary() As Color
		  // Warna aksen utama SIAAP (Emerald-600)
		  Return Color.RGB(5, 150, 105)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function PrimaryDark() As Color
		  // Aksen utama gelap (Emerald-700)
		  Return Color.RGB(4, 120, 87)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function TextPrimary() As Color
		  // Teks judul & utama (Slate-900)
		  Return Color.RGB(15, 23, 42)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function TextSecondary() As Color
		  // Teks subjudul & keterangan (Slate-500)
		  Return Color.RGB(100, 116, 139)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function TextWhite() As Color
		  Return Color.RGB(255, 255, 255)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function StatusOnline() As Color
		  // Hijau sukses / server terhubung / LUNAS (Green-600)
		  Return Color.RGB(22, 163, 74)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function StatusOffline() As Color
		  // Oranye mode offline / CICILAN (Amber-600)
		  Return Color.RGB(217, 119, 6)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function StatusError() As Color
		  // Merah gagal / BELUM BAYAR (Red-600)
		  Return Color.RGB(220, 38, 38)
		End Function
	#tag EndMethod

	#tag Method, Flags = &h0
		Public Function BorderLight() As Color
		  // Garis pemisah / border tipis (Slate-200)
		  Return Color.RGB(226, 232, 240)
		End Function
	#tag EndMethod
End Module
#tag EndModule
