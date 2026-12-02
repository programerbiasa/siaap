# Panduan Setup Proyek Xojo Desktop — SIAAP (Xojo 2024r1 API 2.0)

Seluruh modul inti di folder `desktop-xojo/` menggunakan **Xojo 2024r1 API 2.0 murni** (tanpa API 1.0 usang) dan sudah diselaraskan penuh dengan versi terbaru **SIAAP Rust (`:717`)**:
- Fokus **Pembayaran SPP & Biaya Sekolah** yang simpel
- **Potongan Alumni TK otomatis** saat membuat tagihan
- **Pembayaran Lunas maupun Cicilan bertahap** (`PARTIAL` &rarr; `PAID`) + antrean offline `sync_outbox`
- **Format Tanggal Indonesia** (`3 Desember 2026, 06.30`) & **Format Rupiah** (`Rp 1.500.000`)
- **Menu Popup sederhana di pojok kanan atas** dengan **garis pembatas untuk menu `Keluar` di paling bawah**
- **Dukungan Logo `.gif` Bergerak (*Animated GIF*) 100% Offline** langsung dari BLOB SQLite lokal!

---

## 1. Isi Modul di Folder `desktop-xojo/`

| Berkas | Fungsi Utama |
| :--- | :--- |
| `LocalDB.xojo_code` | Membuka/membuat SQLite lokal di `%APPDATA%\SIAAP\siaap_local.sqlite` (`WAL mode`, `synchronous = FULL`, `foreign_keys = ON`), auto-migrasi skema, menyimpan **branding & BLOB logo (`PNG`/`JPG`/`WEBP`/`GIF` bergerak)**, `ApplyLogoToControls`, `FormatRupiah`, `FormatTanggalIndonesia`, `CreateTagihanLokal` (otomatis potong Alumni TK), dan `BayarCicilanLokal` (cicilan bertahap + `sync_outbox`). |
| `ServerApiClient.xojo_code` | Menghubungi server lokal (`http://192.168.1.254:717` di Raspberry Pi sekolah atau `http://127.0.0.1:717` saat uji lokal): `CheckPortFast` (`TCPSocket` 1,5 detik anti-hang), `CheckHost`, `SyncLogoIfNeeded` (deteksi otomatis MIME termasuk `image/gif`), `LoginOnline`, `PullMasterData`, dan `PushOutbox` (`/api/v1/sync/push` idempotent). |
| `SessionManager.xojo_code` | Mengelola sesi petugas TU aktif; otomatis **fallback ke login offline SQLite** saat listrik/WiFi padam. |
| `DesktopUpdater.xojo_code` | Cek & unduh installer `.exe` (Inno Setup) **100% hanya dari server lokal LAN** (`/api/v1/desktop/latest` & `/api/v1/desktop/download`). **Tidak pernah mengakses internet/GitHub.** |
| `UITheme.xojo_code` | Palet warna terpusat berbasis `Color.RGB(R, G, B)` + kode hex latar (`#F8FAFC`, `#FFFFFF`, `#0F172A`) yang serasi dengan Web SIAAP. |

### Palet Warna Standar SIAAP (`Color.RGB`)

| Peran Warna | Method / Konstanta `UITheme` | Nilai RGB / Hex |
| :--- | :--- | :--- |
| Latar Jendela | `UITheme.BgWindow` / `UITheme.BgWindowHex` | `Color.RGB(248, 250, 252)` / `#F8FAFC` |
| Latar Kartu / Panel | `UITheme.BgCard` / `UITheme.BgCardHex` | `Color.RGB(255, 255, 255)` / `#FFFFFF` |
| Header Gelap | `UITheme.BgHeaderDark` / `UITheme.BgHeaderDarkHex` | `Color.RGB(15, 23, 42)` / `#0F172A` |
| Aksen Utama | `UITheme.Primary` | `Color.RGB(5, 150, 105)` |
| Aksen Utama Gelap | `UITheme.PrimaryDark` | `Color.RGB(4, 120, 87)` |
| Teks Utama / Judul | `UITheme.TextPrimary` | `Color.RGB(15, 23, 42)` |
| Teks Sekunder | `UITheme.TextSecondary` | `Color.RGB(100, 116, 139)` |
| Status Online / Lunas | `UITheme.StatusOnline` | `Color.RGB(22, 163, 74)` |
| Status Offline / Cicilan | `UITheme.StatusOffline` | `Color.RGB(217, 119, 6)` |
| Status Error / Belum Bayar | `UITheme.StatusError` | `Color.RGB(220, 38, 38)` |
| Garis / Border Tipis | `UITheme.BorderLight` | `Color.RGB(226, 232, 240)` |

