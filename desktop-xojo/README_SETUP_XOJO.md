# Panduan Setup Proyek Xojo Desktop — SIAAP (Xojo 2024r1 API 2.0)

Seluruh modul inti sudah disiapkan dalam format `.xojo_code` (API 2.0 murni, tanpa API 1.0) yang bisa langsung di-*drag & drop* ke **Xojo 2024r1** pada semua jenis lisensi.

---

## 1. Isi Modul di Folder `desktop-xojo/`

| Berkas | Fungsi Utama |
| :--- | :--- |
| `LocalDB.xojo_code` | Membuka/membuat SQLite lokal di `%APPDATA%\SIAAP\siaap_local.sqlite` (`WAL mode`, `synchronous = FULL`, `foreign_keys = ON`), menyimpan **nama aplikasi, lembaga, biner logo (`local_assets` BLOB)**, cache login offline, serta seluruh data master hasil sinkronisasi. |
| `ServerApiClient.xojo_code` | Menghubungi server lokal (`http://127.0.0.1:8000` saat uji / `http://192.168.1.254/siaap` di sekolah): `CheckPortFast` (`TCPSocket` 1,5 detik), `CheckHost` (`/api/server-status`), unduh logo ke SQLite jika `logo_version` berubah, `LoginOnline`, dan `PullMasterData` (`/api/v1/sync/pull`). |
| `SessionManager.xojo_code` | Mengelola sesi petugas aktif; otomatis **fallback ke login offline SQLite** saat server/listrik padam. |
| `DesktopUpdater.xojo_code` | Cek & unduh installer `.exe` (Inno Setup) **100% hanya dari server lokal LAN** (`/api/v1/desktop/latest` & `/api/v1/desktop/download`). **Tidak pernah mengakses internet/GitHub.** |
| `UITheme.xojo_code` | Palet warna terpusat berbasis `Color.RGB(R, G, B)` yang serasi dengan portal Web SIAAP (Slate + Emerald + status Hijau/Oranye/Merah). |

### Palet Warna Standar SIAAP (`Color.RGB`)

| Peran Warna | Method `UITheme` | Nilai RGB |
| :--- | :--- | :--- |
| Latar Jendela | `UITheme.BgWindow` | `RGB(248, 250, 252)` |
| Latar Kartu / Panel | `UITheme.BgCard` | `RGB(255, 255, 255)` |
| Header Gelap | `UITheme.BgHeaderDark` | `RGB(15, 23, 42)` |
| Aksen Utama | `UITheme.Primary` | `RGB(5, 150, 105)` |
| Teks Utama / Judul | `UITheme.TextPrimary` | `RGB(15, 23, 42)` |
| Teks Sekunder / Keterangan | `UITheme.TextSecondary` | `RGB(100, 116, 139)` |
| Status Online / Berhasil | `UITheme.StatusOnline` | `RGB(22, 163, 74)` |
| Status Mode Offline | `UITheme.StatusOffline` | `RGB(217, 119, 6)` |
| Status Error / Gagal | `UITheme.StatusError` | `RGB(220, 38, 38)` |
| Garis / Border Tipis | `UITheme.BorderLight` | `RGB(226, 232, 240)` |

---

## 2. Langkah Membuat Proyek di Xojo 2024r1

