# Basis Pengetahuan Pemrograman Xojo 2024 (API 2.0)

> **Sumber Utama:** *Introduction to Programming with Xojo* (© 2012–2025 Xojo, Inc., 299 halaman, Bab 1–16 + Introduction + Afterword — screenshot IDE menggunakan **Xojo 2024 Release 4.2**).  
> **Lokasi Buku & Proyek Latihan Asli:** `C:\Users\eLMA-BEK\Downloads\IntroductionToProgrammingWithXojo\Introduction to Programming With Guides\Introduction to Programming with Xojo.pdf` (bersama `Xojo Teacher Guide.pdf` dan folder `XojoProjects` Bab 1–15).  
> **Tujuan Dokumen:** Referensi inti sintaks **Xojo 2024 (API 2.0)**, kontrol desktop, I/O, grafis/cetak, jaringan, SQLite, konkurensi UI-safe, serta pemetaannya ke pengembangan client desktop **SIAAP** (`ARSITEKTUR_SISTEM.md`, `database_sqlite.sql`).

---

## Ringkasan Cepat Standar Xojo 2024 (API 2.0 & Aturan Inti)

| Topik | Standar Xojo 2024 (API 2.0 di Buku) | Catatan & Perhatian Penting |
| :--- | :--- | :--- |
| Deklarasi Variabel | `Var x As Integer` | Menggantikan deklarasi lama `Dim` (seperti di proyek `QiOS/xojo`). |
| Tombol Desktop | `DesktopButton` (`Pressed`), `BevelButton`, `SegmentedButton` | Mendukung tombol `Default` (`Enter`) dan `Cancel` (`Esc`/`Ctrl-.`/`Cmd-.`). |
| Tanggal & Waktu | `DateTime.Now` / `.SecondsFrom1970` / `.SQLDateTime` | Properti `.Year`, `.Month`, `.DayOfWeek` (`1`=Min..`7`=Sab) read-only. |
| Query SQLite | `RowSet` / `SelectSQL` / `ExecuteSQL` / `AddRow` + `DatabaseRow` | Wajib bungkus `Try ... Catch err As DatabaseException`; pakai binding `?`. |
| Pencarian String | `str.IndexOf(startOptional, search)` | Contoh kode Xojo 2024 memakai index 0-based `>= 0`; perbandingan `=` case-insensitive. |
| List & Picker | `ListBox` / `PopupMenu` (`RowCount`, `CellTextAt`, `CellTagAt`, `SelectedRowIndex`, `SelectedRowText`) | Tidak ada pilihan bernilai `-1` pada `SelectedRowIndex`. |
| Dialog & Pesan | `MessageBox(...)` / `MessageDialog.Show(...)` | `MessageDialog` cocok untuk konfirmasi terstruktur. |
| Nominal Keuangan | `Currency` atau `Int64` (rekomendasi SIAAP) | Buku membahas `Double` sebagai floating-point; untuk Rupiah SIAAP hindari `Double`. |
| Titik Koma & `==` | **Tanpa `;`** dan **`=`** untuk assign sekaligus compare | Menulis `;` atau `==` memicu warning di Syntax Help IDE. |

---

## 1. Pengenalan IDE Xojo 2024 & Dasar Bahasa (Bab 1)

### 1.1 Struktur Workspace & Lisensi
- **Target Project Chooser:** Desktop, Web, Console, iOS, Android, Raspberry Pi.
- **Model Lisensi:** Gratis menulis kode, menjalankan, dan debugging di IDE. Lisensi Xojo hanya diperlukan saat melakukan *Build* aplikasi standalone.
- **Panel IDE Utama:**
  - **Navigator (Kiri):** Berisi `Contents` (`App`, `Window1`, `MainMenuBar`, mendukung pengelompokan ke *Folders* via menu `Insert`) dan `Build Settings` (`Shared`, `macOS`, `Windows`, `Linux`).
  - **Build Settings Penting:** `MajorVersion`, `MinorVersion`, `BugVersion`, `StageCode` (`Development`, `Alpha`, `Beta`, `Final`).
  - **Pasteboard / Layout View (Tengah):** Desain tata letak visual kontrol.
  - **Code View:** Editor kode & event handler (`Insert -> Event Handler`, contoh: `Opening`, `Pressed`).
  - **Toolbar & Inspector:** Tombol `Run`, `Build`, `Library` (daftar kontrol), dan `Inspector` (properti/posisi kontrol).