---

## 2. Catatan Dukungan Logo GIF Bergerak di Xojo 2024r1

Secara bawaan, kontrol `DesktopImageViewer` (`Picture.FromData`) di Xojo Windows hanya menampilkan **frame ke-1 (statis)** untuk berkas `.gif`.  
Agar **logo `.gif` bergerak mulus 100% offline tanpa plugin eksternal**, `LocalDB.ApplyLogoToControls` sudah menyiapkan mekanisme otomatis:
1. Letakkan `imgLogo` (`DesktopImageViewer`) **dan** `htmlLogo` (`DesktopHTMLViewer`) pada posisi `Left`, `Top`, `Width`, `Height` yang sama.
2. Panggil cukup **1 baris**:
   ```xojo
   LocalDB.ApplyLogoToControls(imgLogo, htmlLogo, UITheme.BgWindowHex)
   ```
   - Jika logo yang diunggah di Web Admin berformat **`.gif`**, Xojo otomatis menyembunyikan `imgLogo` dan memutar animasi GIF di `htmlLogo` langsung dari BLOB SQLite lokal (`data:image/gif;base64,...` — **tetap bergerak walau mati lampu/offline**).
   - Jika logo berformat **`.png` / `.jpg` / `.webp`**, Xojo otomatis menyembunyikan `htmlLogo` dan memakai `imgLogo` native yang ringan.
   - *(Opsional: jika Anda tidak ingin memasang `HTMLViewer`, cukup pasang `imgLogo` saja lalu panggil `LocalDB.ApplyLogoToControls(imgLogo)` — aplikasi tetap berjalan normal dan menampilkan frame pertama GIF secara statis).*

---

## 3. Langkah Memperbarui / Membuat Proyek di Xojo 2024r1

