use crate::auth::{base_context, current_user, render_html};
use crate::branding::load_branding;
use crate::pembayaran::nama_bulan_id;
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use chrono::Local;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Image, Workbook};
use serde::{Deserialize, Serialize};
use sqlx::Row;

async fn fetch_signatories(state: &AppState) -> (Option<(String, String, String)>, Option<(String, String, String)>) {
    let mut out = (None, None);
    for (idx, role_name) in ["kepsek", "ketua_yayasan"].iter().enumerate() {
        let row = sqlx::query(
            "SELECT nama_lengkap, COALESCE(jabatan, '') AS jabatan, COALESCE(nip_niy, '') AS nip_niy \
             FROM users WHERE role = ? AND is_active = 1 AND deleted_at IS NULL \
             ORDER BY is_default_signatory DESC, id ASC LIMIT 1",
        )
        .bind(role_name)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();
        if let Some(r) = row {
            let tup = (
                r.try_get::<String, _>("nama_lengkap").unwrap_or_default(),
                r.try_get::<String, _>("jabatan").unwrap_or_default(),
                r.try_get::<String, _>("nip_niy").unwrap_or_default(),
            );
            if idx == 0 {
                out.0 = Some(tup);
            } else {
                out.1 = Some(tup);
            }
        }
    }
    out
}

fn xlsx_response(bytes: Vec<u8>, filename: &str) -> Response {
    let mut resp = Response::new(Body::from(bytes));
    let headers = resp.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    );
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", filename)) {
        headers.insert(header::CONTENT_DISPOSITION, v);
    }
    resp
}