1. Buka **Xojo 2024r1** → **New Project → Desktop** → beri nama `SIAAP`, simpan di folder `desktop-xojo\SIAAP.xojo_binary_project`.
2. **Drag & drop** kelima file `.xojo_code` dari folder `desktop-xojo\` ke panel *Navigator* Xojo:
   * `LocalDB.xojo_code`
   * `ServerApiClient.xojo_code`
   * `SessionManager.xojo_code`
   * `DesktopUpdater.xojo_code`
   * `UITheme.xojo_code`
3. Pada `App` → *Inspector*: atur `DefaultWindow = LoginWindow`.
4. Tambahkan event `Opening()` pada `App`:
   ```xojo
   If Not LocalDB.Connect Then
     MessageBox("Gagal membuka database lokal:" + EndOfLine + LocalDB.LastError)
     Quit
   End If
   ```

---

## 3. Desain, Posisi, Ukuran, & Kode `LoginWindow` (Kecil di Tengah Layar)

* **Properti Window (`Inspector`):**
  * `Name`: `LoginWindow`
  * `Title`: `Masuk — SIAAP`
  * `Width`: `460` | `Height`: `540`
  * `Resizable`: `Off` (`False`) | `HasMaximizeButton`: `Off` (`False`)
  * `DefaultLocation`: `MainScreen`

* **Daftar Kontrol dari Library Xojo 2024r1 (Posisi & Ukuran Eksak):**

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- |
| `imgLogo` | `ImageViewer` (`DesktopImageViewer`) | `190` | `28` | `80` | `80` | `HasBorder = False` |
| `lblAppName` | `Label` (`DesktopLabel`) | `40` | `120` | `380` | `32` | `TextAlign = Center`, `Bold = True`, `FontSize = 20`, `Text = "SIAAP"` |
| `lblInstansi` | `Label` (`DesktopLabel`) | `40` | `154` | `380` | `22` | `TextAlign = Center`, `FontSize = 11`, `Text = "SD Kreatif Cendekia"` |
| `lblFullName` | `Label` (`DesktopLabel`) | `40` | `178` | `380` | `32` | `TextAlign = Center`, `Multiline = True`, `FontSize = 9` |
| `lblUserCaption` | `Label` (`DesktopLabel`) | `40` | `226` | `380` | `20` | `Text = "Username"`, `Bold = True`, `FontSize = 10` |
| `txtUsername` | `TextField` (`DesktopTextField`) | `40` | `248` | `380` | `32` | `Hint = "Masukkan username"` |
| `lblPassCaption` | `Label` (`DesktopLabel`) | `40` | `292` | `380` | `20` | `Text = "Kata Sandi"`, `Bold = True`, `FontSize = 10` |
| `txtPassword` | `PasswordField` | `40` | `314` | `380` | `32` | `Hint = "Masukkan kata sandi"` |
| `btnLogin` | `DefaultButton` (`DesktopButton`) | `40` | `368` | `380` | `38` | `Caption = "Masuk"`, `Default = True` |
| `btnServerConfig` | `Button` (`DesktopButton`) | `140` | `418` | `180` | `30` | `Caption = "Pengaturan Server"` |
| `lblStatus` | `Label` (`DesktopLabel`) | `24` | `470` | `412` | `46` | `TextAlign = Center`, `Multiline = True`, `FontSize = 9` |
| `tmrCheckServer` | `Timer` *(tarik ke Shelf bawah)* | — | — | — | — | `Period = 150`, `RunMode = Off` |

* **Method `RefreshBrandingFromSQLite()` pada `LoginWindow`:**
  ```xojo
  Var shortName As String = LocalDB.GetSetting("singkatan_aplikasi", "SIAAP")
  Var fullName As String = LocalDB.GetSetting("nama_aplikasi", "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan")
  Var instansi As String = LocalDB.GetSetting("nama_instansi", "SD Kreatif Cendekia")

  Self.Title = "Masuk — " + shortName
  lblAppName.Text = shortName
  lblInstansi.Text = instansi
  lblFullName.Text = fullName

  Var logoPic As Picture = LocalDB.LoadLogoPicture
  If logoPic <> Nil Then
    imgLogo.Image = logoPic
  End If
  ```

* **Event `Opening()` pada `LoginWindow`:**
  ```xojo
  // Terapkan tema warna RGB
  Self.HasBackgroundColor = True
  Self.BackgroundColor = UITheme.BgWindow
  lblAppName.TextColor = UITheme.TextPrimary
  lblInstansi.TextColor = UITheme.Primary
  lblFullName.TextColor = UITheme.TextSecondary
  lblUserCaption.TextColor = UITheme.TextPrimary
  lblPassCaption.TextColor = UITheme.TextPrimary
  lblStatus.TextColor = UITheme.TextSecondary

  // 1. Tampilkan logo & nama langsung dari SQLite lokal (instan walau offline!)
  RefreshBrandingFromSQLite
  txtUsername.Text = LocalDB.GetState("last_username", "")
  lblStatus.Text = "Memeriksa koneksi ke " + ServerApiClient.GetBaseUrl + "..."

  // 2. Cek server tanpa memblokir tampilan jendela
  tmrCheckServer.RunMode = Timer.RunModes.Single
  ```

* **Event `Action()` pada `tmrCheckServer`:**
  ```xojo
  Var msg As String = ""
  Var dbOk As Boolean = False
  Var connected As Boolean = ServerApiClient.CheckHost(ServerApiClient.GetBaseUrl, msg, dbOk)
  lblStatus.Text = msg
  lblStatus.TextColor = If(connected, UITheme.StatusOnline, UITheme.StatusOffline)

  // Perbarui tampilan jika logo / nama aplikasi di server baru saja berubah
  RefreshBrandingFromSQLite
  ```

* **Event `Pressed()` pada `btnLogin`:**
  ```xojo
  btnLogin.Enabled = False
  lblStatus.Text = "Memverifikasi akun..."

  Var msg As String = ""
  If SessionManager.Login(txtUsername.Text, txtPassword.Text, msg) Then
    RefreshBrandingFromSQLite
    MainWindow.Show
    Self.Close
  Else
    lblStatus.Text = msg
    MessageBox(msg)
    btnLogin.Enabled = True
  End If
  ```

* **Event `Pressed()` pada `btnServerConfig`:**
  ```xojo
  ServerConfigWindow.ShowModal
  RefreshBrandingFromSQLite
  tmrCheckServer.RunMode = Timer.RunModes.Single
  ```

---

## 4. Desain, Posisi, Ukuran, & Kode `ServerConfigWindow` (Dialog Pengaturan Host)

* **Properti Window (`Inspector`):**
  * `Name`: `ServerConfigWindow`
  * `Type`: `Movable Modal`
  * `Title`: `Pengaturan Server SIAAP`
  * `Width`: `480` | `Height`: `320`
  * `Resizable`: `Off` (`False`) | `DefaultLocation`: `ParentWindow`

* **Daftar Kontrol dari Library Xojo 2024r1 (Posisi & Ukuran Eksak):**

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- |
| `lblServerCaption` | `Label` (`DesktopLabel`) | `24` | `22` | `432` | `20` | `Text = "Alamat Server SIAAP (LAN Sekolah / Lokal)"`, `Bold = True` |
| `txtServerUrl` | `TextField` (`DesktopTextField`) | `24` | `44` | `432` | `30` | `Hint = "http://192.168.1.254/siaap atau http://127.0.0.1:8000"` |
| `lblDeviceCaption` | `Label` (`DesktopLabel`) | `24` | `88` | `432` | `20` | `Text = "Kode Perangkat Loket (untuk Nomor Kuitansi)"`, `Bold = True` |
| `txtDeviceCode` | `TextField` (`DesktopTextField`) | `24` | `110` | `200` | `30` | `Hint = "TU-PC1"` |
| `lblTestResult` | `Label` (`DesktopLabel`) | `24` | `156` | `432` | `82` | `Multiline = True`, `FontSize = 10` |
| `btnTestHost` | `Button` (`DesktopButton`) | `24` | `258` | `130` | `34` | `Caption = "Cek Host"` |
| `btnCancel` | `CancelButton` (`DesktopButton`) | `236` | `258` | `100` | `34` | `Caption = "Batal"`, `Cancel = True` |
| `btnSaveHost` | `DefaultButton` (`DesktopButton`) | `346` | `258` | `110` | `34` | `Caption = "Simpan Host"`, `Enabled = False`, `Default = True` |

* **Event `Opening()`:**
  ```xojo
  Self.HasBackgroundColor = True
  Self.BackgroundColor = UITheme.BgWindow
  lblServerCaption.TextColor = UITheme.TextPrimary
  lblDeviceCaption.TextColor = UITheme.TextPrimary
  lblTestResult.TextColor = UITheme.TextSecondary

  txtServerUrl.Text = ServerApiClient.GetBaseUrl
  txtDeviceCode.Text = LocalDB.GetState("device_code", "TU-PC1")
  lblTestResult.Text = "Masukkan alamat server lalu klik Cek Host."
  ```

* **Event `Pressed()` pada `btnTestHost`:**
  ```xojo
  Var msg As String = ""
  Var dbOk As Boolean = False
  If ServerApiClient.CheckHost(txtServerUrl.Text, msg, dbOk) Then
    lblTestResult.Text = "BERHASIL: " + msg
    lblTestResult.TextColor = UITheme.StatusOnline
    btnSaveHost.Enabled = True
  Else
    lblTestResult.Text = "GAGAL: " + msg
    lblTestResult.TextColor = UITheme.StatusError
    btnSaveHost.Enabled = False
  End If
  ```

* **Event `Pressed()` pada `btnCancel`:**
  ```xojo
  Self.Close
  ```

* **Event `Pressed()` pada `btnSaveHost`:**
  ```xojo
  ServerApiClient.SaveBaseUrl(txtServerUrl.Text)
  If txtDeviceCode.Text.Trim <> "" Then
    LocalDB.SetState("device_code", txtDeviceCode.Text.Trim.Uppercase)
  End If
  MessageBox("Pengaturan server berhasil disimpan ke SQLite lokal.")
  Self.Close
  ```

---

## 5. Desain, Posisi, Ukuran, Locking, & Kode Awal `MainWindow` (`Maximized`)

* **Properti Window (`Inspector`):**
  * `Name`: `MainWindow`
  * `Width`: `1100` | `Height`: `700` *(ukuran saat desain)*
  * `MinimumWidth`: `1024` | `MinimumHeight`: `680`
  * `Resizable`: `On` (`True`) | `HasMaximizeButton`: `On` (`True`) | `FullScreen`: `Off` (`False`)

* **Daftar Kontrol Awal dari Library Xojo 2024r1 (Posisi, Ukuran, & Locking Eksak):**

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Locking (Inspector) | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| `imgHeaderLogo` | `ImageViewer` (`DesktopImageViewer`) | `16` | `12` | `42` | `42` | `Top`, `Left` | `HasBorder = False` |
| `lblHeaderApp` | `Label` (`DesktopLabel`) | `68` | `12` | `420` | `24` | `Top`, `Left` | `Bold = True`, `FontSize = 14` |
| `lblHeaderInstansi` | `Label` (`DesktopLabel`) | `68` | `36` | `420` | `18` | `Top`, `Left` | `FontSize = 10` |
| `lblOperatorInfo` | `Label` (`DesktopLabel`) | `560` | `14` | `380` | `22` | `Top`, `Right` | `TextAlign = Right`, `Bold = True` |
| `lblSyncBadge` | `Label` (`DesktopLabel`) | `560` | `36` | `380` | `18` | `Top`, `Right` | `TextAlign = Right`, `FontSize = 9` |
| `btnLogout` | `Button` (`DesktopButton`) | `960` | `18` | `120` | `32` | `Top`, `Right` | `Caption = "Keluar"` |
| `sepHeader` | `Separator` (`DesktopSeparator`) | `0` | `66` | `1100` | `2` | `Top`, `Left`, `Right` | Pemisah header |
| `lstMenu` | `ListBox` (`DesktopListBox`) | `16` | `80` | `210` | `604` | `Top`, `Left`, `Bottom` | `ColumnCount = 1`, `HasHeader = False` |
| `ppContent` | `PagePanel` (`DesktopPagePanel`) | `240` | `80` | `844` | `604` | `Top`, `Left`, `Right`, `Bottom` | `PanelCount = 4` (Dashboard, Pembayaran, Pengeluaran, Tutup Kas) |

* **Event `Opening()` pada `MainWindow`:**
  ```xojo
  Self.Maximize
  Self.HasBackgroundColor = True
  Self.BackgroundColor = UITheme.BgWindow

  Var shortName As String = LocalDB.GetSetting("singkatan_aplikasi", "SIAAP")
  Var instansi As String = LocalDB.GetSetting("nama_instansi", "SD Kreatif Cendekia")
  Self.Title = shortName + " — " + instansi
  lblHeaderApp.Text = shortName
  lblHeaderApp.TextColor = UITheme.TextPrimary
  lblHeaderInstansi.Text = instansi
  lblHeaderInstansi.TextColor = UITheme.Primary

  Var logoPic As Picture = LocalDB.LoadLogoPicture
  If logoPic <> Nil Then
    imgHeaderLogo.Image = logoPic
  End If

  lblOperatorInfo.Text = "Petugas: " + SessionManager.NamaLengkap
  lblOperatorInfo.TextColor = UITheme.TextPrimary
  If SessionManager.IsOfflineMode Then
    lblSyncBadge.Text = "Mode Offline (SQLite Lokal)"
    lblSyncBadge.TextColor = UITheme.StatusOffline
  Else
    lblSyncBadge.Text = "Terhubung ke Server Lokal"
    lblSyncBadge.TextColor = UITheme.StatusOnline
  End If

  lstMenu.AddRow("Ringkasan Loket")
  lstMenu.AddRow("Pembayaran Siswa")
  lstMenu.AddRow("Pengeluaran Kas")
  lstMenu.AddRow("Tutup Kas Harian")
  lstMenu.SelectedRowIndex = 0

  // Cek apakah server lokal menyimpan installer .exe desktop versi baru (tanpa internet!)
  Var updInfo As Dictionary
  If DesktopUpdater.CheckLocalServerUpdate(updInfo) Then
    Var newVer As String = LocalDB.JsonStr(updInfo, "version", "")
    Var dlg As New MessageDialog
    dlg.Message = "Pembaruan Aplikasi Desktop Tersedia (v" + newVer + ")"
    dlg.Explanation = "Installer terbaru sudah tersedia di server lokal sekolah. Unduh dan perbarui sekarang?"
    dlg.ActionButton.Caption = "Perbarui Sekarang"
    dlg.CancelButton.Visible = True
    dlg.CancelButton.Caption = "Nanti"
    If dlg.ShowModal = dlg.ActionButton Then
      Var errMsg As String = ""
      If DesktopUpdater.DownloadAndLaunchInstaller(updInfo, errMsg) Then
        Quit
      Else
        MessageBox(errMsg)
      End If
    End If
  End If
  ```

* **Event `SelectionChanged()` pada `lstMenu`:**
  ```xojo
  If Me.SelectedRowIndex >= 0 And Me.SelectedRowIndex < ppContent.PanelCount Then
    ppContent.SelectedPanelIndex = Me.SelectedRowIndex
  End If
  ```

* **Event `Pressed()` pada `btnLogout`:**
  ```xojo
  SessionManager.Logout
  LoginWindow.Show
  Self.Close
  ```