1. Buka proyek `desktop-xojo\SIAAP.xojo_binary_project` di **Xojo 2024r1** (atau buat **New Project &rarr; Desktop**).
2. Jika di *Navigator* sudah ada modul lama (`LocalDB`, `ServerApiClient`, `SessionManager`, `DesktopUpdater`, `UITheme`), hapus modul lama tersebut lalu **drag & drop** ulang kelima file `.xojo_code` terbaru dari folder `desktop-xojo\`.
3. Pada `App` &rarr; *Inspector*: pastikan `DefaultWindow = LoginWindow`.
4. Pada `App` &rarr; event `Opening()`:
   ```xojo
   If Not LocalDB.Connect Then
     MessageBox("Gagal membuka database lokal:" + EndOfLine + LocalDB.LastError)
     Quit
   End If
   ```

---

## 4. Desain, Ukuran, & Kode `LoginWindow`

* **Properti Window (`Inspector`):**
  * `Name`: `LoginWindow`
  * `Title`: `Masuk — SIAAP`
  * `Width`: `460` | `Height`: `540`
  * `Resizable`: `Off` (`False`) | `HasMaximizeButton`: `Off` (`False`)
  * `DefaultLocation`: `MainScreen`

* **Daftar Kontrol dari Library Xojo 2024r1 (Posisi, Ukuran, & Locking Eksak):**

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Locking | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| `imgLogo` | `ImageViewer` (`DesktopImageViewer`) | `190` | `28` | `80` | `80` | `Top`, `Left` | `HasBorder = False` |
| `htmlLogo` | `HTMLViewer` (`DesktopHTMLViewer`) | `190` | `28` | `80` | `80` | `Top`, `Left` | `Visible = False` *(untuk memutar GIF bergerak)* |
| `lblAppName` | `Label` (`DesktopLabel`) | `40` | `120` | `380` | `32` | `Top`, `Left` | `TextAlign = Center`, `Bold = True`, `FontSize = 20`, `Text = "SIAAP"` |
| `lblInstansi` | `Label` (`DesktopLabel`) | `40` | `154` | `380` | `22` | `Top`, `Left` | `TextAlign = Center`, `FontSize = 11`, `Text = "SD Kreatif Cendekia"` |
| `lblFullName` | `Label` (`DesktopLabel`) | `40` | `178` | `380` | `32` | `Top`, `Left` | `TextAlign = Center`, `Multiline = True`, `FontSize = 9` |
| `lblUserCaption` | `Label` (`DesktopLabel`) | `40` | `226` | `380` | `20` | `Top`, `Left` | `Text = "Username"`, `Bold = True`, `FontSize = 10` |
| `txtUsername` | `TextField` (`DesktopTextField`) | `40` | `248` | `380` | `32` | `Top`, `Left` | `Hint = "Masukkan username"` |
| `lblPassCaption` | `Label` (`DesktopLabel`) | `40` | `292` | `380` | `20` | `Top`, `Left` | `Text = "Kata Sandi"`, `Bold = True`, `FontSize = 10` |
| `txtPassword` | `PasswordField` | `40` | `314` | `380` | `32` | `Top`, `Left` | `Hint = "Masukkan kata sandi"` |
| `btnLogin` | `DefaultButton` (`DesktopButton`) | `40` | `368` | `380` | `38` | `Top`, `Left` | `Caption = "Masuk"`, `Default = True` |
| `btnServerConfig` | `Button` (`DesktopButton`) | `140` | `418` | `180` | `30` | `Top`, `Left` | `Caption = "Pengaturan Server"` |
| `lblStatus` | `Label` (`DesktopLabel`) | `24` | `470` | `412` | `46` | `Top`, `Left` | `TextAlign = Center`, `Multiline = True`, `FontSize = 9` |
| `tmrCheckServer` | `Timer` *(tarik ke Shelf bawah)* | — | — | — | — | — | `Period = 150`, `RunMode = Off` |

* **Method `RefreshBrandingFromSQLite()` pada `LoginWindow`:**
  ```xojo
  Var shortName As String = LocalDB.GetSetting("singkatan_aplikasi", "SIAAP")
  Var fullName As String = LocalDB.GetSetting("nama_aplikasi", "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan")
  Var instansi As String = LocalDB.GetSetting("nama_instansi", "SD Kreatif Cendekia")

  Self.Title = "Masuk — " + shortName
  lblAppName.Text = shortName
  lblInstansi.Text = instansi
  lblFullName.Text = fullName

  // Otomatis memutar GIF bergerak atau menampilkan PNG/JPG dari SQLite lokal
  LocalDB.ApplyLogoToControls(imgLogo, htmlLogo, UITheme.BgWindowHex)
  ```

* **Event `Opening()` pada `LoginWindow`:**
  ```xojo
  Self.HasBackgroundColor = True
  Self.BackgroundColor = UITheme.BgWindow
  lblAppName.TextColor = UITheme.TextPrimary
  lblInstansi.TextColor = UITheme.Primary
  lblFullName.TextColor = UITheme.TextSecondary
  lblUserCaption.TextColor = UITheme.TextPrimary
  lblPassCaption.TextColor = UITheme.TextPrimary
  lblStatus.TextColor = UITheme.TextSecondary

  RefreshBrandingFromSQLite
  txtUsername.Text = LocalDB.GetState("last_username", "")
  lblStatus.Text = "Memeriksa koneksi ke " + ServerApiClient.GetBaseUrl + "..."
  tmrCheckServer.RunMode = Timer.RunModes.Single
  ```

* **Event `Action()` pada `tmrCheckServer`:**
  ```xojo
  Var msg As String = ""
  Var dbOk As Boolean = False
  Var connected As Boolean = ServerApiClient.CheckHost(ServerApiClient.GetBaseUrl, msg, dbOk)
  lblStatus.Text = msg
  lblStatus.TextColor = If(connected, UITheme.StatusOnline, UITheme.StatusOffline)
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
    lblStatus.TextColor = UITheme.StatusError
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

