use crate::auth::{base_context, current_user, render_html, set_flash, take_flash, AuthUser};
use crate::branding::record_audit;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use axum_extra::extract::cookie::CookieJar;
use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};
use sqlx::{MySqlPool, Row};
use uuid::Uuid;

async fn require_operator(state: &AppState, jar: &CookieJar) -> Result<AuthUser, Response> {
    let Some(user) = current_user(state, jar).await else {
        return Err(Redirect::to(&state.url_path("/login")).into_response());
    };
    if !user.is_operator() {
        return Err(Redirect::to(&state.url_path("/dashboard")).into_response());
    }
    Ok(user)
}

/// Auto-migration ringan & aman saat startup:
/// 1. Tambahkan kolom `siswa.is_alumni_tk` & `jenis_transaksi.potongan_alumni_tk` jika belum ada.
/// 2. Pastikan minimal ada 1 Tahun Ajaran aktif, 1 Rekening Kas, & 2 Metode Bayar (Tunai & Transfer)
///    agar petugas langsung bisa membuat tagihan & menerima cicilan tanpa error foreign key.
pub async fn ensure_spp_schema_and_defaults(pool: &MySqlPool) {
    let has_alumni: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'siswa' AND COLUMN_NAME = 'is_alumni_tk'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(1);

    if has_alumni == 0 {
        let _ = sqlx::query(
            "ALTER TABLE siswa ADD COLUMN is_alumni_tk TINYINT(1) NOT NULL DEFAULT 0 AFTER asal_sekolah_id",
        )
        .execute(pool)
        .await;
    }

    let has_pot_siswa: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'siswa' AND COLUMN_NAME = 'potongan_alumni'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(1);
    if has_pot_siswa == 0 {
        let _ = sqlx::query(
            "ALTER TABLE siswa ADD COLUMN potongan_alumni DECIMAL(15,2) NOT NULL DEFAULT 0.00 AFTER is_alumni_tk",
        )
        .execute(pool)
        .await;
    }

    let has_thn_masuk: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'siswa' AND COLUMN_NAME = 'tahun_masuk'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(1);
    if has_thn_masuk == 0 {
        let _ = sqlx::query("ALTER TABLE siswa ADD COLUMN tahun_masuk SMALLINT UNSIGNED NULL AFTER kelas_id")
            .execute(pool)
            .await;
    }

    let has_potongan: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'jenis_transaksi' AND COLUMN_NAME = 'potongan_alumni_tk'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(1);

    if has_potongan == 0 {
        let _ = sqlx::query(
            "ALTER TABLE jenis_transaksi ADD COLUMN potongan_alumni_tk DECIMAL(15,2) NOT NULL DEFAULT 0.00 AFTER nominal_default",
        )
        .execute(pool)
        .await;
    }

    // Pastikan ada minimal 1 Tahun Ajaran aktif
    let ta_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM tahun_ajaran WHERE is_active = 1 AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    if ta_count == 0 {
        let yr = Local::now().year();
        let kode = format!("{}/{}", yr, yr + 1);
        let nama = format!("Tahun Ajaran {}/{}", yr, yr + 1);
        let t1 = format!("{}-07-01", yr);
        let t2 = format!("{}-06-30", yr + 1);
        let _ = sqlx::query(
            "INSERT IGNORE INTO tahun_ajaran (uuid, kode, nama, tanggal_mulai, tanggal_selesai, is_active) \
             VALUES (?, ?, ?, ?, ?, 1)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&kode)
        .bind(&nama)
        .bind(&t1)
        .bind(&t2)
        .execute(pool)
        .await;
        let _ = sqlx::query("UPDATE tahun_ajaran SET is_active = 1 WHERE kode = ?")
            .bind(&kode)
            .execute(pool)
            .await;
    }

    // Pastikan ada minimal Rekening Kas Tunai & Bank Transfer
    let rek_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM rekening_kas_bank WHERE is_active = 1 AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    if rek_count == 0 {
        let _ = sqlx::query(
            "INSERT IGNORE INTO rekening_kas_bank (uuid, kode, nama_akun, jenis, saldo_awal, tanggal_saldo_awal, is_active) \
             VALUES (?, 'KAS-TU', 'Kas Tunai TU', 'TUNAI', 0, CURDATE(), 1)",
        )
        .bind(Uuid::new_v4().to_string())
        .execute(pool)
        .await;
        let _ = sqlx::query(
            "INSERT IGNORE INTO rekening_kas_bank (uuid, kode, nama_akun, jenis, saldo_awal, tanggal_saldo_awal, is_active) \
             VALUES (?, 'BANK-SEKOLAH', 'Rekening Bank Sekolah', 'BANK', 0, CURDATE(), 1)",
        )
        .bind(Uuid::new_v4().to_string())
        .execute(pool)
        .await;
    }

    // Pastikan ada Metode Pembayaran Tunai & Transfer
    let met_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM metode_pembayaran WHERE is_active = 1 AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    if met_count == 0 {
        let rek_tunai: Option<u32> = sqlx::query_scalar(
            "SELECT id FROM rekening_kas_bank WHERE jenis = 'TUNAI' AND deleted_at IS NULL ORDER BY id ASC LIMIT 1",
        )
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
        let rek_bank: Option<u32> = sqlx::query_scalar(
            "SELECT id FROM rekening_kas_bank WHERE jenis = 'BANK' AND deleted_at IS NULL ORDER BY id ASC LIMIT 1",
        )
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .or(rek_tunai);

        let _ = sqlx::query(
            "INSERT IGNORE INTO metode_pembayaran (uuid, kode, nama_metode, rekening_default_id, wajib_referensi, wajib_bukti_foto, is_active) \
             VALUES (?, 'TUNAI', 'Tunai', ?, 0, 0, 1)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(rek_tunai)
        .execute(pool)
        .await;
        let _ = sqlx::query(
            "INSERT IGNORE INTO metode_pembayaran (uuid, kode, nama_metode, rekening_default_id, wajib_referensi, wajib_bukti_foto, is_active) \
             VALUES (?, 'TRANSFER', 'Transfer Bank', ?, 0, 0, 1)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(rek_bank)
        .execute(pool)
        .await;
    }
}

pub fn nama_bulan_id(b: u8) -> &'static str {
    match b {
        1 => "Januari",
        2 => "Februari",
        3 => "Maret",
        4 => "April",
        5 => "Mei",
        6 => "Juni",
        7 => "Juli",
        8 => "Agustus",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        12 => "Desember",
        _ => "-",
    }
}

async fn active_tahun_ajaran_id(pool: &MySqlPool) -> u32 {
    sqlx::query_scalar::<_, u32>(
        "SELECT id FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, id DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(1)
}

fn gen_nomor_tagihan() -> String {
    let now = Local::now();
    let rnd = &Uuid::new_v4().to_string()[..6].to_uppercase();
    format!("TGH-{}-{}", now.format("%Y%m"), rnd)
}

fn gen_nomor_kuitansi() -> String {
    let now = Local::now();
    let rnd = &Uuid::new_v4().to_string()[..6].to_uppercase();
    format!("KWT-{}-{}", now.format("%Y%m%d"), rnd)
}

// =========================================================================
// HALAMAN UTAMA PEMBAYARAN SPP & CICILAN (/pembayaran)
// =========================================================================

#[derive(Serialize)]
struct CicilanItem {
    pembayaran_id: u64,
    nomor_kuitansi: String,
    tanggal_bayar: String,
    nominal: f64,
    metode_nama: String,
    operator_name: String,
}

#[derive(Serialize)]
struct TagihanView {
    id: u64,
    nomor_tagihan: String,
    siswa_id: u32,
    siswa_nama: String,
    siswa_nis: String,
    kelas_nama: String,
    is_alumni_tk: bool,
    jenis_nama: String,
    periode_label: String,
    nominal_awal: f64,
    diskon_snapshot: f64,
    keterangan_diskon: String,
    nominal_netto: f64,
    total_terbayar: f64,
    sisa_tagihan: f64,
    progress_pct: i32,
    bisa_dicicil: bool,
    status: String,
    catatan: String,
    riwayat: Vec<CicilanItem>,
}

#[derive(Serialize)]
struct SiswaOpt {
    id: u32,
    nama_lengkap: String,
    nis: String,
    kelas_nama: String,
    is_alumni_tk: bool,
}

#[derive(Serialize)]
struct JenisOpt {
    id: u32,
    nama: String,
    sifat_penagihan: String,
    nominal_default: f64,
    potongan_alumni_tk: f64,
    bisa_dicicil: bool,
}

#[derive(Serialize)]
struct KelasOpt {
    id: u32,
    nama_kelas: String,
}

#[derive(Serialize)]
struct MetodeOpt {
    id: u32,
    nama_metode: String,
}

#[derive(Deserialize)]
pub struct PembayaranFilter {
    pub q: Option<String>,
    pub status: Option<String>,
    pub jenis_id: Option<String>,
}

pub async fn index(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(filter): Query<PembayaranFilter>,
) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "pembayaran", flash).await;

    let q_str = filter.q.as_deref().unwrap_or("").trim().to_string();
    let like_q = format!("%{}%", q_str);
    let status_filter = filter.status.as_deref().unwrap_or("ALL").to_uppercase();
    let jenis_id_filter: u32 = filter
        .jenis_id
        .as_deref()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);

    let rows = sqlx::query(
        "SELECT t.id, t.nomor_tagihan, t.siswa_id, s.nama_lengkap, COALESCE(s.nis, '-') AS nis, \
                COALESCE(k.nama_kelas, '-') AS kelas_nama, CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk, \
                t.nama_item_snapshot, t.periode_bulan, t.periode_tahun, \
                CAST(t.nominal_awal AS DOUBLE) AS nominal_awal, \
                CAST(t.diskon_snapshot AS DOUBLE) AS diskon_snapshot, \
                COALESCE(t.keterangan_diskon, '') AS keterangan_diskon, \
                CAST(t.nominal_netto AS DOUBLE) AS nominal_netto, \
                CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, \
                t.status, COALESCE(t.catatan, '') AS catatan, \
                CAST(COALESCE(j.max_termin_angsuran, 1) AS SIGNED) AS max_termin \
         FROM tagihan_siswa t \
         JOIN siswa s ON s.id = t.siswa_id \
         LEFT JOIN kelas k ON k.id = s.kelas_id \
         LEFT JOIN jenis_transaksi j ON j.id = t.jenis_transaksi_id \
         WHERE t.status <> 'VOID' \
           AND (? = '' OR s.nama_lengkap LIKE ? OR s.nis LIKE ? OR t.nama_item_snapshot LIKE ? OR t.nomor_tagihan LIKE ?) \
           AND (? = 'ALL' OR t.status = ?) \
           AND (? = 0 OR t.jenis_transaksi_id = ?) \
         ORDER BY FIELD(t.status, 'PARTIAL', 'UNPAID', 'PAID'), t.id DESC \
         LIMIT 200",
    )
    .bind(&q_str)
    .bind(&like_q)
    .bind(&like_q)
    .bind(&like_q)
    .bind(&like_q)
    .bind(&status_filter)
    .bind(&status_filter)
    .bind(jenis_id_filter)
    .bind(jenis_id_filter)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    // Ambil riwayat pembayaran/cicilan untuk seluruh tagihan yang tampil
    let alok_rows = sqlx::query(
        "SELECT ap.tagihan_id, p.id AS pembayaran_id, p.nomor_kuitansi, \
                DATE_FORMAT(p.tanggal_bayar, '%Y-%m-%d %H:%i') AS tgl, \
                CAST(ap.nominal_alokasi AS DOUBLE) AS nominal, \
                COALESCE(m.nama_metode, 'Tunai') AS metode_nama, \
                p.operator_name \
         FROM alokasi_pembayaran ap \
         JOIN pembayaran p ON p.id = ap.pembayaran_id \
         LEFT JOIN metode_pembayaran m ON m.id = p.metode_bayar_id \
         WHERE p.status = 'POSTED' \
         ORDER BY p.id ASC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut riwayat_map: std::collections::HashMap<u64, Vec<CicilanItem>> = std::collections::HashMap::new();
    for r in alok_rows {
        let tid: u64 = r.try_get("tagihan_id").unwrap_or(0);
        riwayat_map.entry(tid).or_default().push(CicilanItem {
            pembayaran_id: r.try_get("pembayaran_id").unwrap_or(0),
            nomor_kuitansi: r.try_get("nomor_kuitansi").unwrap_or_default(),
            tanggal_bayar: r.try_get("tgl").unwrap_or_default(),
            nominal: r.try_get("nominal").unwrap_or(0.0),
            metode_nama: r.try_get("metode_nama").unwrap_or_default(),
            operator_name: r.try_get("operator_name").unwrap_or_default(),
        });
    }

    let mut total_netto = 0.0_f64;
    let mut total_terbayar_all = 0.0_f64;
    let mut total_sisa_all = 0.0_f64;

    let tagihan_list: Vec<TagihanView> = rows
        .into_iter()
        .map(|r| {
            let id: u64 = r.try_get("id").unwrap_or(0);
            let netto: f64 = r.try_get("nominal_netto").unwrap_or(0.0);
            let terbayar: f64 = r.try_get("total_terbayar").unwrap_or(0.0);
            let sisa: f64 = r.try_get("sisa_tagihan").unwrap_or(0.0);
            total_netto += netto;
            total_terbayar_all += terbayar;
            total_sisa_all += sisa;

            let p_bln: Option<u8> = r.try_get("periode_bulan").ok().flatten();
            let p_thn: Option<u16> = r.try_get("periode_tahun").ok().flatten();
            let periode_label = match (p_bln, p_thn) {
                (Some(b), Some(y)) if b >= 1 && b <= 12 => format!("{} {}", nama_bulan_id(b), y),
                (_, Some(y)) => format!("Tahun {}", y),
                _ => "Sekali Bayar".to_string(),
            };
            let progress_pct = if netto > 0.0 {
                ((terbayar / netto) * 100.0).round().clamp(0.0, 100.0) as i32
            } else {
                100
            };
            let max_termin: i64 = r.try_get("max_termin").unwrap_or(1);

            TagihanView {
                id,
                nomor_tagihan: r.try_get("nomor_tagihan").unwrap_or_default(),
                siswa_id: r.try_get("siswa_id").unwrap_or(0),
                siswa_nama: r.try_get("nama_lengkap").unwrap_or_default(),
                siswa_nis: r.try_get("nis").unwrap_or_default(),
                kelas_nama: r.try_get("kelas_nama").unwrap_or_default(),
                is_alumni_tk: r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0,
                jenis_nama: r.try_get("nama_item_snapshot").unwrap_or_default(),
                periode_label,
                nominal_awal: r.try_get("nominal_awal").unwrap_or(0.0),
                diskon_snapshot: r.try_get("diskon_snapshot").unwrap_or(0.0),
                keterangan_diskon: r.try_get("keterangan_diskon").unwrap_or_default(),
                nominal_netto: netto,
                total_terbayar: terbayar,
                sisa_tagihan: sisa,
                progress_pct,
                bisa_dicicil: max_termin > 1,
                status: r.try_get("status").unwrap_or_default(),
                catatan: r.try_get("catatan").unwrap_or_default(),
                riwayat: riwayat_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect();

    let siswa_opts: Vec<SiswaOpt> = sqlx::query(
        "SELECT s.id, s.nama_lengkap, COALESCE(s.nis, '-') AS nis, COALESCE(k.nama_kelas, '-') AS kelas_nama, CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk \
         FROM siswa s LEFT JOIN kelas k ON k.id = s.kelas_id \
         WHERE s.deleted_at IS NULL AND s.status IN ('AKTIF', 'CALON_PPDB') ORDER BY s.nama_lengkap",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| SiswaOpt {
        id: r.try_get("id").unwrap_or(0),
        nama_lengkap: r.try_get("nama_lengkap").unwrap_or_default(),
        nis: r.try_get("nis").unwrap_or_default(),
        kelas_nama: r.try_get("kelas_nama").unwrap_or_default(),
        is_alumni_tk: r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0,
    })
    .collect();

    let jenis_opts: Vec<JenisOpt> = sqlx::query(
        "SELECT id, nama, sifat_penagihan, CAST(nominal_default AS DOUBLE) AS nom, \
                CAST(COALESCE(potongan_alumni_tk, 0) AS DOUBLE) AS pot, max_termin_angsuran \
         FROM jenis_transaksi WHERE deleted_at IS NULL AND is_active = 1 ORDER BY urutan, nama",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| JenisOpt {
        id: r.try_get("id").unwrap_or(0),
        nama: r.try_get("nama").unwrap_or_default(),
        sifat_penagihan: r.try_get("sifat_penagihan").unwrap_or_default(),
        nominal_default: r.try_get("nom").unwrap_or(0.0),
        potongan_alumni_tk: r.try_get("pot").unwrap_or(0.0),
        bisa_dicicil: r.try_get::<u8, _>("max_termin_angsuran").unwrap_or(1) > 1,
    })
    .collect();

    let kelas_opts: Vec<KelasOpt> = sqlx::query(
        "SELECT id, nama_kelas FROM kelas WHERE deleted_at IS NULL AND is_active = 1 ORDER BY tingkat, nama_kelas",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| KelasOpt {
        id: r.try_get("id").unwrap_or(0),
        nama_kelas: r.try_get("nama_kelas").unwrap_or_default(),
    })
    .collect();

    let metode_opts: Vec<MetodeOpt> = sqlx::query(
        "SELECT id, nama_metode FROM metode_pembayaran WHERE deleted_at IS NULL AND is_active = 1 ORDER BY id ASC",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| MetodeOpt {
        id: r.try_get("id").unwrap_or(0),
        nama_metode: r.try_get("nama_metode").unwrap_or_default(),
    })
    .collect();

    let now = Local::now();
    ctx.insert("tagihan_list", &tagihan_list);
    ctx.insert("siswa_opts", &siswa_opts);
    ctx.insert("jenis_opts", &jenis_opts);
    ctx.insert("kelas_opts", &kelas_opts);
    ctx.insert("metode_opts", &metode_opts);
    ctx.insert("total_netto", &total_netto);
    ctx.insert("total_terbayar_all", &total_terbayar_all);
    ctx.insert("total_sisa_all", &total_sisa_all);
    ctx.insert("filter_q", &q_str);
    ctx.insert("filter_status", &status_filter);
    ctx.insert("filter_jenis_id", &jenis_id_filter);
    ctx.insert("cur_month", &(now.month() as u8));
    ctx.insert("cur_year", &(now.year() as u16));

    (jar, render_html(&state, "pembayaran/index.html", &ctx)).into_response()
}

// =========================================================================
// BUAT TAGIHAN SATUAN (OTOMATIS POTONGAN ALUMNI TK)
// =========================================================================

#[derive(Deserialize)]
pub struct BuatTagihanForm {
    pub siswa_id: u32,
    pub jenis_transaksi_id: u32,
    pub periode_bulan: Option<String>,
    pub periode_tahun: Option<String>,
    pub catatan: Option<String>,
}

pub async fn create_tagihan(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<BuatTagihanForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let siswa_row = sqlx::query(
        "SELECT id, nama_lengkap, CAST(COALESCE(is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk FROM siswa WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(form.siswa_id)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(sr) = siswa_row else {
        let jar = set_flash(jar, "error", "Siswa tidak ditemukan.");
        return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
    };
    let siswa_nama: String = sr.try_get("nama_lengkap").unwrap_or_default();
    let is_alumni_tk = sr.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0;

    let jenis_row = sqlx::query(
        "SELECT id, nama, sifat_penagihan, CAST(nominal_default AS DOUBLE) AS nom, \
                CAST(COALESCE(potongan_alumni_tk, 0) AS DOUBLE) AS pot \
         FROM jenis_transaksi WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(form.jenis_transaksi_id)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(jr) = jenis_row else {
        let jar = set_flash(jar, "error", "Jenis pembayaran tidak ditemukan.");
        return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
    };
    let jenis_nama: String = jr.try_get("nama").unwrap_or_default();
    let sifat: String = jr.try_get("sifat_penagihan").unwrap_or_default();
    let nominal_awal: f64 = jr.try_get("nom").unwrap_or(0.0);
    let pot_alumni: f64 = jr.try_get("pot").unwrap_or(0.0);

    let bln: Option<u8> = if sifat == "BULANAN" {
        form.periode_bulan
            .as_deref()
            .and_then(|s| s.trim().parse().ok())
            .filter(|&b| (1..=12).contains(&b))
            .or(Some(Local::now().month() as u8))
    } else {
        None
    };
    let thn: Option<u16> = form
        .periode_tahun
        .as_deref()
        .and_then(|s| s.trim().parse().ok())
        .or(Some(Local::now().year() as u16));

    // Cek anti-duplikat bila BULANAN
    if let (Some(b), Some(y)) = (bln, thn) {
        let dup: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tagihan_siswa \
             WHERE siswa_id = ? AND jenis_transaksi_id = ? AND periode_bulan = ? AND periode_tahun = ? AND status <> 'VOID'",
        )
        .bind(form.siswa_id)
        .bind(form.jenis_transaksi_id)
        .bind(b)
        .bind(y)
        .fetch_one(&state.pool)
        .await
        .unwrap_or(0);
        if dup > 0 {
            let jar = set_flash(
                jar,
                "error",
                &format!("Tagihan {} ({} {}) untuk {} sudah pernah dibuat.", jenis_nama, nama_bulan_id(b), y, siswa_nama),
            );
            return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
        }
    }

    let (diskon, ket_diskon) = if is_alumni_tk && pot_alumni > 0.0 {
        (pot_alumni.min(nominal_awal), Some("Potongan Alumni TK"))
    } else {
        (0.0, None)
    };
    let netto = (nominal_awal - diskon).max(0.0);
    let hari_ini = Local::now().format("%Y-%m-%d").to_string();
    let ta_id = active_tahun_ajaran_id(&state.pool).await;
    let uuid = Uuid::new_v4().to_string();
    let nomor = gen_nomor_tagihan();
    let status = if netto <= 0.0 { "PAID" } else { "UNPAID" };

    let res = sqlx::query(
        "INSERT INTO tagihan_siswa \
         (uuid, nomor_tagihan, siswa_id, tahun_ajaran_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, \
          nominal_awal, diskon_snapshot, keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, operator_user_id, operator_name, catatan) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&uuid)
    .bind(&nomor)
    .bind(form.siswa_id)
    .bind(ta_id)
    .bind(form.jenis_transaksi_id)
    .bind(&jenis_nama)
    .bind(bln)
    .bind(thn)
    .bind(nominal_awal)
    .bind(diskon)
    .bind(ket_diskon)
    .bind(netto)
    .bind(netto)
    .bind(&hari_ini)
    .bind(status)
    .bind(actor.id)
    .bind(&actor.nama_lengkap)
    .bind(form.catatan.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_TAGIHAN", "tagihan_siswa", Some(&uuid), &format!("{} - {}", siswa_nama, jenis_nama), None).await;
            let pot_msg = if diskon > 0.0 {
                format!(" (otomatis dipotong Alumni TK Rp {})", crate::state::format_rupiah(diskon).trim_start_matches("Rp "))
            } else {
                String::new()
            };
            set_flash(jar, "success", &format!("Tagihan {} untuk {} berhasil diterbitkan{}.", jenis_nama, siswa_nama, pot_msg))
        }
        Err(e) => set_flash(jar, "error", &format!("Gagal menerbitkan tagihan: {}", e)),
    };

    (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response()
}

// =========================================================================
// GENERATE TAGIHAN MASSAL 1 KLIK (SPP BULANAN / UANG PANGKAL)
// =========================================================================

#[derive(Deserialize)]
pub struct GenerateMassalForm {
    pub jenis_transaksi_id: u32,
    pub kelas_id: Option<String>,
    pub periode_bulan: Option<String>,
    pub periode_tahun: Option<String>,
}

pub async fn generate_massal(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<GenerateMassalForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let jenis_row = sqlx::query(
        "SELECT id, nama, sifat_penagihan, CAST(nominal_default AS DOUBLE) AS nom, \
                CAST(COALESCE(potongan_alumni_tk, 0) AS DOUBLE) AS pot \
         FROM jenis_transaksi WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(form.jenis_transaksi_id)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(jr) = jenis_row else {
        let jar = set_flash(jar, "error", "Pilih jenis pembayaran yang valid.");
        return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
    };
    let jenis_nama: String = jr.try_get("nama").unwrap_or_default();
    let sifat: String = jr.try_get("sifat_penagihan").unwrap_or_default();
    let nominal_awal: f64 = jr.try_get("nom").unwrap_or(0.0);
    let pot_alumni: f64 = jr.try_get("pot").unwrap_or(0.0);

    let kelas_id: u32 = form.kelas_id.as_deref().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let bln: Option<u8> = if sifat == "BULANAN" {
        form.periode_bulan
            .as_deref()
            .and_then(|s| s.trim().parse().ok())
            .filter(|&b| (1..=12).contains(&b))
            .or(Some(Local::now().month() as u8))
    } else {
        None
    };
    let thn: u16 = form
        .periode_tahun
        .as_deref()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(Local::now().year() as u16);

    let students = sqlx::query(
        "SELECT id, CAST(COALESCE(is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk FROM siswa \
         WHERE deleted_at IS NULL AND status = 'AKTIF' AND (? = 0 OR kelas_id = ?)",
    )
    .bind(kelas_id)
    .bind(kelas_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    if students.is_empty() {
        let jar = set_flash(jar, "error", "Tidak ada siswa aktif yang ditemukan untuk digenerate tagihannya.");
        return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
    }

    let ta_id = active_tahun_ajaran_id(&state.pool).await;
    let mut created = 0u32;
    let mut skipped = 0u32;
    let mut alumni_discounted = 0u32;

    for s in students {
        let sid: u32 = s.try_get("id").unwrap_or(0);
        let is_alumni = s.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0;

        let dup: i64 = if let Some(b) = bln {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM tagihan_siswa \
                 WHERE siswa_id = ? AND jenis_transaksi_id = ? AND periode_bulan = ? AND periode_tahun = ? AND status <> 'VOID'",
            )
            .bind(sid)
            .bind(form.jenis_transaksi_id)
            .bind(b)
            .bind(thn)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0)
        } else {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM tagihan_siswa \
                 WHERE siswa_id = ? AND jenis_transaksi_id = ? AND tahun_ajaran_id = ? AND status <> 'VOID'",
            )
            .bind(sid)
            .bind(form.jenis_transaksi_id)
            .bind(ta_id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0)
        };

        if dup > 0 {
            skipped += 1;
            continue;
        }

        let (diskon, ket_diskon) = if is_alumni && pot_alumni > 0.0 {
            alumni_discounted += 1;
            (pot_alumni.min(nominal_awal), Some("Potongan Alumni TK"))
        } else {
            (0.0, None)
        };
        let netto = (nominal_awal - diskon).max(0.0);
    let hari_ini = Local::now().format("%Y-%m-%d").to_string();
        let status = if netto <= 0.0 { "PAID" } else { "UNPAID" };

        let ok = sqlx::query(
            "INSERT INTO tagihan_siswa \
             (uuid, nomor_tagihan, siswa_id, tahun_ajaran_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, \
              nominal_awal, diskon_snapshot, keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, operator_user_id, operator_name) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(gen_nomor_tagihan())
        .bind(sid)
        .bind(ta_id)
        .bind(form.jenis_transaksi_id)
        .bind(&jenis_nama)
        .bind(bln)
        .bind(thn)
        .bind(nominal_awal)
        .bind(diskon)
        .bind(ket_diskon)
        .bind(netto)
        .bind(netto)
        .bind(&hari_ini)
        .bind(status)
        .bind(actor.id)
        .bind(&actor.nama_lengkap)
        .execute(&state.pool)
        .await
        .is_ok();

        if ok {
            created += 1;
        }
    }

    record_audit(
        &state.pool,
        Some(actor.id),
        &actor.nama_lengkap,
        "WEB",
        None,
        "GENERATE_TAGIHAN_MASSAL",
        "tagihan_siswa",
        None,
        &format!("{}: {} dibuat, {} dilewati, {} potongan alumni TK", jenis_nama, created, skipped, alumni_discounted),
        None,
    )
    .await;

    let jar = set_flash(
        jar,
        "success",
        &format!(
            "Generate {}: {} tagihan baru dibuat ({} siswa Alumni TK otomatis dapat potongan, {} sudah ada/dilewati).",
            jenis_nama, created, alumni_discounted, skipped
        ),
    );
    (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response()
}

// =========================================================================
// BAYAR PENUH ATAU CICILAN (ACID TRANSACTION + SELECT ... FOR UPDATE)
// =========================================================================

#[derive(Deserialize)]
pub struct BayarCicilForm {
    pub tagihan_id: u64,
    pub nominal_bayar: f64,
    pub metode_bayar_id: u32,
    pub keterangan: Option<String>,
}

pub async fn bayar_tagihan(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<BayarCicilForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let nominal = form.nominal_bayar.round();
    if nominal <= 0.0 {
        let jar = set_flash(jar, "error", "Nominal pembayaran harus lebih dari Rp 0.");
        return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
    }

    // Cari metode & rekening default-nya
    let metode_row = sqlx::query(
        "SELECT m.id, m.nama_metode, m.rekening_default_id, COALESCE(r.nama_akun, 'Kas Tunai') AS rek_nama \
         FROM metode_pembayaran m \
         LEFT JOIN rekening_kas_bank r ON r.id = m.rekening_default_id \
         WHERE m.id = ? LIMIT 1",
    )
    .bind(form.metode_bayar_id)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let (metode_id, metode_nama, rek_id_opt, rek_nama) = match metode_row {
        Some(mr) => (
            mr.try_get::<u32, _>("id").unwrap_or(1),
            mr.try_get::<String, _>("nama_metode").unwrap_or_else(|_| "Tunai".to_string()),
            mr.try_get::<Option<u32>, _>("rekening_default_id").ok().flatten(),
            mr.try_get::<String, _>("rek_nama").unwrap_or_else(|_| "Kas Tunai".to_string()),
        ),
        None => (1u32, "Tunai".to_string(), None, "Kas Tunai".to_string()),
    };

    let rekening_id: u32 = match rek_id_opt {
        Some(rid) => rid,
        None => sqlx::query_scalar::<_, u32>(
            "SELECT id FROM rekening_kas_bank WHERE deleted_at IS NULL ORDER BY id ASC LIMIT 1",
        )
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten()
        .unwrap_or(1),
    };

    let tx_res: Result<(u64, String, String, f64, bool), String> = async {
        let mut tx = state.pool.begin().await.map_err(|e| e.to_string())?;

        // Row lock tagihan untuk mencegah double-pay bersamaan
        let t_row = sqlx::query(
            "SELECT t.id, t.siswa_id, t.jenis_transaksi_id, t.nama_item_snapshot, \
                    CAST(t.nominal_netto AS DOUBLE) AS nominal_netto, \
                    CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                    CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, \
                    t.status, s.nama_lengkap, COALESCE(j.kode, 'SPP') AS jenis_kode, \
                    CAST(COALESCE(j.max_termin_angsuran, 1) AS SIGNED) AS max_termin \
             FROM tagihan_siswa t \
             JOIN siswa s ON s.id = t.siswa_id \
             LEFT JOIN jenis_transaksi j ON j.id = t.jenis_transaksi_id \
             WHERE t.id = ? FOR UPDATE",
        )
        .bind(form.tagihan_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Tagihan tidak ditemukan.".to_string())?;

        let status_now: String = t_row.try_get("status").unwrap_or_default();
        if status_now == "PAID" || status_now == "VOID" {
            return Err("Tagihan ini sudah lunas atau dibatalkan.".to_string());
        }

        let sisa: f64 = t_row.try_get("sisa_tagihan").unwrap_or(0.0);
        let terbayar_lama: f64 = t_row.try_get("total_terbayar").unwrap_or(0.0);
        let max_termin: i64 = t_row.try_get("max_termin").unwrap_or(1);

        if nominal > sisa + 0.01 {
            return Err(format!(
                "Nominal bayar melebihi sisa tagihan ({}).",
                crate::state::format_rupiah(sisa)
            ));
        }
        if max_termin <= 1 && nominal + 0.01 < sisa {
            return Err("Jenis pembayaran ini tidak dapat dicicil — silakan bayar lunas sekaligus.".to_string());
        }

        let siswa_id: u32 = t_row.try_get("siswa_id").unwrap_or(0);
        let siswa_nama: String = t_row.try_get("nama_lengkap").unwrap_or_default();
        let jenis_id: u32 = t_row.try_get("jenis_transaksi_id").unwrap_or(0);
        let jenis_nama: String = t_row.try_get("nama_item_snapshot").unwrap_or_default();
        let jenis_kode: String = t_row.try_get("jenis_kode").unwrap_or_default();

        let terbayar_baru = terbayar_lama + nominal;
        let sisa_baru = (sisa - nominal).max(0.0);
        let is_lunas = sisa_baru <= 0.01;
        let status_baru = if is_lunas { "PAID" } else { "PARTIAL" };

        let p_uuid = Uuid::new_v4().to_string();
        let now_local = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let idem_key = Uuid::new_v4().to_string();
        let no_kwt = gen_nomor_kuitansi();

        let insert_p = sqlx::query(
            "INSERT INTO pembayaran \
             (uuid, idempotency_key, nomor_kuitansi, kategori_penerimaan, siswa_id, jenis_transaksi_id, rekening_id, metode_bayar_id, \
              tanggal_bayar, total_bayar, uang_diterima, kembalian, keterangan, status, operator_user_id, operator_name, device_code) \
             VALUES (?, ?, ?, 'SISWA', ?, ?, ?, ?, ?, ?, ?, 0, ?, 'POSTED', ?, ?, 'WEB')",
        )
        .bind(&p_uuid)
        .bind(&idem_key)
        .bind(&no_kwt)
        .bind(siswa_id)
        .bind(jenis_id)
        .bind(rekening_id)
        .bind(metode_id)
        .bind(&now_local)
        .bind(nominal)
        .bind(nominal)
        .bind(form.keterangan.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .bind(actor.id)
        .bind(&actor.nama_lengkap)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        let pembayaran_id = insert_p.last_insert_id();

        sqlx::query(
            "INSERT INTO alokasi_pembayaran (uuid, pembayaran_id, tagihan_id, nominal_alokasi) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(pembayaran_id)
        .bind(form.tagihan_id)
        .bind(nominal)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query(
            "UPDATE tagihan_siswa SET total_terbayar = ?, sisa_tagihan = ?, status = ? WHERE id = ?",
        )
        .bind(terbayar_baru)
        .bind(if is_lunas { 0.0 } else { sisa_baru })
        .bind(status_baru)
        .bind(form.tagihan_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        // Catat ke Feed Notifikasi Live (otomatis memperbarui Dashboard & Bar Chart!)
        let label_ket = if is_lunas { "Lunas" } else { "Cicilan" };
        let judul = format!("{} — {} ({})", jenis_nama, siswa_nama, label_ket);
        let ringkasan = if is_lunas {
            format!("Pembayaran {} via {} ({}) — LUNAS", no_kwt, metode_nama, rek_nama)
        } else {
            format!(
                "Cicilan {} via {} — Sisa tagihan: {}",
                no_kwt,
                metode_nama,
                crate::state::format_rupiah(sisa_baru)
            )
        };

        sqlx::query(
            "INSERT INTO notifikasi_aktivitas \
             (uuid, tipe_aktivitas, judul, ringkasan, nominal, rekening_nama, metode_nama, operator_user_id, operator_name, source_channel, entity_type, entity_uuid, occurred_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'WEB', 'pembayaran', ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&jenis_kode)
        .bind(&judul)
        .bind(&ringkasan)
        .bind(nominal)
        .bind(&rek_nama)
        .bind(&metode_nama)
        .bind(actor.id)
        .bind(&actor.nama_lengkap)
        .bind(&p_uuid)
        .bind(&now_local)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        tx.commit().await.map_err(|e| e.to_string())?;
        Ok((pembayaran_id, no_kwt, siswa_nama, sisa_baru, is_lunas))
    }
    .await;

    match tx_res {
        Ok((pid, no_kwt, siswa_nama, sisa_baru, is_lunas)) => {
            record_audit(
                &state.pool,
                Some(actor.id),
                &actor.nama_lengkap,
                "WEB",
                None,
                if is_lunas { "BAYAR_LUNAS" } else { "BAYAR_CICILAN" },
                "pembayaran",
                None,
                &format!("{} {} ({})", no_kwt, siswa_nama, crate::state::format_rupiah(nominal)),
                None,
            )
            .await;
            let msg = if is_lunas {
                format!(
                    "Pembayaran {} untuk {} sebesar {} berhasil dicatat (LUNAS). Kuitansi #{} siap dicetak.",
                    no_kwt,
                    siswa_nama,
                    crate::state::format_rupiah(nominal),
                    pid
                )
            } else {
                format!(
                    "Cicilan {} untuk {} sebesar {} berhasil dicatat. Sisa tagihan: {}.",
                    no_kwt,
                    siswa_nama,
                    crate::state::format_rupiah(nominal),
                    crate::state::format_rupiah(sisa_baru)
                )
            };
            let jar = set_flash(jar, "success", &msg);
            (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response()
        }
        Err(msg) => {
            let jar = set_flash(jar, "error", &msg);
            (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response()
        }
    }
}

pub async fn batal_tagihan(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u64>,
) -> Response {
    if let Err(resp) = require_operator(&state, &jar).await {
        return resp;
    }
    let res = sqlx::query(
        "UPDATE tagihan_siswa SET status = 'VOID' WHERE id = ? AND total_terbayar = 0",
    )
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(r) if r.rows_affected() > 0 => set_flash(jar, "success", "Tagihan belum dibayar telah dibatalkan."),
        _ => set_flash(jar, "error", "Tagihan tidak bisa dibatalkan karena sudah ada cicilan/pembayaran."),
    };
    (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response()
}

// =========================================================================
// CETAK KUITANSI PEMBAYARAN / CICILAN (/pembayaran/kuitansi/{id})
// =========================================================================

pub async fn cetak_kuitansi(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(pembayaran_id): Path<u64>,
) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    let mut ctx = base_context(&state, Some(&user), "pembayaran", None).await;

    let row = sqlx::query(
        "SELECT p.id, p.nomor_kuitansi, DATE_FORMAT(p.tanggal_bayar, '%Y-%m-%d %H:%i') AS tgl, \
                CAST(p.total_bayar AS DOUBLE) AS nominal_bayar, COALESCE(p.keterangan, '') AS keterangan, \
                p.operator_name, COALESCE(m.nama_metode, 'Tunai') AS metode_nama, \
                s.nama_lengkap, COALESCE(s.nis, '-') AS nis, COALESCE(k.nama_kelas, '-') AS kelas_nama, \
                CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk, \
                t.nama_item_snapshot, t.periode_bulan, t.periode_tahun, \
                CAST(t.nominal_awal AS DOUBLE) AS nominal_awal, \
                CAST(t.diskon_snapshot AS DOUBLE) AS diskon_snapshot, \
                COALESCE(t.keterangan_diskon, '') AS keterangan_diskon, \
                CAST(t.nominal_netto AS DOUBLE) AS nominal_netto, \
                CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, \
                t.status AS tagihan_status \
         FROM pembayaran p \
         JOIN alokasi_pembayaran ap ON ap.pembayaran_id = p.id \
         JOIN tagihan_siswa t ON t.id = ap.tagihan_id \
         JOIN siswa s ON s.id = t.siswa_id \
         LEFT JOIN kelas k ON k.id = s.kelas_id \
         LEFT JOIN metode_pembayaran m ON m.id = p.metode_bayar_id \
         WHERE p.id = ? LIMIT 1",
    )
    .bind(pembayaran_id)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(r) = row else {
        let jar = set_flash(jar, "error", "Kuitansi tidak ditemukan.");
        return (jar, Redirect::to(&state.url_path("/pembayaran"))).into_response();
    };

    let p_bln: Option<u8> = r.try_get("periode_bulan").ok().flatten();
    let p_thn: Option<u16> = r.try_get("periode_tahun").ok().flatten();
    let periode_label = match (p_bln, p_thn) {
        (Some(b), Some(y)) if (1..=12).contains(&b) => format!("{} {}", nama_bulan_id(b), y),
        (_, Some(y)) => format!("Tahun {}", y),
        _ => "Sekali Bayar".to_string(),
    };

    ctx.insert("nomor_kuitansi", &r.try_get::<String, _>("nomor_kuitansi").unwrap_or_default());
    ctx.insert("tanggal_bayar", &r.try_get::<String, _>("tgl").unwrap_or_default());
    ctx.insert("nominal_bayar", &r.try_get::<f64, _>("nominal_bayar").unwrap_or(0.0));
    ctx.insert("keterangan", &r.try_get::<String, _>("keterangan").unwrap_or_default());
    ctx.insert("operator_name", &r.try_get::<String, _>("operator_name").unwrap_or_default());
    ctx.insert("metode_nama", &r.try_get::<String, _>("metode_nama").unwrap_or_default());
    ctx.insert("siswa_nama", &r.try_get::<String, _>("nama_lengkap").unwrap_or_default());
    ctx.insert("siswa_nis", &r.try_get::<String, _>("nis").unwrap_or_default());
    ctx.insert("kelas_nama", &r.try_get::<String, _>("kelas_nama").unwrap_or_default());
    ctx.insert("is_alumni_tk", &(r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0));
    ctx.insert("jenis_nama", &r.try_get::<String, _>("nama_item_snapshot").unwrap_or_default());
    ctx.insert("periode_label", &periode_label);
    ctx.insert("nominal_awal", &r.try_get::<f64, _>("nominal_awal").unwrap_or(0.0));
    ctx.insert("diskon_snapshot", &r.try_get::<f64, _>("diskon_snapshot").unwrap_or(0.0));
    ctx.insert("keterangan_diskon", &r.try_get::<String, _>("keterangan_diskon").unwrap_or_default());
    ctx.insert("nominal_netto", &r.try_get::<f64, _>("nominal_netto").unwrap_or(0.0));
    ctx.insert("total_terbayar", &r.try_get::<f64, _>("total_terbayar").unwrap_or(0.0));
    ctx.insert("sisa_tagihan", &r.try_get::<f64, _>("sisa_tagihan").unwrap_or(0.0));
    ctx.insert("tagihan_status", &r.try_get::<String, _>("tagihan_status").unwrap_or_default());

    render_html(&state, "pembayaran/kuitansi.html", &ctx).into_response()
}