/// Ekspor RKAS & Bagan Akun COA ke Excel (.xlsx) resmi dengan kop surat, logo, format Rupiah, rumus SUM, & blok TTD dinamis
pub async fn export_rkas_xlsx(State(state): State<AppState>, jar: CookieJar) -> Response {
    if current_user(&state, &jar).await.is_none() {
        return Redirect::to(&state.url_path("/login")).into_response();
    }

    let branding = load_branding(&state, None).await;
    let (kepsek, ketua_yayasan) = fetch_signatories(&state).await;

    let active_ta: Option<(u32, String)> = sqlx::query(
        "SELECT id, nama FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, tanggal_mulai DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()
    .map(|r| (r.try_get("id").unwrap_or(0), r.try_get("nama").unwrap_or_default()));

    let (ta_id, ta_nama) = active_ta.unwrap_or((0, "Tahun Berjalan".to_string()));

    let rows = sqlx::query(
        "SELECT c.kode_akun, c.nama_akun, c.tipe, c.level, c.is_header, \
                COALESCE(CAST(r.pagu_anggaran AS DOUBLE), 0) AS pagu_anggaran, \
                COALESCE(r.mode_kontrol, 'PERINGATAN') AS mode_kontrol \
         FROM coa_accounts c \
         LEFT JOIN rkas_anggaran r ON r.coa_id = c.id AND r.tahun_ajaran_id = ? \
         WHERE c.deleted_at IS NULL ORDER BY c.kode_akun",
    )
    .bind(ta_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    let _ = ws.set_name("RKAS_COA");

    // Sisipkan logo sekolah jika ada
    if let Some(ref logo_rel) = branding.logo_path {
        let logo_full = state.config.static_dir.join(logo_rel.trim_start_matches('/'));
        if let Ok(img) = Image::new(&logo_full) {
            let _ = ws.insert_image(0, 0, &img.set_scale_height(0.35).set_scale_width(0.35));
        }
    }

    let fmt_title = Format::new().set_bold().set_font_size(14).set_align(FormatAlign::Center);
    let fmt_sub = Format::new().set_font_size(10).set_align(FormatAlign::Center);
    let fmt_header = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x0F172A))
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let fmt_text = Format::new().set_border(FormatBorder::Thin).set_num_format("@");
    let fmt_rupiah = Format::new()
        .set_border(FormatBorder::Thin)
        .set_num_format("\"Rp \"#,##0");
    let fmt_total_label = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xECFDF5))
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right);
    let fmt_total_rp = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xECFDF5))
        .set_border(FormatBorder::Thin)
        .set_num_format("\"Rp \"#,##0");
    let fmt_sig = Format::new().set_align(FormatAlign::Center);
    let fmt_sig_bold = Format::new().set_bold().set_underline(rust_xlsxwriter::FormatUnderline::Single).set_align(FormatAlign::Center);

    let _ = ws.merge_range(0, 0, 0, 5, &format!("LAPORAN BAGAN AKUN (COA) & PAGU RKAS — {}", branding.instansi.to_uppercase()), &fmt_title);
    let _ = ws.merge_range(1, 0, 1, 5, &format!("{} · Periode: {} · Dicetak: {}", branding.full_name, ta_nama, crate::state::tanggal_id_sekarang(true)), &fmt_sub);

    // Freeze header tabel
    let _ = ws.set_freeze_panes(4, 0);

    let headers = ["No", "Kode Akun", "Nama Akun", "Tipe", "Mode Kontrol", "Pagu Anggaran"];
    for (c, h) in headers.iter().enumerate() {
        let _ = ws.write_string_with_format(3, c as u16, *h, &fmt_header);
    }

    let start_row: u32 = 4;
    let mut cur_row = start_row;
    for (idx, r) in rows.iter().enumerate() {
        let kode: String = r.try_get("kode_akun").unwrap_or_default();
        let nama: String = r.try_get("nama_akun").unwrap_or_default();
        let tipe: String = r.try_get("tipe").unwrap_or_default();
        let mode: String = r.try_get("mode_kontrol").unwrap_or_default();
        let pagu: f64 = r.try_get("pagu_anggaran").unwrap_or(0.0);

        let _ = ws.write_number_with_format(cur_row, 0, (idx + 1) as f64, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 1, &kode, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 2, &nama, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 3, &tipe, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 4, &mode, &fmt_text);
        let _ = ws.write_number_with_format(cur_row, 5, pagu, &fmt_rupiah);
        cur_row += 1;
    }

    // Baris Total dengan Rumus SUM Aktif
    let _ = ws.merge_range(cur_row, 0, cur_row, 4, "TOTAL PAGU ANGGARAN RKAS", &fmt_total_label);
    if cur_row > start_row {
        let formula = format!("=SUM(F{}:F{})", start_row + 1, cur_row);
        let _ = ws.write_formula_with_format(cur_row, 5, formula.as_str(), &fmt_total_rp);
    } else {
        let _ = ws.write_number_with_format(cur_row, 5, 0.0, &fmt_total_rp);
    }

    // Blok Tanda Tangan Dinamis (Ketua Yayasan & Kepala Sekolah)
    let sig_row = cur_row + 3;
    let kota = if branding.kota_cetak.is_empty() { "Palangka Raya" } else { &branding.kota_cetak };
    let _ = ws.merge_range(sig_row - 1, 3, sig_row - 1, 5, &format!("{}, {}", kota, crate::state::tanggal_id_sekarang(false)), &fmt_sig);

    let (ys_nama, ys_jab, ys_nip) = ketua_yayasan.unwrap_or_else(|| ("(Belum diatur)".to_string(), "Ketua Yayasan".to_string(), String::new()));
    let (ks_nama, ks_jab, ks_nip) = kepsek.unwrap_or_else(|| ("(Belum diatur)".to_string(), "Kepala Sekolah".to_string(), String::new()));

    let _ = ws.merge_range(sig_row, 0, sig_row, 2, "Mengetahui,", &fmt_sig);
    let _ = ws.merge_range(sig_row + 1, 0, sig_row + 1, 2, if ys_jab.is_empty() { "Ketua Yayasan" } else { &ys_jab }, &fmt_sig);
    let _ = ws.merge_range(sig_row + 5, 0, sig_row + 5, 2, &ys_nama, &fmt_sig_bold);
    if !ys_nip.is_empty() {
        let _ = ws.merge_range(sig_row + 6, 0, sig_row + 6, 2, &format!("NIY/NIP: {}", ys_nip), &fmt_sig);
    }

    let _ = ws.merge_range(sig_row, 3, sig_row, 5, "Menyetujui,", &fmt_sig);
    let _ = ws.merge_range(sig_row + 1, 3, sig_row + 1, 5, if ks_jab.is_empty() { "Kepala Sekolah" } else { &ks_jab }, &fmt_sig);
    let _ = ws.merge_range(sig_row + 5, 3, sig_row + 5, 5, &ks_nama, &fmt_sig_bold);
    if !ks_nip.is_empty() {
        let _ = ws.merge_range(sig_row + 6, 3, sig_row + 6, 5, &format!("NIY/NIP: {}", ks_nip), &fmt_sig);
    }

    ws.autofit();

    match wb.save_to_buffer() {
        Ok(buf) => xlsx_response(buf, &format!("SIAAP_RKAS_COA_{}.xlsx", Local::now().format("%Y%m%d"))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Gagal membuat Excel: {}", e)).into_response(),
    }
}