## 5. Desain, Ukuran, & Kode `ServerConfigWindow` (Dialog Pengaturan Host)

* **Properti Window (`Inspector`):**
  * `Name`: `ServerConfigWindow`
  * `Type`: `Movable Modal`
  * `Title`: `Pengaturan Server SIAAP`
  * `Width`: `480` | `Height`: `320`
  * `Resizable`: `Off` (`False`) | `DefaultLocation`: `ParentWindow`

* **Daftar Kontrol dari Library Xojo 2024r1 (Posisi, Ukuran, & Locking Eksak):**

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Locking | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| `lblServerCaption` | `Label` (`DesktopLabel`) | `24` | `22` | `432` | `20` | `Top`, `Left` | `Text = "Alamat Server SIAAP (Raspberry Pi / Lokal)"`, `Bold = True` |
| `txtServerUrl` | `TextField` (`DesktopTextField`) | `24` | `44` | `432` | `30` | `Top`, `Left` | `Hint = "http://192.168.1.254:717 atau http://127.0.0.1:717"` |
| `lblDeviceCaption` | `Label` (`DesktopLabel`) | `24` | `88` | `432` | `20` | `Top`, `Left` | `Text = "Kode Perangkat Loket (untuk Nomor Kuitansi)"`, `Bold = True` |
| `txtDeviceCode` | `TextField` (`DesktopTextField`) | `24` | `110` | `200` | `30` | `Top`, `Left` | `Hint = "TU-PC1"` |
| `lblTestResult` | `Label` (`DesktopLabel`) | `24` | `156` | `432` | `82` | `Top`, `Left` | `Multiline = True`, `FontSize = 10` |
| `btnTestHost` | `Button` (`DesktopButton`) | `24` | `258` | `130` | `34` | `Top`, `Left` | `Caption = "Cek Host"` |
| `btnCancel` | `CancelButton` (`DesktopButton`) | `236` | `258` | `100` | `34` | `Top`, `Left` | `Caption = "Batal"`, `Cancel = True` |
| `btnSaveHost` | `DefaultButton` (`DesktopButton`) | `346` | `258` | `110` | `34` | `Top`, `Left` | `Caption = "Simpan Host"`, `Enabled = False`, `Default = True` |

