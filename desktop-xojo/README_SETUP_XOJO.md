# Panduan Setup Proyek Xojo Desktop — SIAAP (Xojo 2024r1 API 2.0)

Seluruh modul inti sudah disiapkan dalam format `.xojo_code` (API 2.0 murni, tanpa API 1.0) yang bisa langsung di-*drag & drop* ke **Xojo 2024r1** pada semua jenis lisensi.

---

## 1. Isi Modul di Folder `desktop-xojo/`

| Berkas | Fungsi Utama |
| :--- | :--- |
| `LocalDB.xojo_code` | Membuka/membuat SQLite lokal di `%APPDATA%\SIAAP\siaap_local.sqlite` (`WAL mode`, `synchronous = FULL`, `foreign_keys = ON`), menyimpan **nama aplikasi, lembaga, biner logo (`local_assets` BLOB)**, cache login offline, serta seluruh data master hasil sinkronisasi. |
| `ServerApiClient.xojo_code` | Menghubungi server lokal (`http://127.0.0.1:8000` saat uji / `http://192.168.1.254/siaap` di sekolah): `CheckHost` (`/api/server-status`), unduh logo ke SQLite jika `logo_version` berubah, `LoginOnline`, dan `PullMasterData` (`/api/v1/sync/pull`). |
| `SessionManager.xojo_code` | Mengelola sesi petugas aktif; otomatis **fallback ke login offline SQLite** saat server/listrik padam. |
| `DesktopUpdater.xojo_code` | Cek & unduh installer `.exe` (Inno Setup) **100% hanya dari server lokal LAN** (`/api/v1/desktop/latest` & `/api/v1/desktop/download`). **Tidak pernah mengakses internet/GitHub.** |

---

## 2. Langkah Membuat Proyek di Xojo 2024r1

1. Buka **Xojo 2024r1** → **New Project → Desktop** → beri nama `SIAAP`, simpan di folder `desktop-xojo\SIAAP.xojo_binary_project`.
2. **Drag & drop** keempat file `.xojo_code` dari folder `desktop-xojo\` ke panel *Navigator* Xojo:
   * `LocalDB.xojo_code`
   * `ServerApiClient.xojo_code`
   * `SessionManager.xojo_code`
   * `DesktopUpdater.xojo_code`
3. Pada `App` → *Inspector*: atur `DefaultWindow = LoginWindow`.
4. Tambahkan event `Opening()` pada `App`:
   ```xojo
   If Not LocalDB.Connect Then
     MessageBox("Gagal membuka database lokal:" + EndOfLine + LocalDB.LastError)
     Quit
   End If
   ```

---

## 3. Desain & Kode `LoginWindow` (Kecil & Rapi di Tengah Layar)

* **Properti Window:** `Name = LoginWindow`, `Width = 460`, `Height = 540`, `Resizeable = False`, `MaximizeButton = False`, `DefaultLocation = MainScreen`, `Title = Masuk — SIAAP`.
* **Daftar Kontrol:**
  * `imgLogo` (`DesktopImageViewer`, `80×80`, di tengah atas)
  * `lblAppName` (`DesktopLabel`, Bold 18pt, rata tengah)
  * `lblInstansi` (`DesktopLabel`, 11pt, rata tengah)
  * `txtUsername` (`DesktopTextField`, Hint: `Username`)
  * `txtPassword` (`DesktopTextField`, `Password = True`, Hint: `Kata Sandi`)
  * `btnLogin` (`DesktopButton`, Caption: `Masuk`, `Default = True`)
  * `btnServerConfig` (`DesktopButton`, Caption: `Pengaturan Server`)
  * `lblStatus` (`DesktopLabel`, status Online / Mode Offline di bawah)
  * `tmrCheckServer` (`Timer`, `Period = 150`, `RunMode = Off`)

* **Method `RefreshBrandingFromSQLite()` pada `LoginWindow`:**
  ```xojo
  Var shortName As String = LocalDB.GetSetting("singkatan_aplikasi", "SIAAP")
  Var instansi As String = LocalDB.GetSetting("nama_instansi", "SD Kreatif Cendekia")

  Self.Title = "Masuk — " + shortName
  lblAppName.Text = shortName
  lblInstansi.Text = instansi

  Var logoPic As Picture = LocalDB.LoadLogoPicture
  If logoPic <> Nil Then
    imgLogo.Image = logoPic
  End If
  ```

* **Event `Opening()` pada `LoginWindow`:**
  ```xojo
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
  Call ServerApiClient.CheckHost(ServerApiClient.GetBaseUrl, msg, dbOk)
  lblStatus.Text = msg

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

## 4. Desain & Kode `ServerConfigWindow` (Dialog Pengaturan Host Dinamis)

* **Properti Window:** `Name = ServerConfigWindow`, `Type = Movable Modal`, `Width = 480`, `Height = 320`, `Resizeable = False`, `Title = Pengaturan Server SIAAP`.
* **Daftar Kontrol:**
  * `txtServerUrl` (`DesktopTextField`, Hint: `http://192.168.1.254/siaap atau http://127.0.0.1:8000`)
  * `txtDeviceCode` (`DesktopTextField`, Hint: `TU-PC1`)
  * `btnTestHost` (`DesktopButton`, Caption: `Cek Host`)
  * `btnSaveHost` (`DesktopButton`, Caption: `Simpan Host`, `Enabled = False`)
  * `lblTestResult` (`DesktopLabel`, `Multiline = True`)

* **Event `Opening()`:**
  ```xojo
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
    btnSaveHost.Enabled = True
  Else
    lblTestResult.Text = "GAGAL: " + msg
    btnSaveHost.Enabled = False
  End If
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

## 5. Desain & Kode Awal `MainWindow` (`Maximized`, Taskbar Tetap Tampil)

* **Properti Window:** `Name = MainWindow`, `MinimumWidth = 1024`, `MinimumHeight = 680`, `FullScreen = False`.
* **Event `Opening()`:**
  ```xojo
  Self.Maximize
  Self.Title = LocalDB.GetSetting("singkatan_aplikasi", "SIAAP") + " — " + LocalDB.GetSetting("nama_instansi", "SD Kreatif Cendekia")

  // Cek apakah server lokal menyimpan installer .exe desktop versi baru (tanpa internet!)
  Var updInfo As Dictionary
  If DesktopUpdater.CheckLocalServerUpdate(updInfo) Then
    Var newVer As String = updInfo.Lookup("version", "").StringValue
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