/// Ekspor Data Siswa / Template Impor Excel (.xlsx) rapi (format teks untuk NIS/NISN/HP agar nol tidak hilang)
pub async fn export_siswa_xlsx(State(state): State<AppState>, jar: CookieJar) -> Response {
    if current_user(&state, &jar).await.is_none() {
        return Redirect::to(&state.url_path("/login")).into_response();
    }

    let rows = sqlx::query(
        "SELECT COALESCE(nis, '') AS nis, COALESCE(nisn, '') AS nisn, nama_lengkap, \
                COALESCE(nama_wali, '') AS nama_wali, COALESCE(hp_wali, '') AS hp_wali, status, \
                CAST(COALESCE(is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk \
         FROM siswa WHERE deleted_at IS NULL ORDER BY nama_lengkap",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    let _ = ws.set_name("Data_Siswa");

    let fmt_header = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x059669))
        .set_border(FormatBorder::Thin);
    let fmt_text = Format::new().set_border(FormatBorder::Thin).set_num_format("@");

    let cols = ["NIS", "NISN", "Nama Lengkap", "Nama Wali", "HP Wali", "Status", "Alumni TK"];
    for (c, h) in cols.iter().enumerate() {
        let _ = ws.write_string_with_format(0, c as u16, *h, &fmt_header);
    }
    let _ = ws.set_freeze_panes(1, 0);

    for (idx, r) in rows.iter().enumerate() {
        let row_num = (idx + 1) as u32;
        let is_alumni = r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0;
        let _ = ws.write_string_with_format(row_num, 0, &r.try_get::<String, _>("nis").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 1, &r.try_get::<String, _>("nisn").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 2, &r.try_get::<String, _>("nama_lengkap").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 3, &r.try_get::<String, _>("nama_wali").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 4, &r.try_get::<String, _>("hp_wali").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 5, &r.try_get::<String, _>("status").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 6, if is_alumni { "YA" } else { "TIDAK" }, &fmt_text);
    }

    ws.autofit();

    match wb.save_to_buffer() {
        Ok(buf) => xlsx_response(buf, &format!("SIAAP_Data_Siswa_{}.xlsx", Local::now().format("%Y%m%d"))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Gagal membuat Excel Siswa: {}", e)).into_response(),
    }
}

#[derive(Serialize)]
struct PrintCoaRow {
    kode_akun: String,
    nama_akun: String,
    tipe: String,
    pagu_anggaran: f64,
}