### 1.2 Aturan Dasar Sintaks & Debugging Cepat
- **Case-insensitive:** Nama identifier dan keyword tidak membedakan huruf besar/kecil.
- **Tanpa semikolon (`;`):** Jangan akhiri baris dengan titik koma.
- **Keyword `Break`:** Menaruh `Break` di baris kode menghentikan eksekusi sementara dan membuka panel **Debugger** (menampilkan **Stack** dan **Variables**: `me`, `self`, `Globals`, `Exception`).
- **Breakpoint Visual:** Klik gutter kiri editor kode (titik merah); atur lewat `Step`, `Resume`, `Stop`, atau `Project -> Breakpoint -> Clear All`.
- **`Nil` & `NilObjectException`:** Variabel objek yang belum diinstansiasi bernilai `Nil`; mengakses properti/method dari objek `Nil` memicu `NilObjectException`.

---

## 2. Variabel, Tipe Data, Operator, & `DateTime` (Bab 2)

### 2.1 Deklarasi & Konvensi Nama
- Gunakan `Var` dan konvensi `camelCase` (tanpa spasi/tanda baca selain `_`):
  ```xojo
  Var studentName As String
  Var a, b, c As Double
  ```
- **Instansiasi Class dengan `New`:**
  ```xojo
  Var holiday As DateTime
  holiday = New DateTime(2020, 5, 25)

  ' Atau langsung dalam satu baris:
  Var nineEleven As DateTime(2001, 9, 11)
  Var today As DateTime = DateTime.Now
  ```

### 2.2 Tipe Data Bawaan (Tanpa `New`)
| Tipe Data | Default | Keterangan & Penggunaan |
| :--- | :--- | :--- |
| `String` | `""` | Escape tanda kutip ganda dengan `""` (mis. `"Dia berkata ""Halo"""`). Konversi: `.ToInteger`, `.ToDouble`. |
| `Integer` | `0` | Lebar bit mengikuti target build (32-bit atau 64-bit). Gunakan `Int32` / `Int64` jika butuh ukuran presisi. |
| `Double` | `0.0` | Bilangan floating-point (hindari untuk nominal uang presisi; di SIAAP gunakan `Currency` / `Int64`). |
| `Boolean` | `False` | `True` / `False`. |
| `Color` | Hitam | `Color.RGB(r, g, b)`, literal hex `&cRRGGBB`, picker dialog `Color.SelectedFromDialog(colVar, prompt)`. |

### 2.3 Operator Matematika, String, & Format Angka
- **Operator:** `+`, `-`, `*`, `/` (hasil desimal), `\` (pembagian bulat/integer), `Mod` (sisa bagi).
- **Konkatenasi String & Baris Baru:** Gunakan `+` dan konstanta `EndOfLine` (otomatis menyesuaikan `\r\n` di Windows / `\n` di macOS & Linux).
- **Formatting Angka `.ToString(...)`:**
  ```xojo
  Var formatted As String = amount.ToString("###,###.00")
  Var pct As String = ratio.ToString("#%")
  ```
  - Specifier yang didukung: `#`, `0`, `.`, `,`, `%`, `+`, `-`, `E`/`e`.
  - Mendukung hingga **3 format dipisah titik koma**: `positif;negatif;nol`.

### 2.4 `DateTime` (API 2.0)
- **Factory & Constructor:**
  - `DateTime.Now`
  - `New DateTime(year, month, day, hour, minute, second, nanosecond, timeZone)`
- **Properti & Method Penting:**
  - Read-only: `.Year`, `.Month`, `.DayOfWeek` (`1` = Minggu .. `7` = Sabtu), `.DayOfYear`, `.WeekOfYear`, `.SecondsFrom1970`, `.SQLDateTime`.
  - Konversi teks: `.ToString` atau `.ToString(DateTime.FormatStyles.Short)`.

---

## 3. Kontrol Alur, Perbandingan String, & Optimasi Loop (Bab 3)

### 3.1 Percabangan (`If` & `Select Case`)
- **Operator Perbandingan:** `=`, `>`, `<`, `>=`, `<=`, `<>` serta logika `And`, `Or`, `Not`.
- **Perhatian `=`:** Di Xojo, `=` digunakan baik untuk assignment maupun comparison (`==` memicu warning).
- **Shorthand Boolean:** Tulis `If isPaid Then` (tidak perlu `If isPaid = True Then`).
- **Perbandingan String:** Operator `=` pada `String` bersifat **case-insensitive**. Untuk perbandingan *case-sensitive*, gunakan `String.Compare`.
- **Pencarian Substring (API 2.0):** `str.IndexOf(startPosOptional, searchStr)`.
  > *Catatan buku:* Prosa di hal. 51 sempat menyinggung `0`, tetapi implementasi kode Xojo 2024 aktual di hal. 68–69 (pencarian filter font pada `TextChanged`) memakai `IndexOf(...) >= 0` karena API 2.0 bersifat **0-based** dan mengembalikan `-1` jika substring tidak ditemukan.
