use crate::auth::{base_context, current_user, render_html};
use crate::branding::load_branding;
use crate::state::AppState;
use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use chrono::Local;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Image, Workbook};
use serde::Serialize;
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
    let _ = ws.merge_range(1, 0, 1, 5, &format!("{} · Periode: {} · Dicetak: {}", branding.full_name, ta_nama, Local::now().format("%d/%m/%Y %H:%M")), &fmt_sub);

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
    let _ = ws.merge_range(sig_row - 1, 3, sig_row - 1, 5, &format!("{}, {}", kota, Local::now().format("%d-%m-%Y")), &fmt_sig);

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
                COALESCE(nama_wali, '') AS nama_wali, COALESCE(hp_wali, '') AS hp_wali, status \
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

    let cols = ["NIS", "NISN", "Nama Lengkap", "Nama Wali", "HP Wali", "Status"];
    for (c, h) in cols.iter().enumerate() {
        let _ = ws.write_string_with_format(0, c as u16, *h, &fmt_header);
    }
    let _ = ws.set_freeze_panes(1, 0);

    for (idx, r) in rows.iter().enumerate() {
        let row_num = (idx + 1) as u32;
        let _ = ws.write_string_with_format(row_num, 0, &r.try_get::<String, _>("nis").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 1, &r.try_get::<String, _>("nisn").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 2, &r.try_get::<String, _>("nama_lengkap").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 3, &r.try_get::<String, _>("nama_wali").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 4, &r.try_get::<String, _>("hp_wali").unwrap_or_default(), &fmt_text);
        let _ = ws.write_string_with_format(row_num, 5, &r.try_get::<String, _>("status").unwrap_or_default(), &fmt_text);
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
    ctx.insert("tanggal_cetak", &Local::now().format("%d-%m-%Y").to_string());
    ctx.insert("kepsek", &kepsek);
    ctx.insert("ketua_yayasan", &ketua_yayasan);

    render_html(&state, "laporan/rkas_print.html", &ctx)
}