/// Halaman Laporan RKAS Print-Ready (A4 @media print -> PDF resmi 1-klik dari browser, nol beban RAM Pi)
pub async fn print_rkas_report(State(state): State<AppState>, jar: CookieJar) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    let mut ctx = base_context(&state, Some(&user), "laporan", None).await;
    let (kepsek, ketua_yayasan) = fetch_signatories(&state).await;

    let active_ta: Option<(u32, String)> = sqlx::query(
        "SELECT id, nama FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, tanggal_mulai DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()
    .map(|r| (r.try_get("id").unwrap_or(0), r.try_get("nama").unwrap_or_default()));

    let (ta_id, ta_nama) = active_ta.unwrap_or((0, "Tahun Berjalan".to_string()));
    let rows = sqlx::query(
        "SELECT c.kode_akun, c.nama_akun, c.tipe, COALESCE(CAST(r.pagu_anggaran AS DOUBLE), 0) AS pagu_anggaran \
         FROM coa_accounts c \
         LEFT JOIN rkas_anggaran r ON r.coa_id = c.id AND r.tahun_ajaran_id = ? \
         WHERE c.deleted_at IS NULL ORDER BY c.kode_akun",
    )
    .bind(ta_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let coas: Vec<PrintCoaRow> = rows
        .into_iter()
        .map(|r| PrintCoaRow {
            kode_akun: r.try_get("kode_akun").unwrap_or_default(),
            nama_akun: r.try_get("nama_akun").unwrap_or_default(),
            tipe: r.try_get("tipe").unwrap_or_default(),
            pagu_anggaran: r.try_get("pagu_anggaran").unwrap_or(0.0),
        })
        .collect();
    let total_pagu: f64 = coas.iter().map(|c| c.pagu_anggaran).sum();

    ctx.insert("ta_nama", &ta_nama);
    ctx.insert("coas", &coas);
    ctx.insert("total_pagu", &total_pagu);
    ctx.insert("tanggal_cetak", &crate::state::tanggal_id_sekarang(false));
    ctx.insert("kepsek", &kepsek);
    ctx.insert("ketua_yayasan", &ketua_yayasan);

    render_html(&state, "laporan/rkas_print.html", &ctx)
}

// =========================================================================
// LAPORAN PEMBAYARAN SPP & TUNGGAKAN SISWA (WEB, EXCEL .XLSX, & PRINT PDF)
// =========================================================================

#[derive(Deserialize)]
pub struct LaporanSppFilter {
    pub status: Option<String>,
}

#[derive(Serialize)]
struct LaporanSppRow {
    nomor_tagihan: String,
    siswa_nama: String,
    siswa_nis: String,
    kelas_nama: String,
    is_alumni_tk: bool,
    jenis_nama: String,
    periode_label: String,
    nominal_awal: f64,
    diskon_snapshot: f64,
    nominal_netto: f64,
    total_terbayar: f64,
    sisa_tagihan: f64,
    status: String,
}

async fn fetch_laporan_spp(state: &AppState, status_filter: &str) -> Vec<LaporanSppRow> {
    let rows = sqlx::query(
        "SELECT t.nomor_tagihan, s.nama_lengkap, COALESCE(s.nis, '-') AS nis, \
                COALESCE(k.nama_kelas, '-') AS kelas_nama, CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk, \
                t.nama_item_snapshot, t.periode_bulan, t.periode_tahun, \
                CAST(t.nominal_awal AS DOUBLE) AS nominal_awal, \
                CAST(t.diskon_snapshot AS DOUBLE) AS diskon_snapshot, \
                CAST(t.nominal_netto AS DOUBLE) AS nominal_netto, \
                CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, t.status \
         FROM tagihan_siswa t \
         JOIN siswa s ON s.id = t.siswa_id \
         LEFT JOIN kelas k ON k.id = s.kelas_id \
         WHERE t.status <> 'VOID' \
           AND (? = 'ALL' OR (? = 'TUNGGAKAN' AND t.status IN ('UNPAID', 'PARTIAL')) OR t.status = ?) \
         ORDER BY k.tingkat ASC, k.nama_kelas ASC, s.nama_lengkap ASC, t.id DESC",
    )
    .bind(status_filter)
    .bind(status_filter)
    .bind(status_filter)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|r| {
            let p_bln: Option<u8> = r.try_get("periode_bulan").ok().flatten();
            let p_thn: Option<u16> = r.try_get("periode_tahun").ok().flatten();
            let periode_label = match (p_bln, p_thn) {
                (Some(b), Some(y)) if (1..=12).contains(&b) => format!("{} {}", nama_bulan_id(b), y),
                (_, Some(y)) => format!("Tahun {}", y),
                _ => "Sekali Bayar".to_string(),
            };
            LaporanSppRow {
                nomor_tagihan: r.try_get("nomor_tagihan").unwrap_or_default(),
                siswa_nama: r.try_get("nama_lengkap").unwrap_or_default(),
                siswa_nis: r.try_get("nis").unwrap_or_default(),
                kelas_nama: r.try_get("kelas_nama").unwrap_or_default(),
                is_alumni_tk: r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0,
                jenis_nama: r.try_get("nama_item_snapshot").unwrap_or_default(),
                periode_label,
                nominal_awal: r.try_get("nominal_awal").unwrap_or(0.0),
                diskon_snapshot: r.try_get("diskon_snapshot").unwrap_or(0.0),
                nominal_netto: r.try_get("nominal_netto").unwrap_or(0.0),
                total_terbayar: r.try_get("total_terbayar").unwrap_or(0.0),
                sisa_tagihan: r.try_get("sisa_tagihan").unwrap_or(0.0),
                status: r.try_get("status").unwrap_or_default(),
            }
        })
        .collect()
}