- **Validasi Numerik:** `IsNumeric(str)`.
- **Bandingkan Tanggal:** Bandingkan properti `.SecondsFrom1970`.
- **`Select Case`:**
  ```xojo
  Select Case score
  Case 10
    grade = "A"
  Case 7 To 9
    grade = "B"
  Case 5, 6
    grade = "C"
  Else
    grade = "D"
  End Select
  ```

### 3.2 Perulangan & Optimasi
- **`For ... Next`:** Mendukung `DownTo` dan `Step n`:
  ```xojo
  Var lastIdx As Integer = System.FontCount - 1 ' Cache batas sebelum loop!
  For i As Integer = 0 To lastIdx
    ListBox1.AddRow(System.FontAt(i))
  Next
  ```
- **`Do Until` vs `Do ... Loop Until`:** Pre-test bisa 0 kali eksekusi; post-test (`Do ... Loop Until cond`) pasti jalan minimal 1 kali.
- **`While cond ... Wend`:** Pre-test loop klasik.
- **Kontrol Loop:** `Exit` keluar langsung dari loop; `Continue` melompati sisa blok menuju iterasi berikutnya.
- **`For Each` (Bab 5):**
  ```xojo
  For Each item As String In itemsArray
    ' proses item
  Next
  ```

---

## 4. Method, Function, Parameter, & Scope (Bab 4)