* **Event `Opening()`:**
  ```xojo
  Self.HasBackgroundColor = True
  Self.BackgroundColor = UITheme.BgWindow
  lblServerCaption.TextColor = UITheme.TextPrimary
  lblDeviceCaption.TextColor = UITheme.TextPrimary
  lblTestResult.TextColor = UITheme.TextSecondary

  txtServerUrl.Text = ServerApiClient.GetBaseUrl
  txtDeviceCode.Text = LocalDB.GetState("device_code", "TU-PC1")
  lblTestResult.Text = "Sekolah: http://192.168.1.254:717 | Uji lokal: http://127.0.0.1:717"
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

## 6. Desain, Ukuran, Locking, & Kode `MainWindow` (Menu Popup Pojok Kanan + Pembayaran SPP & Cicilan)

Sama seperti portal Web SIAAP, **tidak ada tombol Logout terpisah di luar** dan **tidak ada sidebar kiri** — seluruh perpindahan halaman & menu `Keluar` (dengan pembatas di bagian paling bawah) berada di dalam **1 tombol Menu Popup sederhana di pojok kanan atas (`btnMenuPopup`)**.

* **Properti Window (`Inspector`):**
  * `Name`: `MainWindow`
  * `Width`: `1120` | `Height`: `720` *(ukuran saat desain)*
  * `MinimumWidth`: `1024` | `MinimumHeight`: `680`
  * `Resizable`: `On` (`True`) | `HasMaximizeButton`: `On` (`True`)

### A. Kontrol Header Atas & Area Halaman (`MainWindow`)

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Locking (Inspector) | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| `imgHeaderLogo` | `ImageViewer` (`DesktopImageViewer`) | `16` | `12` | `42` | `42` | `Top`, `Left` | `HasBorder = False` |
| `htmlHeaderLogo` | `HTMLViewer` (`DesktopHTMLViewer`) | `16` | `12` | `42` | `42` | `Top`, `Left` | `Visible = False` *(untuk GIF bergerak)* |
| `lblHeaderApp` | `Label` (`DesktopLabel`) | `68` | `12` | `380` | `24` | `Top`, `Left` | `Bold = True`, `FontSize = 14` |
| `lblHeaderInstansi` | `Label` (`DesktopLabel`) | `68` | `36` | `380` | `18` | `Top`, `Left` | `FontSize = 10` |
| `lblSyncBadge` | `Label` (`DesktopLabel`) | `520` | `22` | `390` | `20` | `Top`, `Right` | `TextAlign = Right`, `FontSize = 10`, `Bold = True` |
| `btnMenuPopup` | `Button` (`DesktopButton`) | `924` | `16` | `180` | `34` | `Top`, `Right` | `Caption = "Menu ☰"` *(membuka popup pojok kanan)* |
| `sepHeader` | `Separator` (`DesktopSeparator`) | `0` | `66` | `1120` | `2` | `Top`, `Left`, `Right` | Pemisah header |
| `lblSectionTitle` | `Label` (`DesktopLabel`) | `16` | `78` | `600` | `26` | `Top`, `Left` | `Bold = True`, `FontSize = 15`, `Text = "Pembayaran SPP & Cicilan"` |
| `ppContent` | `PagePanel` (`DesktopPagePanel`) | `16` | `112` | `1088` | `592` | `Top`, `Left`, `Right`, `Bottom` | `PanelCount = 3` (`0`: Pembayaran SPP & Cicilan, `1`: Buat Tagihan Siswa, `2`: Data Siswa) |
| `tmrAutoSync` | `Timer` *(tarik ke Shelf bawah)* | — | — | — | — | — | `Period = 15000`, `RunMode = Multiple` |

### B. Kontrol di Dalam `ppContent` — Panel `0` (Pembayaran SPP & Cicilan)

Klik `ppContent`, pastikan halaman aktif di Inspector adalah **`0`**, lalu letakkan kontrol berikut di dalamnya:

| Nama Kontrol | Item di Library Xojo | Left | Top | Width | Height | Locking (Inspector) | Properti Penting |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| `txtCariTagihan` | `SearchField` (`DesktopSearchField`) | `28` | `124` | `320` | `30` | `Top`, `Left` | `Hint = "Cari nama siswa / NIS / jenis..."` |
| `btnRefreshTagihan` | `Button` (`DesktopButton`) | `358` | `124` | `130` | `30` | `Top`, `Left` | `Caption = "Muat & Sync"` |
| `lstTagihan` | `ListBox` (`DesktopListBox`) | `28` | `166` | `680` | `520` | `Top`, `Left`, `Right`, `Bottom` | `ColumnCount = 6`, `HasHeader = True`, `InitialValue` header: `Siswa	Alumni TK	Jenis	Tagihan Netto	Sisa	Status` |
| `lblDetailTagihan` | `Label` (`DesktopLabel`) | `728` | `166` | `360` | `90` | `Top`, `Right` | `Multiline = True`, `Bold = True`, `Text = "Pilih tagihan di tabel sebelah kiri"` |
| `lblNominalCaption` | `Label` (`DesktopLabel`) | `728` | `268` | `360` | `20` | `Top`, `Right` | `Text = "Nominal Bayar / Cicilan (Rp)"`, `Bold = True` |
| `txtNominalBayar` | `TextField` (`DesktopTextField`) | `728` | `292` | `360` | `32` | `Top`, `Right` | `Hint = "Masukkan nominal bayar atau cicilan"` |
| `btnCicil50` | `Button` (`DesktopButton`) | `728` | `332` | `174` | `28` | `Top`, `Right` | `Caption = "Isi 50% (Cicil)"` |
| `btnBayarLunas` | `Button` (`DesktopButton`) | `914` | `332` | `174` | `28` | `Top`, `Right` | `Caption = "Isi Lunas (100%)"` |
| `lblMetodeCaption` | `Label` (`DesktopLabel`) | `728` | `374` | `360` | `20` | `Top`, `Right` | `Text = "Metode Pembayaran"`, `Bold = True` |
| `popMetode` | `PopupMenu` (`DesktopPopupMenu`) | `728` | `398` | `360` | `30` | `Top`, `Right` | Diisi otomatis dari `metode_pembayaran` |
| `lblKetCaption` | `Label` (`DesktopLabel`) | `728` | `440` | `360` | `20` | `Top`, `Right` | `Text = "Catatan (Opsional)"` |
| `txtKetBayar` | `TextField` (`DesktopTextField`) | `728` | `464` | `360` | `30` | `Top`, `Right` | `Hint = "Misal: Cicilan tahap 1"` |
| `btnSimpanBayar` | `DefaultButton` (`DesktopButton`) | `728` | `512` | `360` | `40` | `Top`, `Right` | `Caption = "Simpan Pembayaran / Cicilan"` |

### C. Properti & Method pada `MainWindow`

1. Tambahkan **Property** pada `MainWindow`:
   * `SelectedTagihanID As Integer = 0`
   * `SelectedSisaTagihan As Currency = 0`

2. Tambahkan **Method `UpdateSyncStatusLabel()`** pada `MainWindow`:
   ```xojo
   Var pending As Integer = LocalDB.CountPendingOutbox
   If pending > 0 Then
     lblSyncBadge.Text = "Antrean Sync: " + pending.ToString + " transaksi menunggu"
     lblSyncBadge.TextColor = UITheme.StatusOffline
   ElseIf SessionManager.IsOfflineMode Then
     lblSyncBadge.Text = "Mode Offline (SQLite Lokal)"
     lblSyncBadge.TextColor = UITheme.StatusOffline
   Else
     lblSyncBadge.Text = "Online — Sinkron ke Server"
     lblSyncBadge.TextColor = UITheme.StatusOnline
   End If
   ```

3. Tambahkan **Method `LoadMetodeDropdown()`** pada `MainWindow`:
   ```xojo
   popMetode.RemoveAllRows
   Var rs As RowSet = LocalDB.DB.SelectSQL("SELECT id, nama_metode FROM metode_pembayaran WHERE is_active = 1 ORDER BY id ASC")
   If rs <> Nil Then
     While Not rs.AfterLastRow
       popMetode.AddRow(rs.Column("nama_metode").StringValue)
       popMetode.RowTagAt(popMetode.LastAddedRowIndex) = rs.Column("id").IntegerValue
       rs.MoveToNextRow
     Wend
     rs.Close
   End If
   If popMetode.RowCount > 0 Then popMetode.SelectedRowIndex = 0
   ```

4. Tambahkan **Method `LoadDaftarTagihan()`** pada `MainWindow`:
   ```xojo
   lstTagihan.RemoveAllRows
   SelectedTagihanID = 0
   SelectedSisaTagihan = 0

   Var kw As String = "%" + txtCariTagihan.Text.Trim + "%"
   Var sql As String = "SELECT t.id, s.nama_lengkap, s.is_alumni_tk, t.nama_item_snapshot, t.nominal_netto, t.sisa_tagihan, t.status " + _
     "FROM tagihan_siswa t JOIN siswa s ON s.id = t.siswa_id " + _
     "WHERE t.status <> 'VOID' AND (? = '%%' OR s.nama_lengkap LIKE ? OR COALESCE(s.nis,'') LIKE ? OR t.nama_item_snapshot LIKE ?) " + _
     "ORDER BY CASE t.status WHEN 'PARTIAL' THEN 1 WHEN 'UNPAID' THEN 2 ELSE 3 END, t.id DESC LIMIT 200"

   Var rs As RowSet = LocalDB.DB.SelectSQL(sql, kw, kw, kw, kw)
   If rs = Nil Then Return

   While Not rs.AfterLastRow
     Var st As String = rs.Column("status").StringValue
     Var stLabel As String = If(st = "PAID", "LUNAS", If(st = "PARTIAL", "CICILAN", "BELUM BAYAR"))
     Var alumniLabel As String = If(rs.Column("is_alumni_tk").IntegerValue <> 0, "Alumni TK", "Umum")

     lstTagihan.AddRow( _
       rs.Column("nama_lengkap").StringValue, _
       alumniLabel, _
       rs.Column("nama_item_snapshot").StringValue, _
       LocalDB.FormatRupiah(rs.Column("nominal_netto").CurrencyValue), _
       LocalDB.FormatRupiah(rs.Column("sisa_tagihan").CurrencyValue), _
       stLabel)

     Var rowIdx As Integer = lstTagihan.LastAddedRowIndex
     lstTagihan.RowTagAt(rowIdx) = rs.Column("id").IntegerValue
     lstTagihan.CellTagAt(rowIdx, 4) = rs.Column("sisa_tagihan").CurrencyValue
     rs.MoveToNextRow
   Wend
   rs.Close
   ```

### D. Event pada `MainWindow`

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
  lblSectionTitle.TextColor = UITheme.TextPrimary
  btnMenuPopup.Caption = SessionManager.NamaLengkap + " ☰"

  // Otomatis memutar GIF bergerak atau menampilkan PNG/JPG dari SQLite lokal
  LocalDB.ApplyLogoToControls(imgHeaderLogo, htmlHeaderLogo, UITheme.BgWindowHex)

  LoadMetodeDropdown
  LoadDaftarTagihan
  UpdateSyncStatusLabel

  // Cek update installer .exe lokal dari server LAN (tanpa internet/GitHub)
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

* **Event `Pressed()` pada `btnMenuPopup` (Menu Popup Pojok Kanan + Pembatas Logout di Paling Bawah):**
  ```xojo
  Var rootMenu As New DesktopMenuItem

  Var mBayar As New DesktopMenuItem("Pembayaran SPP & Cicilan")
  mBayar.Tag = "PANEL_0"
  rootMenu.AddMenu(mBayar)

  Var mTagihan As New DesktopMenuItem("Buat Tagihan Siswa")
  mTagihan.Tag = "PANEL_1"
  rootMenu.AddMenu(mTagihan)

  Var mSiswa As New DesktopMenuItem("Data Siswa")
  mSiswa.Tag = "PANEL_2"
  rootMenu.AddMenu(mSiswa)

  rootMenu.AddMenu(New DesktopMenuItem(DesktopMenuItem.TextSeparator))

  Var mSync As New DesktopMenuItem("Sinkronkan Sekarang")
  mSync.Tag = "SYNC_NOW"
  rootMenu.AddMenu(mSync)

  Var mServer As New DesktopMenuItem("Pengaturan Server")
  mServer.Tag = "SERVER_CFG"
  rootMenu.AddMenu(mServer)

  // Pembatas khusus untuk menu Keluar / Logout paling bawah
  rootMenu.AddMenu(New DesktopMenuItem(DesktopMenuItem.TextSeparator))

  Var mLogout As New DesktopMenuItem("Keluar")
  mLogout.Tag = "LOGOUT"
  rootMenu.AddMenu(mLogout)

  Var picked As DesktopMenuItem = rootMenu.Popup
  If picked = Nil Then Return

  Select Case picked.Tag.StringValue
  Case "PANEL_0"
    ppContent.SelectedPanelIndex = 0
    lblSectionTitle.Text = "Pembayaran SPP & Cicilan"
    LoadDaftarTagihan
  Case "PANEL_1"
    ppContent.SelectedPanelIndex = 1
    lblSectionTitle.Text = "Buat Tagihan Siswa (Otomatis Potongan Alumni TK)"
  Case "PANEL_2"
    ppContent.SelectedPanelIndex = 2
    lblSectionTitle.Text = "Data Siswa & Status Alumni TK"
  Case "SYNC_NOW"
    Call ServerApiClient.PushOutbox
    Call ServerApiClient.PullMasterData
    LocalDB.ApplyLogoToControls(imgHeaderLogo, htmlHeaderLogo, UITheme.BgWindowHex)
    LoadMetodeDropdown
    LoadDaftarTagihan
    UpdateSyncStatusLabel
    MessageBox("Sinkronisasi ke server selesai.")
  Case "SERVER_CFG"
    ServerConfigWindow.ShowModal
    UpdateSyncStatusLabel
  Case "LOGOUT"
    SessionManager.Logout
    LoginWindow.Show
    Self.Close
  End Select
  ```

* **Event `SelectionChanged()` pada `lstTagihan`:**
  ```xojo
  If lstTagihan.SelectedRowIndex < 0 Then
    SelectedTagihanID = 0
    SelectedSisaTagihan = 0
    lblDetailTagihan.Text = "Pilih tagihan di tabel sebelah kiri"
    txtNominalBayar.Text = ""
    Return
  End If

  Var r As Integer = lstTagihan.SelectedRowIndex
  SelectedTagihanID = lstTagihan.RowTagAt(r).IntegerValue
  SelectedSisaTagihan = lstTagihan.CellTagAt(r, 4).CurrencyValue

  lblDetailTagihan.Text = lstTagihan.CellTextAt(r, 0) + " (" + lstTagihan.CellTextAt(r, 1) + ")" + EndOfLine + _
    lstTagihan.CellTextAt(r, 2) + " · Sisa: " + LocalDB.FormatRupiah(SelectedSisaTagihan)
  txtNominalBayar.Text = Round(SelectedSisaTagihan).ToString
  ```

* **Event `Pressed()` pada `btnCicil50` & `btnBayarLunas`:**
  ```xojo
  // Pada btnCicil50.Pressed():
  If SelectedSisaTagihan > 0 Then
    txtNominalBayar.Text = Round(SelectedSisaTagihan * 0.5).ToString
  End If

  // Pada btnBayarLunas.Pressed():
  If SelectedSisaTagihan > 0 Then
    txtNominalBayar.Text = Round(SelectedSisaTagihan).ToString
  End If
  ```

* **Event `Pressed()` pada `btnSimpanBayar`:**
  ```xojo
  If SelectedTagihanID <= 0 Then
    MessageBox("Pilih tagihan siswa terlebih dahulu.")
    Return
  End If

  Var metodeId As Integer = 1
  If popMetode.SelectedRowIndex >= 0 Then
    metodeId = popMetode.RowTagAt(popMetode.SelectedRowIndex).IntegerValue
  End If

  Var nominal As Currency = txtNominalBayar.Text.Trim.ToDouble
  Var noKwt As String = ""
  Var msg As String = ""

  If LocalDB.BayarCicilanLokal(SelectedTagihanID, nominal, metodeId, txtKetBayar.Text, noKwt, msg) Then
    // Langsung coba dorong ke server Raspberry Pi jika sedang terhubung
    Call ServerApiClient.PushOutbox
    LoadDaftarTagihan
    UpdateSyncStatusLabel
    txtKetBayar.Text = ""
    MessageBox(msg)
  Else
    MessageBox(msg)
  End If
  ```

* **Event `Pressed()` pada `btnRefreshTagihan` & `Action()` pada `tmrAutoSync`:**
  ```xojo
  // Pada btnRefreshTagihan.Pressed():
  Call ServerApiClient.PushOutbox
  Call ServerApiClient.PullMasterData
  LoadDaftarTagihan
  UpdateSyncStatusLabel

  // Pada tmrAutoSync.Action():
  If ServerApiClient.PushOutbox > 0 Then
    UpdateSyncStatusLabel
  End If
  ```