pub async fn laporan_pembayaran_index(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(filter): Query<LaporanSppFilter>,
) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    let mut ctx = base_context(&state, Some(&user), "laporan", None).await;
    let st = filter.status.as_deref().unwrap_or("ALL").to_uppercase();
    let items = fetch_laporan_spp(&state, &st).await;

    let sum_diskon: f64 = items.iter().map(|i| i.diskon_snapshot).sum();
    let sum_netto: f64 = items.iter().map(|i| i.nominal_netto).sum();
    let sum_bayar: f64 = items.iter().map(|i| i.total_terbayar).sum();
    let sum_sisa: f64 = items.iter().map(|i| i.sisa_tagihan).sum();

    ctx.insert("items", &items);
    ctx.insert("filter_status", &st);
    ctx.insert("sum_diskon", &sum_diskon);
    ctx.insert("sum_netto", &sum_netto);
    ctx.insert("sum_bayar", &sum_bayar);
    ctx.insert("sum_sisa", &sum_sisa);

    render_html(&state, "laporan/pembayaran.html", &ctx).into_response()
}

pub async fn print_pembayaran_report(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(filter): Query<LaporanSppFilter>,
) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    let mut ctx = base_context(&state, Some(&user), "laporan", None).await;
    let st = filter.status.as_deref().unwrap_or("ALL").to_uppercase();
    let items = fetch_laporan_spp(&state, &st).await;
    let (kepsek, ketua_yayasan) = fetch_signatories(&state).await;

    let sum_diskon: f64 = items.iter().map(|i| i.diskon_snapshot).sum();
    let sum_netto: f64 = items.iter().map(|i| i.nominal_netto).sum();
    let sum_bayar: f64 = items.iter().map(|i| i.total_terbayar).sum();
    let sum_sisa: f64 = items.iter().map(|i| i.sisa_tagihan).sum();

    let judul_filter = match st.as_str() {
        "TUNGGAKAN" => "Daftar Tunggakan & Cicilan Belum Lunas",
        "PAID" => "Rekap Pembayaran Lunas",
        "PARTIAL" => "Rekap Pembayaran Cicilan",
        "UNPAID" => "Daftar Tagihan Belum Dibayar",
        _ => "Rekap Seluruh Pembayaran & Tagihan Siswa",
    };

    ctx.insert("items", &items);
    ctx.insert("judul_filter", &judul_filter);
    ctx.insert("sum_diskon", &sum_diskon);
    ctx.insert("sum_netto", &sum_netto);
    ctx.insert("sum_bayar", &sum_bayar);
    ctx.insert("sum_sisa", &sum_sisa);
    ctx.insert("tanggal_cetak", &crate::state::tanggal_id_sekarang(false));
    ctx.insert("kepsek", &kepsek);
    ctx.insert("ketua_yayasan", &ketua_yayasan);

    render_html(&state, "laporan/pembayaran_print.html", &ctx).into_response()
}