- **Prinsip DRY (*Don't Repeat Yourself*):** Ekstrak kode berulang ke Method.
- **`Sub` vs `Function`:** `Sub` tidak mengembalikan nilai; `Function` mendeklarasikan tipe balik (`As Type`) dan keluar dengan `Return value`.
- **Parameter Default:**
  ```xojo
  Public Sub LoadFonts(searchString As String = "")
  ```
- **Komentar:** Awali dengan `'` atau `//` (shortcut IDE: `Edit -> Comment / Uncomment`).
- **Scope Lokal:** Variabel yang dibuat dengan `Var` di dalam Method/Event hanya hidup di dalam blok Method/Event tersebut.

---

## 5. Collections (`Array`, `Dictionary`) & `Variant` (Bab 5 & Bab 8)

### 5.1 `Array` (0-Based, Satu Tipe)
- **Deklarasi:**
  - `Var arr() As String` atau `Var arr(-1) As String` -> array kosong (`LastIndex = -1`, `Count = 0`).
  - `Var arr(10) As String` -> punya **11 elemen** (indeks `0` sampai `10`).
- **Method & Properti:** `.Count`, `.LastIndex`, `.Add(val)`, `.AddAt(idx, val)`, `.RemoveAt(idx)`, `.RemoveAll`, `.Sort`, `.Shuffle`.
- **Konversi String <-> Array:**
  ```xojo
  Var cols() As String = csvLine.ToArray(",")
  Var joined As String = String.FromArray(cols, ",")
  ```

### 5.2 `Dictionary` (Key-Value Tidak Berurutan, Wajib `New`)
- Dapat menampung tipe campuran, sangat cepat untuk lookup berdasarkan key.
- **Penggunaan Aman:**
  ```xojo
  Var map As New Dictionary
  map.Value("status") = "LUNAS"

  ' Jangan langsung akses .Value(key) jika key belum pasti ada (melempar KeyNotFoundException)!
  Var statusText As String = map.Lookup("status", "BELUM_LUNAS").StringValue

  If map.HasKey("status") Then
    map.Remove("status")
  End If
  ' map.RemoveAll
  ```

### 5.3 Jebakan `Variant` (Ch 8)
- Properti seperti `ListBox.CellTagAt(row, col)` dan nilai `Dictionary` bertipe `Variant`.
- **Bahaya `+` ambigu:** `Variant + Variant` bisa salah tafsir antara penjumlahan angka atau penyambungan string.
- **Aturan Wajib:**
  1. Selalu ekstrak tipe primitif secara eksplisit: `.IntegerValue`, `.StringValue`, `.BooleanValue`, dsb.
  2. Jika menyimpan instance Class (misal `Student` atau `Transaksi`), **cek dulu dengan `IsA`** sebelum melakukan type casting eksplisit:
     ```xojo
     Var tag As Variant = ListBox1.CellTagAt(row, 0)
     If tag IsA Course Then
       Var c As Course = Course(tag)
     End If
     ```

---

## 6. OOP, `Module`, Inheritance, & Custom Control (Bab 8 & Bab 13)

- **`Class`:** Blueprint objek; wajib diinstansiasi lewat `New`. Mendukung `Constructor(...)` dan `Destructor`, serta akses internal dengan `Self.Property`.
- **`Module`:** Wadah konstanta, properti, dan helper global **tanpa `New`** (eksistensinya otomatis hidup sepanjang aplikasi berjalan).
- **Inheritance (Bab 13):** Setel properti `Super` pada Class turunan (contoh: `Person` sebagai `Super` bagi `Student` dan `Teacher`). Gunakan `IsA` untuk memverifikasi hierarki kelas di runtime.
- **Membuat Custom Control (Contoh `HyperLabel`):**
  1. Drag kontrol bawaan (mis. `Label`) dari **Library** ke **Navigator** -> muncul `CustomLabel` -> ubah nama (mis. `HyperLabel`).
  2. Tambahkan properti custom (mis. `URL As String`).
  3. Klik kanan class kontrol -> pilih **Inspector Behavior** untuk mengekspos properti custom agar muncul langsung di panel **Inspector** ketika ditempel di Window.
  4. Implementasikan Event:
     - `Opening` (inisialisasi tampilan awal)
     - `MouseDown`: **wajib `Return True`** agar event `MouseUp` mau terpicu!
     - `MouseUp`: aksi klik (contoh: `System.GotoURL(URL)`)
     - `MouseEnter` / `MouseExit`: ubah `MouseCursor = System.Cursors.FingerPointer` / `System.Cursors.StandardPointer`.
  5. Kontrol dapat di-**Export** untuk dipakai ulang lintas proyek Xojo.

---

## 7. Desktop UI Controls, Windows, & Pola `Thread` + `Timer` (Bab 6, 7, 14)

### 7.1 `Me` vs `Self` & Control Locking
- **`Me`:** Mengacu ke kontrol/objek pemilik event tempat kode ditulis.
- **`Self`:** Mengacu ke `Window` (atau instance Class induk) tempat kontrol itu berada.
- **Control Locking (Inspector):** Kunci tepi `Left`, `Top`, `Right`, `Bottom` (ikon gembok/padlock) agar kontrol responsif ikut melebar/bergeser saat Window di-resize.

### 7.2 Properti `Window` & Multi-Window
- **Properti Penting:** `Name` vs `Title`, `Width`, `Height` (satuan *points*; buku menyarankan resolusi baseline aman `1024x768`), `MinimumWidth`/`MinimumHeight`, `MaximumWidth`/`MaximumHeight` (default `32000`), `Resizable`, `HasCloseButton`, `HasMinimizeButton`, `HasMaximizeButton`, dan Frame `Type` di Inspector.
- **Multi-Window (Bab 14):** Bedakan instansiasi eksplisit `Var w As New DetailWindow` (banyak instance terpisah) dengan pemanggilan implisit (`ListWindow.AddName(...)`), lalu tutup dengan `Self.Close`.

### 7.3 Katalog Kontrol Desktop Utama
- **Input Teks:**
  - `TextField`: `.Text`, `.SelectedText`, `.SelectionStart`, `.SelectionLength`, event `TextChanged`.
  - `TextArea`: `Styled`/`AllowStyledText`, `.SelectionBold`, `.SelectionItalic`, `.SelectionUnderline`, `.SelectionFontName`, `.SelectionFontSize`, `.SelectionTextColor`.
  - `PasswordField`: menyamarkan karakter sandi.
  - `ComboBox`: `AddRow`, `AddRowAt`, `RemoveAllRows`, event `TextChanged`.
  - `Label`: teks statis/dinamis.
- **Tombol:**
  - `DesktopButton` / `Button`: event `Pressed`; properti `Default` (dipicu `Enter`) dan `Cancel` (dipicu `Esc` / `Ctrl-.` / `Cmd-.`).
  - `BevelButton`: mendukung `ButtonStyle = ToggleButton` dengan `.Value` (`Boolean`).
  - `SegmentedButton`: event `Pressed(segmentIndex As Integer)`; akses segmen lewat `Me.SegmentAt(segmentIndex)` yang mengembalikan objek `Segment` (properti `.Title`).
- **Pilihan & Angka:**
  - `CheckBox`: `.Value`, event `ValueChanged`.
  - `RadioGroup`: isi lewat editor `Initial Value`, properti `Horizontal`, `.SelectedIndex`, `.SelectedItem` (selalu cek `<> Nil`). Setiap kelompok pilihan independen wajib diletakkan pada `RadioGroup` berbeda.
  - `Slider`: `MinimumValue`, `MaximumValue`, `Value`, `AllowLiveScrolling`, event `ValueChanged`.
  - `UpDownArrows`: event `UpPressed`, `DownPressed`.
  - `PopupMenu`: `AddRow`, `AddRowAt`, `RemoveRowAt`, `RemoveAllRows`, `RowCount`, `RowTextAt(i)`, `SelectedRowIndex`, `SelectedRowText`, event `SelectionChanged(item)` (contoh hal. 118 membaca `item.Text`).
- **`ListBox`:**
  - Properti: `ColumnCount` (indeks kolom mulai `0`), `HasHeader`, `InitialValue` (tab = pemisah kolom, newline = pemisah baris).
  - Method/State: `AddRow`, `AddRowAt`, `CellTextAt(row, col)`, `CellTagAt(row, col)`, `LastAddedRowIndex`, `RemoveAllRows`, `SelectedRowIndex` (`-1` jika belum dipilih), event `SelectionChanged` & `DoublePressed`.
- **Wadah, Gambar, & Browser:**
  - `GroupBox`: membingkai kontrol anak (border merah saat drag masuk).
  - `Canvas`: menggambar kustom di event `Paint(g As Graphics, areas() As Rect)` via `Canvas.Refresh`.
  - `TabPanel`: tab berpindah panel (`SelectedPanelIndex`, event `PanelChanged`).
  - `PagePanel`: multi-halaman **tanpa header tab**, dikendalikan kode via `SelectedPanelIndex` (ideal untuk wizard / tab navigasi kustom).
  - `ProgressBar` (`MaximumValue`, `Value`, `Indeterminate`), `ProgressWheel` (`Visible`).
  - `HTMLViewer`: `LoadURL(url)`, event `DocumentBegin(URL)`, `DocumentProgressChanged(URL, percentageComplete)`, `TitleChanged(newTitle)`, `DocumentComplete(URL)`.

### 7.4 Pola Konkurensi Wajib: `Thread` + `Timer` (Bab 14, hal. 244–249)
- **Aturan Keras OS & Xojo:** Kode di dalam **`Thread.Run` DILARANG memodifikasi elemen UI secara langsung**!
- **Pola yang Benar:**
  1. `Thread` menjalankan pekerjaan berat/jaringan di latar belakang dan hanya menulis angka/status ke properti milik `Window` (mis. `Self.ProgressValue`).
  2. `Timer` (kontrol non-visual di Shelf; atur `Period` dalam ms dan `RunModes.Multiple`) membaca properti tersebut di event `Action` lalu memperbarui `ProgressBar` / `Label` / `ListBox` di main UI thread.
  3. Saat pekerjaan selesai, hentikan Timer dengan `RunMode = Timer.RunModes.Off` (mode lain: `Single`, `Multiple`).
- **Acak Angka:** `System.Random.InRange(min, max)`.

---

## 8. File I/O, Grafis HiDPI, & Printing (Bab 9 & Bab 10)

### 8.1 `FolderItem`, Dialog File, & `FileTypeGroup`
- **`FileTypeGroup`:** Definisikan tipe MIME (mis. `ImageFiles` berisi `image/jpeg`, `image/png`) lalu pasang pada dialog: `d.Filter = ImageFiles.All`.
- **`FolderItem`:**
  - Properti & navigasi: `Name`, `CreationDateTime`, `ModificationDateTime`, `IsWriteable`, `Length`, `IsFolder`, `Exists`, `Child("nama")`, `ChildAt(idx)`, `Parent`.
  - *Catatan `FolderItem.Count` (hal. 161):* Properti `Count` di Xojo menyertakan item ke-0 (folder itu sendiri) dalam hitungan/indeksasinya—waspadai off-by-one saat iterasi anak folder.
  - Lokasi standar lintas OS: `SpecialFolder.ApplicationData.Child("namafile")`
    - Windows: `\Users\<user>\AppData\Roaming\`
    - macOS: `~/Library/Application Support/`
    - Linux: `~/`
- **Dialog File (`FolderItemDialog`):** `OpenFileDialog`, `SaveFileDialog`, `SelectFolderDialog`. Memanggil `.ShowModal` mengembalikan `FolderItem` atau `Nil` jika user menekan Cancel.

### 8.2 Streams & RTF
- **`BinaryStream.Open(f)`:** `.Read(bytes)`, `.Length`, `.Close`.
- **`TextInputStream.Open(f)`:** `.ReadAll`, `.ReadLine`, `.Read`, `.EndOfFile`, `.Close`.
- **`TextOutputStream.Create(f)`:** `.Write`, `.WriteLine`, `.Delimiter`, `.Close`.
- **Trik `Rectangle` Clickable (Bab 9):** Sama seperti custom label, kembalikan `True` di event `MouseDown` agar `MouseUp` bekerja.
- **Styled RTF:** Simpan/muat teks berformat lewat `EditingField.StyledText.RTFData` dengan `TextOutputStream` / `TextInputStream`.

### 8.3 `Picture`, `Graphics`, & HiDPI / Retina (Bab 10)
- **HiDPI:** Aktifkan `Supports Retina / HiDPI = ON` di `Shared Build Settings`.
- **Offscreen Drawing:** Gunakan `Self.BitmapForCaching(w, h)` alih-alih `New Picture(w, h)` agar hasil gambar tajam di layar HiDPI/Retina.
- **Membuka & Menyimpan Gambar:**
  - `Var f As FolderItem = FolderItem.ShowOpenFileDialog("")`
  - `Var pic As Picture = Picture.Open(f)` (cek `If pic <> Nil Then`)
  - Tampilkan di `ImageViewer.Image = pic` atau gambar di `Canvas.Paint` (picu gambar ulang dengan `Canvas.Refresh`):
    - `g.DrawPicture(pic, x, y)`
    - Versi 9 parameter (scale/crop): `g.DrawPicture(pic, x, y, destW, destH, srcX, srcY, srcW, srcH)`
  - Simpan: `MyPic.Save(f, Picture.Formats.JPEG)`.
- **Operasi `Graphics`:** `DrawingColor`, `PenSize`, `Bold`, `Italic`, `Underline`, `FontName`, `FontSize`, `DrawText(txt, x, y, widthWrap)`, `DrawRectangle`, `FillRectangle`, `DrawOval`, `FillOval`.

### 8.4 Printing & Peringatan Kritis Windows (Bab 10, hal. 190–194)
- **Pola Print Standar:**
  ```xojo
  Var ps As New PrinterSetup
  Var g As Graphics = ps.ShowPrinterDialog
  If g <> Nil Then
    ' Gambar dengan posisi relatif memakai yOffset, g.Width, dan g.Height
    ' Pindah halaman baru bila penuh: g.NextPage
  End If
  ```
- **PERINGATAN KHUSUS WINDOWS (hal. 193):**  
  `StyledTextPrinter` (`TextArea.StyledTextPrinter(g, g.Width)`) **TIDAK DIDUKUNG di Windows!**  
  Di Windows, gambar teks secara manual dengan `Graphics.DrawText` / `DrawPicture`, atau gunakan cetak RAW ESC/POS untuk printer struk kasir.

---

## 9. Jaringan (`URLConnection`, `TCPSocket`, Email) & SQLite (Bab 11 & Bab 12)

### 9.1 Networking Dasar & HTTP (`URLConnection`)
- Port `0–1023` bersifat reserved; pahami perbedaan IPv4, IPv6, dan DNS.
- **`TCPSocket`** (turunan `SocketCore`, non-visual di Shelf): `.Address`, `.Port`, `.Connect`, `.Write`, event `Connected`, `SendProgress(BytesSent)`.
- **`EasyTCPSocket`:** Protokol pesan kustom antar aplikasi Xojo-ke-Xojo.
- **`URLConnection`** (standar HTTP/HTTPS; macOS mewajibkan HTTPS):
  - Kirim request asinkron: `.Send("GET", url)` (dan `.SetRequestContent` + `.Send("POST", url)` untuk payload JSON).
  - Event hasil: `ContentReceived(URL As String, HTTPStatus As Integer, Headers As InternetHeaders, Content As String)`.
  - Event gagal: `Error(e As RuntimeException)`.
- **`SMTPSecureSocket`:** Tambahkan `TCPSocket` lalu ubah `Super` menjadi `SMTPSecureSocket`. Gunakan `EmailMessage` (`AddRecipient`, `Subject`, `BodyPlainText`, `FromAddress`), masukkan ke `.Messages.Add(m)`, atur `.SSLConnectionType`, `.SMTPConnectionType`, `.SSLEnabled`, panggil `.SendMail`, dan tangani event `MessageSent(Email)`, `MailSent`, `ServerError(ErrorMessage)`.

### 9.2 `SQLiteDatabase` & SQL di Xojo 2024 (Bab 12)
- **Setup & Koneksi:**
  ```xojo
  Var dbFile As FolderItem = SpecialFolder.ApplicationData.Child("app_data.sqlite")
  Var db As New SQLiteDatabase
  db.DatabaseFile = dbFile

  Try
    If dbFile.Exists Then
      db.Connect
    Else
      db.CreateDatabase
    End If
  Catch err As DatabaseException
    MessageBox("DB Error: " + err.Message)
  End Try
  ```
- **Menjalankan Query & Membaca `RowSet`:**
  ```xojo
  Try
    Var rs As RowSet = db.SelectSQL("SELECT id, nama FROM siswa WHERE kelas = ? ORDER BY nama", "1A")
    While Not rs.AfterLastRow
      ListBox1.AddRow(rs.Column("id").IntegerValue.ToString, rs.Column("nama").StringValue)
      rs.MoveToNextRow
    Wend
    rs.Close
  Catch err As DatabaseException
    MessageBox(err.Message)
  End Try
  ```
- **Insert dengan `DatabaseRow` atau `ExecuteSQL`:**
  ```xojo
  Var row As New DatabaseRow
  row.Column("nama") = "Aisyah"
  db.AddRow("siswa", row)
  ```
- **Pemetaan Tipe DB <-> Xojo (di buku):**
  - `VARCHAR` / `TEXT` -> `String`
  - `INTEGER` -> `Integer`
  - `DATE` -> `DateTime` (format SQL standar ISO `YYYY-MM-DD`)
  - `DOUBLE` -> `Double`
  - `BOOLEAN` -> `Boolean`
- **Praktik Wajib SQL:**
  - Hindari `SELECT *` di aplikasi produksi; sebutkan kolom eksplisit.
  - Buku menunjukkan contoh escape dasar `SQLify` (`ReplaceAll("'", "''")`), tetapi untuk produksi modern **selalu gunakan parameterized binding `?`** di `SelectSQL` / `ExecuteSQL` untuk mencegah SQL Injection dan masalah tanda petik.

---

## 10. Error Handling & Catatan Mobile (Bab 14 & Bab 15)

### 10.1 Exception Handling
- Kombinasikan *defensive coding* (cek `Nil`, cek rentang indeks) dengan `Try ... Catch`:
  - `NilObjectException`
  - `OutOfBoundsException` (sering dapat dihindari dengan `For Each`)
  - `OutOfMemoryException`
  - `KeyNotFoundException` (`Dictionary`)
  - `DatabaseException` (`SQLiteDatabase` / DB engine lain)

### 10.2 Catatan Lintas Platform: iOS vs Android (Bab 15)
- **Umum Mobile:** Tidak ada event mouse (`MouseEnter`, dll.); fokus pada tata letak mobile dan kontrol sentuh.
- **iOS:** Membutuhkan Mac + Xcode + iOS Simulator, `iPhoneLayout`/`iPadLayout`, `Screen`, `iOSMobileTable`, dan Bundle ID format reverse DNS (`com.domain.app`).
- **Android (Xojo 2024):**
  - Android Studio wajib ditutup saat menjalankan proyek dari IDE Xojo.
  - `MobileScreen` berjalan implisit tanpa `New`; memakai control locking, `AndroidMobileTable`, `MobileTabPanel`, `Theme Color Name`, `Tasks() As Pair` (akses `.Left`), serta opsi *Optimization* / *Obfuscation* saat build.
  - **Batasan Transpiler Android:** Hanya mendukung `Int64` dan `Double`; semua `Thread` punya prioritas yang sama dan tidak mendukung pause/resume; belum mendukung `XMLDocument`, `PDFDocument`, notifikasi lokal/push bawaan tertentu, maupun `MobileChart`.

---

## 11. Delapan Prinsip Rekayasa (*The Rulebook*, Bab 16)

1. **Solve Problems & Add Value:** Gali akar kebutuhan pengguna lewat pertanyaan mendalam sebelum menulis kode.
2. **DRY — *Rule of Three*:** Jika logika yang sama muncul 3 kali, ekstrak menjadi method/helper; hindari pola WET (*Write Everything Twice*).
3. **User Data Is Sacred:** Jangan pernah menghapus data pengguna tanpa alasan sah, izin eksplisit, dialog konfirmasi/batal yang jelas, serta mekanisme *undo* / arsip.
4. **Principle of Least Astonishment & KISS:** Desain antarmuka dan perilaku untuk 80% alur utama agar tidak membingungkan pengguna.
5. **It's Always Your Fault:** Salah input pengguna adalah tanggung jawab developer — cegah secara proaktif lewat filter karakter `KeyDown` + `Asc`, komponen pemilih (`PopupMenu`/`RadioGroup`), dan validasi awal.
6. **Plan for the Future:** Beri nama variabel/method yang jelas dan hindari asumsi kaku yang sulit diubah kelak.
7. **Get It Working First:** Buat **Spec + Roadmap** dulu; hindari *premature optimization* dan *feature creep*.
8. **Documentation & Simple Intuitive UX:** Kode mudah dibaca tim dan layar aplikasi menjelaskan dirinya sendiri tanpa manual tebal.

---

## 12. Checklist Penerapan untuk Client Desktop **SIAAP**

Berdasarkan arsitektur [ARSITEKTUR_SISTEM.md](file:///c:/Users/eLMA-BEK/Documents/PROYEK/SISTEM%20INFORMASI%20KEUNGAN%20SD%20KREATIF%20CENDEKIA/ARSITEKTUR_SISTEM.md) dan skema lokal [database_sqlite.sql](file:///c:/Users/eLMA-BEK/Documents/PROYEK/SISTEM%20INFORMASI%20KEUNGAN%20SD%20KREATIF%20CENDEKIA/database_sqlite.sql), berikut aturan teknis saat menulis kode Xojo untuk SIAAP (termasuk perbaikan dibanding gaya API 1.0 yang masih terlihat di referensi proyek `QiOS/xojo`):

1. **Full Xojo 2024 API 2.0:**
   - Wajib pakai `Var` (bukan `Dim`), `DesktopButton` (`Pressed`), `RowSet`, `SelectSQL`/`ExecuteSQL`, `DateTime.Now`, dan `MessageBox` / `MessageDialog`.
2. **Keamanan Uang & Nominal Rupiah:**
   - **Jangan pakai `Double`** untuk menyimpan atau memformat nominal uang (berbeda dari helper `FormatRupiah(value As Double)` di proyek lama). Gunakan **`Currency`** atau **`Int64` (rupiah utuh)** agar perhitungan SPP, infak, dan cicilan bebas cacat pembulatan floating-point.
3. **SQLite Lokal WAL & Keamanan Query:**
   - Simpan berkas SQLite di lokasi writable seperti `SpecialFolder.ApplicationData` (atau subfolder data aplikasi yang terjamin izin tulisnya).
   - Aktifkan pragma wajib setiap kali koneksi dibuka:
     ```xojo
     db.ExecuteSQL("PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")
     ```
   - Gunakan **parameter binding `?`** pada `SelectSQL` / `ExecuteSQL` (jangan penggabungan string manual) dan bungkus dalam `Try ... Catch err As DatabaseException`.
4. **Sinkronisasi Offline-First Dinamis (`Thread` + `Timer` + `URLConnection`):**
   - Host server baca dinamis dari konfigurasi lokal (`Pengaturan Server/Host` -> Cek Host -> Simpan), **tidak pernah di-hardcode** ke IP pengembangan (`100.88.230.65`).
   - Kirim antrean `sync_outbox` lewat **`URLConnection`** di dalam **`Thread`** atau event asinkron `URLConnection`, lalu update badge status sinkronisasi / `ProgressBar` hanya melalui **`Timer`** di UI thread (mengikuti larangan Bab 14 soal akses UI dari `Thread`).
5. **Cetak Struk di Windows (Thermal USB & Bluetooth):**
   - Karena **`StyledTextPrinter` tidak didukung di Windows** (Bab 10, hal. 193), cetak laporan/kwitansi memakai `PrinterSetup.ShowPrinterDialog` + `Graphics.DrawText`/`DrawPicture`, dan untuk struk thermal kasir TU gunakan jalur RAW ESC/POS (`SerialConnection` COM Bluetooth atau Win32 `winspool.drv` USB RAW sesuai rancangan arsitektur SIAAP).
6. **Penerapan *The Rulebook* untuk Kasir TU (Bu Ida & Bu Nia):**
   - **Data Keuangan Suci:** Transaksi tersimpan langsung ke SQLite lokal + `sync_outbox`; pembatalan hanya via *void* berizin/audit, bukan *hard delete*.
   - **Anti-Salah Input:** Filter nominal dengan event `KeyDown` + `Asc`, pilih jenis pembayaran & metode (Tunai / Transfer dengan catatan bukti) lewat `PopupMenu` / `RadioGroup` yang terisi dinamis dari master lokal, serta validasi saldo sebelum simpan.