pub async fn export_pembayaran_xlsx(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(filter): Query<LaporanSppFilter>,
) -> Response {
    if current_user(&state, &jar).await.is_none() {
        return Redirect::to(&state.url_path("/login")).into_response();
    }

    let st = filter.status.as_deref().unwrap_or("ALL").to_uppercase();
    let items = fetch_laporan_spp(&state, &st).await;
    let branding = load_branding(&state, None).await;
    let (kepsek, ketua_yayasan) = fetch_signatories(&state).await;

    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    let _ = ws.set_name("Laporan_Pembayaran_SPP");

    if let Some(ref logo_rel) = branding.logo_path {
        let logo_full = state.config.static_dir.join(logo_rel.trim_start_matches('/'));
        if let Ok(img) = Image::new(&logo_full) {
            let _ = ws.insert_image(0, 0, &img.set_scale_height(0.32).set_scale_width(0.32));
        }
    }

    let fmt_title = Format::new().set_bold().set_font_size(14).set_align(FormatAlign::Center);
    let fmt_sub = Format::new().set_font_size(10).set_align(FormatAlign::Center);
    let fmt_header = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x059669))
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let fmt_text = Format::new().set_border(FormatBorder::Thin).set_num_format("@");
    let fmt_rp = Format::new().set_border(FormatBorder::Thin).set_num_format("\"Rp \"#,##0");
    let fmt_tot_lbl = Format::new().set_bold().set_background_color(Color::RGB(0xECFDF5)).set_border(FormatBorder::Thin).set_align(FormatAlign::Right);
    let fmt_tot_rp = Format::new().set_bold().set_background_color(Color::RGB(0xECFDF5)).set_border(FormatBorder::Thin).set_num_format("\"Rp \"#,##0");
    let fmt_sig = Format::new().set_align(FormatAlign::Center);
    let fmt_sig_bold = Format::new().set_bold().set_underline(rust_xlsxwriter::FormatUnderline::Single).set_align(FormatAlign::Center);

    let _ = ws.merge_range(0, 0, 0, 10, &format!("LAPORAN PEMBAYARAN SPP & TAGIHAN SISWA — {}", branding.instansi.to_uppercase()), &fmt_title);
    let _ = ws.merge_range(1, 0, 1, 10, &format!("{} · Filter: {} · Dicetak: {}", branding.full_name, st, crate::state::tanggal_id_sekarang(true)), &fmt_sub);
    let _ = ws.set_freeze_panes(4, 0);

    let headers = [
        "No", "NIS", "Nama Siswa", "Kelas", "Alumni TK", "Jenis Pembayaran", "Periode",
        "Potongan Alumni TK", "Total Tagihan", "Sudah Dibayar", "Sisa Tagihan",
    ];
    for (c, h) in headers.iter().enumerate() {
        let _ = ws.write_string_with_format(3, c as u16, *h, &fmt_header);
    }

    let start_row: u32 = 4;
    let mut cur_row = start_row;
    for (idx, it) in items.iter().enumerate() {
        let _ = ws.write_number_with_format(cur_row, 0, (idx + 1) as f64, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 1, &it.siswa_nis, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 2, &it.siswa_nama, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 3, &it.kelas_nama, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 4, if it.is_alumni_tk { "YA" } else { "TIDAK" }, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 5, &it.jenis_nama, &fmt_text);
        let _ = ws.write_string_with_format(cur_row, 6, &it.periode_label, &fmt_text);
        let _ = ws.write_number_with_format(cur_row, 7, it.diskon_snapshot, &fmt_rp);
        let _ = ws.write_number_with_format(cur_row, 8, it.nominal_netto, &fmt_rp);
        let _ = ws.write_number_with_format(cur_row, 9, it.total_terbayar, &fmt_rp);
        let _ = ws.write_number_with_format(cur_row, 10, it.sisa_tagihan, &fmt_rp);
        cur_row += 1;
    }

    let _ = ws.merge_range(cur_row, 0, cur_row, 6, "TOTAL KESELURUHAN", &fmt_tot_lbl);
    if cur_row > start_row {
        for (col_idx, col_let) in [(7u16, "H"), (8u16, "I"), (9u16, "J"), (10u16, "K")] {
            let f = format!("=SUM({}{}:{}{})", col_let, start_row + 1, col_let, cur_row);
            let _ = ws.write_formula_with_format(cur_row, col_idx, f.as_str(), &fmt_tot_rp);
        }
    } else {
        for col_idx in 7u16..=10 {
            let _ = ws.write_number_with_format(cur_row, col_idx, 0.0, &fmt_tot_rp);
        }
    }

    let sig_row = cur_row + 3;
    let kota = if branding.kota_cetak.is_empty() { "Sendawar" } else { &branding.kota_cetak };
    let _ = ws.merge_range(sig_row - 1, 7, sig_row - 1, 10, &format!("{}, {}", kota, crate::state::tanggal_id_sekarang(false)), &fmt_sig);
    let (ys_nama, ys_jab, ys_nip) = ketua_yayasan.unwrap_or_else(|| ("(Belum diatur)".to_string(), "Ketua Yayasan".to_string(), String::new()));
    let (ks_nama, ks_jab, ks_nip) = kepsek.unwrap_or_else(|| ("(Belum diatur)".to_string(), "Kepala Sekolah".to_string(), String::new()));

    let _ = ws.merge_range(sig_row, 1, sig_row, 4, "Mengetahui,", &fmt_sig);
    let _ = ws.merge_range(sig_row + 1, 1, sig_row + 1, 4, if ys_jab.is_empty() { "Ketua Yayasan" } else { &ys_jab }, &fmt_sig);
    let _ = ws.merge_range(sig_row + 5, 1, sig_row + 5, 4, &ys_nama, &fmt_sig_bold);
    if !ys_nip.is_empty() {
        let _ = ws.merge_range(sig_row + 6, 1, sig_row + 6, 4, &format!("NIY/NIP: {}", ys_nip), &fmt_sig);
    }

    let _ = ws.merge_range(sig_row, 7, sig_row, 10, "Menyetujui,", &fmt_sig);
    let _ = ws.merge_range(sig_row + 1, 7, sig_row + 1, 10, if ks_jab.is_empty() { "Kepala Sekolah" } else { &ks_jab }, &fmt_sig);
    let _ = ws.merge_range(sig_row + 5, 7, sig_row + 5, 10, &ks_nama, &fmt_sig_bold);
    if !ks_nip.is_empty() {
        let _ = ws.merge_range(sig_row + 6, 7, sig_row + 6, 10, &format!("NIY/NIP: {}", ks_nip), &fmt_sig);
    }

    ws.autofit();

    match wb.save_to_buffer() {
        Ok(buf) => xlsx_response(buf, &format!("SIAAP_Laporan_SPP_{}.xlsx", Local::now().format("%Y%m%d"))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Gagal membuat Excel Laporan SPP: {}", e)).into_response(),
    }
}
