use crate::api::fetch_dashboard_chart;
use crate::auth::{base_context, current_user, render_html, role_label, set_flash, take_flash, AuthUser};
use crate::branding::{get_setting, record_audit, upsert_setting};
use crate::state::{hash_password, AppState};
use axum::extract::{Multipart, Path, Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use axum_extra::extract::cookie::CookieJar;
use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
use chrono::Local;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use std::io::Cursor;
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

#[derive(Serialize)]
struct NotifRow {
    id: u64,
    tipe_aktivitas: String,
    judul: String,
    ringkasan: String,
    nominal: f64,
    rekening_nama: String,
    operator_name: String,
    source_channel: String,
    occurred_at: String,
}

pub async fn dashboard(State(state): State<AppState>, jar: CookieJar) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "dashboard", flash).await;

    let notif_rows = sqlx::query(
        "SELECT id, tipe_aktivitas, judul, COALESCE(ringkasan, '') AS ringkasan, \
                CAST(nominal AS DOUBLE) AS nominal, COALESCE(rekening_nama, '-') AS rekening_nama, \
                operator_name, source_channel, DATE_FORMAT(occurred_at, '%Y-%m-%d %H:%i:%s') AS occurred_at \
         FROM notifikasi_aktivitas ORDER BY id DESC LIMIT 30",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let notifs: Vec<NotifRow> = notif_rows
        .into_iter()
        .map(|r| NotifRow {
            id: r.try_get("id").unwrap_or(0),
            tipe_aktivitas: r.try_get("tipe_aktivitas").unwrap_or_default(),
            judul: r.try_get("judul").unwrap_or_default(),
            ringkasan: r.try_get("ringkasan").unwrap_or_default(),
            nominal: r.try_get("nominal").unwrap_or(0.0),
            rekening_nama: r.try_get("rekening_nama").unwrap_or_default(),
            operator_name: r.try_get("operator_name").unwrap_or_default(),
            source_channel: r.try_get("source_channel").unwrap_or_default(),
            occurred_at: r.try_get("occurred_at").unwrap_or_default(),
        })
        .collect();
    let latest_notif_id = notifs.first().map(|n| n.id).unwrap_or(0);
    let initial_chart = fetch_dashboard_chart(&state.pool, "month", "ALL").await;

    ctx.insert("notifications_json", &serde_json::to_string(&notifs).unwrap_or_else(|_| "[]".to_string()));
    ctx.insert("latest_notif_id", &latest_notif_id);
    ctx.insert("chart_json", &serde_json::to_string(&initial_chart).unwrap_or_else(|_| "{}".to_string()));

    (jar, render_html(&state, "dashboard.html", &ctx)).into_response()
}

// =========================================================================
// MASTER IDENTITAS & LOGO DINAMIS
// =========================================================================

pub async fn branding_edit(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let ctx = base_context(&state, Some(&user), "branding", flash).await;
    (jar, render_html(&state, "master/branding.html", &ctx)).into_response()
}

pub async fn branding_update(
    State(state): State<AppState>,
    jar: CookieJar,
    mut multipart: Multipart,
) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let allowed_keys = [
        "singkatan_aplikasi",
        "nama_aplikasi",
        "tagline_aplikasi",
        "nama_instansi",
        "nama_yayasan",
        "alamat_instansi",
        "telepon_instansi",
        "email_instansi",
        "kota_cetak",
    ];

    let mut fields: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut uploaded_logo: Option<(String, Vec<u8>)> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "logo" {
            let fname = field.file_name().unwrap_or("").to_string();
            if let Ok(bytes) = field.bytes().await {
                if !bytes.is_empty() {
                    if bytes.len() > 2 * 1024 * 1024 {
                        let jar = set_flash(jar, "error", "Ukuran logo maksimal 2 MB.");
                        return (jar, Redirect::to(&state.url_path("/master/branding"))).into_response();
                    }
                    let ext = std::path::Path::new(&fname)
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("png")
                        .to_lowercase();
                    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "ico" | "gif") {
                        let jar = set_flash(jar, "error", "Format logo harus PNG, JPG, WEBP, ICO, atau GIF.");
                        return (jar, Redirect::to(&state.url_path("/master/branding"))).into_response();
                    }
                    uploaded_logo = Some((ext, bytes.to_vec()));
                }
            }
        } else if allowed_keys.contains(&name.as_str()) {
            if let Ok(val) = field.text().await {
                fields.insert(name, val.trim().to_string());
            }
        }
    }

    for k in allowed_keys {
        if let Some(v) = fields.get(k) {
            let _ = upsert_setting(&state.pool, k, v, "").await;
        }
    }

    if let Some((ext, bytes)) = uploaded_logo {
        let dir = state.config.static_dir.join("uploads").join("branding");
        let _ = tokio::fs::create_dir_all(&dir).await;
        let fname = format!("logo-{}.{}", Local::now().format("%Y%m%d%H%M%S"), ext);
        let full = dir.join(&fname);
        if tokio::fs::write(&full, &bytes).await.is_ok() {
            let rel = format!("uploads/branding/{}", fname);
            let cur_ver: u32 = get_setting(&state.pool, "logo_version")
                .await
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            let _ = upsert_setting(&state.pool, "logo_aplikasi", &rel, "Path relatif logo").await;
            let _ = upsert_setting(&state.pool, "logo_version", &(cur_ver + 1).to_string(), "Versi logo").await;
        }
    }

    record_audit(
        &state.pool,
        Some(user.id),
        &user.nama_lengkap,
        "WEB",
        None,
        "UPDATE_BRANDING",
        "pengaturan",
        None,
        "Pembaruan identitas aplikasi & logo dinamis",
        None,
    )
    .await;

    let jar = set_flash(jar, "success", "Identitas aplikasi dan logo berhasil diperbarui.");
    (jar, Redirect::to(&state.url_path("/master/branding"))).into_response()
}

// =========================================================================
// MASTER USER & PEJABAT PENANDA TANGAN
// =========================================================================

#[derive(Serialize)]
struct UserRow {
    id: u32,
    username: String,
    nama_lengkap: String,
    nip_niy: String,
    jabatan: String,
    role: String,
    role_label: String,
    is_default_signatory: bool,
    is_active: bool,
}

pub async fn users_index(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "users", flash).await;

    let rows = sqlx::query(
        "SELECT id, username, nama_lengkap, COALESCE(nip_niy, '') AS nip_niy, \
                COALESCE(jabatan, '') AS jabatan, role, is_default_signatory, is_active \
         FROM users WHERE deleted_at IS NULL \
         ORDER BY FIELD(role, 'superadmin', 'ketua_yayasan', 'kepsek', 'admin_tu'), nama_lengkap",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let users: Vec<UserRow> = rows
        .into_iter()
        .map(|r| {
            let role: String = r.try_get("role").unwrap_or_default();
            UserRow {
                id: r.try_get("id").unwrap_or(0),
                username: r.try_get("username").unwrap_or_default(),
                nama_lengkap: r.try_get("nama_lengkap").unwrap_or_default(),
                nip_niy: r.try_get("nip_niy").unwrap_or_default(),
                jabatan: r.try_get("jabatan").unwrap_or_default(),
                role_label: role_label(&role).to_string(),
                role,
                is_default_signatory: r.try_get::<i8, _>("is_default_signatory").unwrap_or(0) != 0,
                is_active: r.try_get::<i8, _>("is_active").unwrap_or(0) != 0,
            }
        })
        .collect();

    ctx.insert("users", &users);
    (jar, render_html(&state, "master/users.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct UserStoreForm {
    pub username: String,
    pub role: String,
    pub nama_lengkap: String,
    pub jabatan: Option<String>,
    pub nip_niy: Option<String>,
    pub password: Option<String>,
    pub pin: Option<String>,
    pub is_default_signatory: Option<String>,
    pub is_active: Option<String>,
}

pub async fn users_store(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<UserStoreForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let uname = form.username.trim().to_lowercase();
    let pass = form.password.as_deref().unwrap_or("");
    if uname.is_empty() || !uname.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        let jar = set_flash(jar, "error", "Username hanya boleh huruf, angka, tanda hubung (-), atau garis bawah (_).");
        return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
    }
    if pass.len() < 6 {
        let jar = set_flash(jar, "error", "Kata sandi minimal 6 karakter.");
        return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
    }
    if !matches!(form.role.as_str(), "superadmin" | "admin_tu" | "kepsek" | "ketua_yayasan") {
        let jar = set_flash(jar, "error", "Role tidak valid.");
        return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
    }

    let is_sig = form.is_default_signatory.is_some();
    if is_sig && matches!(form.role.as_str(), "kepsek" | "ketua_yayasan") {
        let _ = sqlx::query("UPDATE users SET is_default_signatory = 0 WHERE role = ?")
            .bind(&form.role)
            .execute(&state.pool)
            .await;
    }

    let pass_hash = match hash_password(pass) {
        Ok(h) => h,
        Err(_) => {
            let jar = set_flash(jar, "error", "Gagal memproses kata sandi.");
            return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
        }
    };
    let pin_hash = form
        .pin
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|p| hash_password(p).ok());

    let uuid = Uuid::new_v4().to_string();
    let res = sqlx::query(
        "INSERT INTO users (uuid, username, password, pin_hash, nama_lengkap, nip_niy, jabatan, role, is_default_signatory, is_active) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&uuid)
    .bind(&uname)
    .bind(&pass_hash)
    .bind(&pin_hash)
    .bind(form.nama_lengkap.trim())
    .bind(form.nip_niy.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.jabatan.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(&form.role)
    .bind(if is_sig { 1i8 } else { 0i8 })
    .bind(if form.is_active.is_some() { 1i8 } else { 0i8 })
    .execute(&state.pool)
    .await;

    match res {
        Ok(_) => {
            record_audit(
                &state.pool,
                Some(actor.id),
                &actor.nama_lengkap,
                "WEB",
                None,
                "CREATE_USER",
                "users",
                Some(&uuid),
                &format!("Menambah user {} ({})", uname, role_label(&form.role)),
                None,
            )
            .await;
            let jar = set_flash(jar, "success", &format!("Pengguna {} berhasil ditambahkan.", form.nama_lengkap.trim()));
            (jar, Redirect::to(&state.url_path("/master/users"))).into_response()
        }
        Err(e) => {
            let msg = if e.to_string().contains("Duplicate") {
                "Username sudah digunakan oleh akun lain."
            } else {
                "Gagal menambah pengguna."
            };
            let jar = set_flash(jar, "error", msg);
            (jar, Redirect::to(&state.url_path("/master/users"))).into_response()
        }
    }
}

pub async fn users_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<UserStoreForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let uname = form.username.trim().to_lowercase();
    if uname.is_empty() || !uname.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        let jar = set_flash(jar, "error", "Username tidak valid.");
        return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
    }

    let is_sig = form.is_default_signatory.is_some();
    if is_sig && matches!(form.role.as_str(), "kepsek" | "ketua_yayasan") {
        let _ = sqlx::query("UPDATE users SET is_default_signatory = 0 WHERE role = ? AND id <> ?")
            .bind(&form.role)
            .bind(id)
            .execute(&state.pool)
            .await;
    }

    let res = sqlx::query(
        "UPDATE users SET username = ?, nama_lengkap = ?, nip_niy = ?, jabatan = ?, role = ?, \
                is_default_signatory = ?, is_active = ? WHERE id = ?",
    )
    .bind(&uname)
    .bind(form.nama_lengkap.trim())
    .bind(form.nip_niy.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.jabatan.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(&form.role)
    .bind(if is_sig { 1i8 } else { 0i8 })
    .bind(if form.is_active.is_some() { 1i8 } else { 0i8 })
    .bind(id)
    .execute(&state.pool)
    .await;

    if let Err(e) = res {
        let msg = if e.to_string().contains("Duplicate") {
            "Username sudah digunakan oleh akun lain."
        } else {
            "Gagal memperbarui pengguna."
        };
        let jar = set_flash(jar, "error", msg);
        return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
    }

    if let Some(p) = form.password.as_deref().filter(|s| s.len() >= 6) {
        if let Ok(h) = hash_password(p) {
            let _ = sqlx::query("UPDATE users SET password = ? WHERE id = ?")
                .bind(h)
                .bind(id)
                .execute(&state.pool)
                .await;
        }
    }
    if let Some(pin) = form.pin.as_deref().map(str::trim).filter(|s| s.len() >= 4) {
        if let Ok(h) = hash_password(pin) {
            let _ = sqlx::query("UPDATE users SET pin_hash = ? WHERE id = ?")
                .bind(h)
                .bind(id)
                .execute(&state.pool)
                .await;
        }
    }

    record_audit(
        &state.pool,
        Some(actor.id),
        &actor.nama_lengkap,
        "WEB",
        None,
        "UPDATE_USER",
        "users",
        None,
        &format!("Memperbarui user {} (#{})", uname, id),
        None,
    )
    .await;

    let jar = set_flash(jar, "success", &format!("Data pengguna {} berhasil diperbarui.", form.nama_lengkap.trim()));
    (jar, Redirect::to(&state.url_path("/master/users"))).into_response()
}

pub async fn users_archive(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if actor.id == id {
        let jar = set_flash(jar, "error", "Anda tidak dapat mengarsipkan akun sendiri.");
        return (jar, Redirect::to(&state.url_path("/master/users"))).into_response();
    }
    let _ = sqlx::query("UPDATE users SET is_active = 0, deleted_at = NOW() WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await;
    let jar = set_flash(jar, "success", "Pengguna telah diarsipkan.");
    (jar, Redirect::to(&state.url_path("/master/users"))).into_response()
}

// =========================================================================
// MASTER REKENING KAS & BANK
// =========================================================================

#[derive(Serialize)]
struct RekeningRow {
    id: u32,
    kode: String,
    nama_akun: String,
    jenis: String,
    nama_bank: String,
    nomor_rekening: String,
    atas_nama: String,
    saldo_awal: f64,
}

pub async fn rekening_index(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "rekening", flash).await;

    let rows = sqlx::query(
        "SELECT id, kode, nama_akun, jenis, COALESCE(nama_bank, '') AS nama_bank, \
                COALESCE(nomor_rekening, '') AS nomor_rekening, COALESCE(atas_nama, '') AS atas_nama, \
                CAST(saldo_awal AS DOUBLE) AS saldo_awal \
         FROM rekening_kas_bank WHERE deleted_at IS NULL ORDER BY jenis, kode",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let items: Vec<RekeningRow> = rows
        .into_iter()
        .map(|r| RekeningRow {
            id: r.try_get("id").unwrap_or(0),
            kode: r.try_get("kode").unwrap_or_default(),
            nama_akun: r.try_get("nama_akun").unwrap_or_default(),
            jenis: r.try_get("jenis").unwrap_or_default(),
            nama_bank: r.try_get("nama_bank").unwrap_or_default(),
            nomor_rekening: r.try_get("nomor_rekening").unwrap_or_default(),
            atas_nama: r.try_get("atas_nama").unwrap_or_default(),
            saldo_awal: r.try_get("saldo_awal").unwrap_or(0.0),
        })
        .collect();

    ctx.insert("rekenings", &items);
    (jar, render_html(&state, "master/rekening.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct RekeningForm {
    pub kode: String,
    pub nama_akun: String,
    pub jenis: String,
    pub nama_bank: Option<String>,
    pub nomor_rekening: Option<String>,
    pub atas_nama: Option<String>,
    pub saldo_awal: f64,
}

pub async fn rekening_store(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<RekeningForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let uuid = Uuid::new_v4().to_string();
    let res = sqlx::query(
        "INSERT INTO rekening_kas_bank (uuid, kode, nama_akun, jenis, nama_bank, nomor_rekening, atas_nama, saldo_awal, tanggal_saldo_awal, is_active) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, CURDATE(), 1)",
    )
    .bind(&uuid)
    .bind(form.kode.trim().to_uppercase())
    .bind(form.nama_akun.trim())
    .bind(&form.jenis)
    .bind(form.nama_bank.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.nomor_rekening.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.atas_nama.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.saldo_awal.max(0.0))
    .execute(&state.pool)
    .await;

    match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_REKENING", "rekening_kas_bank", Some(&uuid), form.nama_akun.trim(), None).await;
            let jar = set_flash(jar, "success", &format!("Rekening {} berhasil ditambahkan.", form.nama_akun.trim()));
            (jar, Redirect::to(&state.url_path("/master/rekening"))).into_response()
        }
        Err(_) => {
            let jar = set_flash(jar, "error", "Gagal menambah rekening (pastikan kode unik).");
            (jar, Redirect::to(&state.url_path("/master/rekening"))).into_response()
        }
    }
}

pub async fn rekening_archive(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
) -> Response {
    if let Err(resp) = require_operator(&state, &jar).await {
        return resp;
    }
    let _ = sqlx::query("UPDATE rekening_kas_bank SET is_active = 0, deleted_at = NOW() WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await;
    let jar = set_flash(jar, "success", "Rekening telah diarsipkan.");
    (jar, Redirect::to(&state.url_path("/master/rekening"))).into_response()
}

// =========================================================================
// MASTER JENIS PEMBAYARAN (SUPER SIMPEL: NAMA PEMBAYARAN & NOMINAL)
// =========================================================================

#[derive(Serialize)]
struct JenisRow {
    id: u32,
    kode: String,
    nama: String,
    nominal_default: f64,
    tipe: String,
}

fn norm_tipe(raw: &str) -> &'static str {
    match raw.trim().to_uppercase().as_str() {
        "TAHUNAN" => "TAHUNAN",
        "BULANAN" => "BULANAN",
        _ => "SEKALI",
    }
}

fn auto_kode_from_nama(nama: &str) -> String {
    let cleaned: String = nama
        .to_uppercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = cleaned
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let suffix = &Uuid::new_v4().to_string()[..4].to_uppercase();
    let prefix: String = if trimmed.is_empty() {
        "JNS".to_string()
    } else {
        trimmed.chars().take(24).collect()
    };
    format!("{}-{}", prefix, suffix)
}

pub async fn jenis_index(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "jenis", flash).await;

    let rows = sqlx::query(
        "SELECT id, kode, nama, CAST(nominal_default AS DOUBLE) AS nominal_default, sifat_penagihan AS tipe \
         FROM jenis_transaksi WHERE deleted_at IS NULL ORDER BY urutan ASC, id ASC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let items: Vec<JenisRow> = rows
        .into_iter()
        .map(|r| JenisRow {
            id: r.try_get("id").unwrap_or(0),
            kode: r.try_get("kode").unwrap_or_default(),
            nama: r.try_get("nama").unwrap_or_default(),
            nominal_default: r.try_get("nominal_default").unwrap_or(0.0),
            tipe: r.try_get("tipe").unwrap_or_else(|_| "SEKALI".to_string()),
        })
        .collect();

    ctx.insert("items", &items);
    (jar, render_html(&state, "master/jenis_transaksi.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct JenisForm {
    pub nama: String,
    pub nominal_default: f64,
    pub tipe: Option<String>,
}

pub async fn jenis_store(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<JenisForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let nama = form.nama.trim();
    if nama.is_empty() {
        let jar = set_flash(jar, "error", "Nama pembayaran wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/jenis-transaksi"))).into_response();
    }

    let kode = auto_kode_from_nama(nama);
    let nominal = form.nominal_default.max(0.0);
    let uuid = Uuid::new_v4().to_string();

    let res = sqlx::query(
        "INSERT INTO jenis_transaksi (uuid, kode, nama, arah, sifat_penagihan, trigger_otomatis, nominal_default, potongan_alumni_tk, max_termin_angsuran, is_active) \
         VALUES (?, ?, ?, 'PEMASUKAN_SISWA', ?, 'MANUAL', ?, 0, 99, 1)",
    )
    .bind(&uuid)
    .bind(&kode)
    .bind(nama)
    .bind(norm_tipe(form.tipe.as_deref().unwrap_or("SEKALI")))
    .bind(nominal)
    .execute(&state.pool)
    .await;

    match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_JENIS", "jenis_transaksi", Some(&uuid), nama, None).await;
            let jar = set_flash(jar, "success", &format!("Jenis pembayaran {} berhasil ditambahkan.", nama));
            (jar, Redirect::to(&state.url_path("/master/jenis-transaksi"))).into_response()
        }
        Err(_) => {
            let jar = set_flash(jar, "error", "Gagal menambah jenis pembayaran.");
            (jar, Redirect::to(&state.url_path("/master/jenis-transaksi"))).into_response()
        }
    }
}

pub async fn jenis_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<JenisForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let nama = form.nama.trim();
    if nama.is_empty() {
        let jar = set_flash(jar, "error", "Nama pembayaran wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/jenis-transaksi"))).into_response();
    }
    let nominal = form.nominal_default.max(0.0);

    let res = sqlx::query(
        "UPDATE jenis_transaksi SET nama = ?, nominal_default = ?, sifat_penagihan = ?, max_termin_angsuran = 99 \
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(nama)
    .bind(nominal)
    .bind(norm_tipe(form.tipe.as_deref().unwrap_or("SEKALI")))
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "UPDATE_JENIS", "jenis_transaksi", None, nama, None).await;
            set_flash(jar, "success", &format!("Jenis pembayaran {} berhasil diperbarui.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal memperbarui jenis pembayaran."),
    };
    (jar, Redirect::to(&state.url_path("/master/jenis-transaksi"))).into_response()
}

pub async fn jenis_archive(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
) -> Response {
    if let Err(resp) = require_operator(&state, &jar).await {
        return resp;
    }
    let suffix = format!("-DEL-{}", id);
    let _ = sqlx::query("UPDATE jenis_transaksi SET kode = LEFT(CONCAT(kode, ?), 40), is_active = 0, deleted_at = NOW() WHERE id = ?")
        .bind(&suffix)
        .bind(id)
        .execute(&state.pool)
        .await;
    let jar = set_flash(jar, "success", "Jenis pembayaran telah dihapus.");
    (jar, Redirect::to(&state.url_path("/master/jenis-transaksi"))).into_response()
}

// =========================================================================
// MASTER AKADEMIK (TAHUN AJARAN, KELAS, KATEGORI SISWA, ASAL SEKOLAH)
// =========================================================================

#[derive(Serialize)]
struct TaRow {
    id: u32,
    kode: String,
    nama: String,
    tanggal_mulai: String,
    tanggal_selesai: String,
    is_active: bool,
}

#[derive(Serialize)]
struct KelasRow {
    id: u32,
    kode: String,
    nama_kelas: String,
    tingkat: u8,
    wali_kelas: String,
}

#[derive(Serialize)]
struct KategoriRow {
    id: u32,
    kode: String,
    nama_kategori: String,
    keterangan: String,
}

#[derive(Serialize)]
struct AsalRow {
    id: u32,
    nama_sekolah: String,
    alamat: String,
    is_internal_yayasan: bool,
}

pub async fn akademik_index(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "akademik", flash).await;

    let tas: Vec<TaRow> = sqlx::query(
        "SELECT id, kode, nama, DATE_FORMAT(tanggal_mulai, '%Y-%m-%d') AS t1, DATE_FORMAT(tanggal_selesai, '%Y-%m-%d') AS t2, \
                CAST(COALESCE(is_active, 0) AS SIGNED) AS is_active \
         FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, tanggal_mulai DESC",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| TaRow {
        id: r.try_get("id").unwrap_or(0),
        kode: r.try_get("kode").unwrap_or_default(),
        nama: r.try_get("nama").unwrap_or_default(),
        tanggal_mulai: r.try_get("t1").unwrap_or_default(),
        tanggal_selesai: r.try_get("t2").unwrap_or_default(),
        is_active: r.try_get::<i64, _>("is_active").unwrap_or(0) != 0,
    })
    .collect();

    let kelas_list: Vec<KelasRow> = sqlx::query(
        "SELECT id, kode, nama_kelas, tingkat, COALESCE(wali_kelas, '') AS wali_kelas \
         FROM kelas WHERE deleted_at IS NULL ORDER BY tingkat, urutan, nama_kelas",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| KelasRow {
        id: r.try_get("id").unwrap_or(0),
        kode: r.try_get("kode").unwrap_or_default(),
        nama_kelas: r.try_get("nama_kelas").unwrap_or_default(),
        tingkat: r.try_get("tingkat").unwrap_or(1),
        wali_kelas: r.try_get("wali_kelas").unwrap_or_default(),
    })
    .collect();

    let kategoris: Vec<KategoriRow> = sqlx::query(
        "SELECT id, kode, nama_kategori, COALESCE(keterangan, '') AS keterangan \
         FROM kategori_siswa WHERE deleted_at IS NULL ORDER BY kode",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| KategoriRow {
        id: r.try_get("id").unwrap_or(0),
        kode: r.try_get("kode").unwrap_or_default(),
        nama_kategori: r.try_get("nama_kategori").unwrap_or_default(),
        keterangan: r.try_get("keterangan").unwrap_or_default(),
    })
    .collect();

    let asals: Vec<AsalRow> = sqlx::query(
        "SELECT id, nama_sekolah, COALESCE(alamat, '') AS alamat, CAST(COALESCE(is_internal_yayasan, 0) AS SIGNED) AS is_internal_yayasan \
         FROM asal_sekolah WHERE deleted_at IS NULL ORDER BY is_internal_yayasan DESC, nama_sekolah",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| AsalRow {
        id: r.try_get("id").unwrap_or(0),
        nama_sekolah: r.try_get("nama_sekolah").unwrap_or_default(),
        alamat: r.try_get("alamat").unwrap_or_default(),
        is_internal_yayasan: r.try_get::<i64, _>("is_internal_yayasan").unwrap_or(0) != 0,
    })
    .collect();

    ctx.insert("tahun_ajaran", &tas);
    ctx.insert("kelas_list", &kelas_list);
    ctx.insert("kategoris", &kategoris);
    ctx.insert("asals", &asals);

    (jar, render_html(&state, "master/akademik.html", &ctx)).into_response()
}

// --- 1. CRUD TAHUN AJARAN ---

#[derive(Deserialize)]
pub struct TaForm {
    pub kode: String,
    pub nama: String,
    pub tanggal_mulai: String,
    pub tanggal_selesai: String,
    pub is_active: Option<String>,
}

pub async fn ta_store(State(state): State<AppState>, jar: CookieJar, Form(form): Form<TaForm>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let kode = form.kode.trim();
    let nama = form.nama.trim();
    if kode.is_empty() || nama.is_empty() {
        let jar = set_flash(jar, "error", "Kode dan nama tahun ajaran wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    if form.is_active.is_some() {
        let _ = sqlx::query("UPDATE tahun_ajaran SET is_active = 0 WHERE deleted_at IS NULL").execute(&state.pool).await;
    }
    let uuid = Uuid::new_v4().to_string();
    let res = sqlx::query(
        "INSERT INTO tahun_ajaran (uuid, kode, nama, tanggal_mulai, tanggal_selesai, is_active) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&uuid)
    .bind(kode)
    .bind(nama)
    .bind(form.tanggal_mulai.trim())
    .bind(form.tanggal_selesai.trim())
    .bind(if form.is_active.is_some() { 1i8 } else { 0i8 })
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_TA", "tahun_ajaran", Some(&uuid), nama, None).await;
            set_flash(jar, "success", &format!("Tahun ajaran {} berhasil ditambahkan.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal menambah tahun ajaran (kode harus unik & tanggal valid)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn ta_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<TaForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let kode = form.kode.trim();
    let nama = form.nama.trim();
    if kode.is_empty() || nama.is_empty() {
        let jar = set_flash(jar, "error", "Kode dan nama tahun ajaran wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    if form.is_active.is_some() {
        let _ = sqlx::query("UPDATE tahun_ajaran SET is_active = 0 WHERE deleted_at IS NULL AND id <> ?")
            .bind(id)
            .execute(&state.pool)
            .await;
    }
    let res = sqlx::query(
        "UPDATE tahun_ajaran SET kode = ?, nama = ?, tanggal_mulai = ?, tanggal_selesai = ?, is_active = ? \
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(kode)
    .bind(nama)
    .bind(form.tanggal_mulai.trim())
    .bind(form.tanggal_selesai.trim())
    .bind(if form.is_active.is_some() { 1i8 } else { 0i8 })
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "UPDATE_TA", "tahun_ajaran", None, nama, None).await;
            set_flash(jar, "success", &format!("Tahun ajaran {} berhasil diperbarui.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal memperbarui tahun ajaran (kode mungkin sudah dipakai)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn ta_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<u32>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let used: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tagihan_siswa WHERE tahun_ajaran_id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await
        .unwrap_or(0);

    if used == 0 {
        let _ = sqlx::query("DELETE FROM tahun_ajaran WHERE id = ?").bind(id).execute(&state.pool).await;
    } else {
        let suffix = format!("-DEL-{}", id);
        let _ = sqlx::query("UPDATE tahun_ajaran SET kode = LEFT(CONCAT(kode, ?), 20), is_active = 0, deleted_at = NOW() WHERE id = ?")
            .bind(&suffix)
            .bind(id)
            .execute(&state.pool)
            .await;
    }

    // Pastikan tetap ada minimal 1 tahun ajaran aktif jika masih ada baris tersisa
    let active_left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tahun_ajaran WHERE deleted_at IS NULL AND is_active = 1")
        .fetch_one(&state.pool)
        .await
        .unwrap_or(0);
    if active_left == 0 {
        let _ = sqlx::query("UPDATE tahun_ajaran SET is_active = 1 WHERE deleted_at IS NULL ORDER BY tanggal_mulai DESC LIMIT 1")
            .execute(&state.pool)
            .await;
    }

    record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "DELETE_TA", "tahun_ajaran", None, &format!("Hapus TA #{}", id), None).await;
    let jar = set_flash(jar, "success", "Tahun ajaran berhasil dihapus.");
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

// --- 2. CRUD KELAS / ROMBEL ---

#[derive(Deserialize)]
pub struct KelasForm {
    pub kode: String,
    pub nama_kelas: String,
    pub tingkat: u8,
    pub wali_kelas: Option<String>,
}

pub async fn kelas_store(State(state): State<AppState>, jar: CookieJar, Form(form): Form<KelasForm>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let kode = form.kode.trim().to_uppercase();
    let nama = form.nama_kelas.trim();
    if kode.is_empty() || nama.is_empty() {
        let jar = set_flash(jar, "error", "Kode dan nama kelas wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    let uuid = Uuid::new_v4().to_string();
    let tingkat = form.tingkat.clamp(1, 12);
    let res = sqlx::query(
        "INSERT INTO kelas (uuid, kode, nama_kelas, tingkat, wali_kelas, urutan, is_active) VALUES (?, ?, ?, ?, ?, ?, 1)",
    )
    .bind(&uuid)
    .bind(&kode)
    .bind(nama)
    .bind(tingkat)
    .bind(form.wali_kelas.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(tingkat)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_KELAS", "kelas", Some(&uuid), nama, None).await;
            set_flash(jar, "success", &format!("Kelas {} berhasil ditambahkan.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal menambah kelas (kode kelas harus unik)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn kelas_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<KelasForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let kode = form.kode.trim().to_uppercase();
    let nama = form.nama_kelas.trim();
    if kode.is_empty() || nama.is_empty() {
        let jar = set_flash(jar, "error", "Kode dan nama kelas wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    let tingkat = form.tingkat.clamp(1, 12);
    let res = sqlx::query(
        "UPDATE kelas SET kode = ?, nama_kelas = ?, tingkat = ?, urutan = ?, wali_kelas = ? \
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(&kode)
    .bind(nama)
    .bind(tingkat)
    .bind(tingkat)
    .bind(form.wali_kelas.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "UPDATE_KELAS", "kelas", None, nama, None).await;
            set_flash(jar, "success", &format!("Kelas {} berhasil diperbarui.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal memperbarui kelas (kode kelas mungkin bentrok)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn kelas_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<u32>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = sqlx::query("UPDATE siswa SET kelas_id = NULL WHERE kelas_id = ?").bind(id).execute(&state.pool).await;
    let del = sqlx::query("DELETE FROM kelas WHERE id = ?").bind(id).execute(&state.pool).await;
    if del.is_err() {
        let suffix = format!("-DEL-{}", id);
        let _ = sqlx::query("UPDATE kelas SET kode = LEFT(CONCAT(kode, ?), 20), is_active = 0, deleted_at = NOW() WHERE id = ?")
            .bind(&suffix)
            .bind(id)
            .execute(&state.pool)
            .await;
    }
    record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "DELETE_KELAS", "kelas", None, &format!("Hapus Kelas #{}", id), None).await;
    let jar = set_flash(jar, "success", "Data kelas berhasil dihapus.");
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

// --- 3. CRUD KATEGORI TARIF SISWA ---

#[derive(Deserialize)]
pub struct KategoriForm {
    pub kode: String,
    pub nama_kategori: String,
    pub keterangan: Option<String>,
}

pub async fn kategori_store(State(state): State<AppState>, jar: CookieJar, Form(form): Form<KategoriForm>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let kode = form.kode.trim().to_uppercase();
    let nama = form.nama_kategori.trim();
    if kode.is_empty() || nama.is_empty() {
        let jar = set_flash(jar, "error", "Kode dan nama kategori wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    let uuid = Uuid::new_v4().to_string();
    let res = sqlx::query(
        "INSERT INTO kategori_siswa (uuid, kode, nama_kategori, keterangan, is_active) VALUES (?, ?, ?, ?, 1)",
    )
    .bind(&uuid)
    .bind(&kode)
    .bind(nama)
    .bind(form.keterangan.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_KATEGORI", "kategori_siswa", Some(&uuid), nama, None).await;
            set_flash(jar, "success", &format!("Kategori {} berhasil ditambahkan.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal menambah kategori (kode harus unik)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn kategori_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<KategoriForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let kode = form.kode.trim().to_uppercase();
    let nama = form.nama_kategori.trim();
    if kode.is_empty() || nama.is_empty() {
        let jar = set_flash(jar, "error", "Kode dan nama kategori wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    let res = sqlx::query(
        "UPDATE kategori_siswa SET kode = ?, nama_kategori = ?, keterangan = ? WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(&kode)
    .bind(nama)
    .bind(form.keterangan.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "UPDATE_KATEGORI", "kategori_siswa", None, nama, None).await;
            set_flash(jar, "success", &format!("Kategori {} berhasil diperbarui.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal memperbarui kategori (kode mungkin bentrok)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn kategori_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<u32>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = sqlx::query("UPDATE siswa SET kategori_siswa_id = NULL WHERE kategori_siswa_id = ?").bind(id).execute(&state.pool).await;
    let del = sqlx::query("DELETE FROM kategori_siswa WHERE id = ?").bind(id).execute(&state.pool).await;
    if del.is_err() {
        let suffix = format!("-DEL-{}", id);
        let _ = sqlx::query("UPDATE kategori_siswa SET kode = LEFT(CONCAT(kode, ?), 30), is_active = 0, deleted_at = NOW() WHERE id = ?")
            .bind(&suffix)
            .bind(id)
            .execute(&state.pool)
            .await;
    }
    record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "DELETE_KATEGORI", "kategori_siswa", None, &format!("Hapus Kategori #{}", id), None).await;
    let jar = set_flash(jar, "success", "Kategori tarif siswa berhasil dihapus.");
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

// --- 4. CRUD ASAL SEKOLAH / TK ---

#[derive(Deserialize)]
pub struct AsalForm {
    pub nama_sekolah: String,
    pub alamat: Option<String>,
    pub is_internal_yayasan: Option<String>,
}

pub async fn asal_store(State(state): State<AppState>, jar: CookieJar, Form(form): Form<AsalForm>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let nama = form.nama_sekolah.trim();
    if nama.is_empty() {
        let jar = set_flash(jar, "error", "Nama asal sekolah wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    let uuid = Uuid::new_v4().to_string();
    let res = sqlx::query(
        "INSERT INTO asal_sekolah (uuid, nama_sekolah, alamat, is_internal_yayasan, is_active) VALUES (?, ?, ?, ?, 1)",
    )
    .bind(&uuid)
    .bind(nama)
    .bind(form.alamat.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(if form.is_internal_yayasan.is_some() { 1i8 } else { 0i8 })
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_ASAL_SEKOLAH", "asal_sekolah", Some(&uuid), nama, None).await;
            set_flash(jar, "success", &format!("Asal sekolah {} berhasil ditambahkan.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal menambah asal sekolah (nama sudah terdaftar)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn asal_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<AsalForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let nama = form.nama_sekolah.trim();
    if nama.is_empty() {
        let jar = set_flash(jar, "error", "Nama asal sekolah wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response();
    }
    let res = sqlx::query(
        "UPDATE asal_sekolah SET nama_sekolah = ?, alamat = ?, is_internal_yayasan = ? WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(nama)
    .bind(form.alamat.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(if form.is_internal_yayasan.is_some() { 1i8 } else { 0i8 })
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "UPDATE_ASAL_SEKOLAH", "asal_sekolah", None, nama, None).await;
            set_flash(jar, "success", &format!("Asal sekolah {} berhasil diperbarui.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal memperbarui asal sekolah (nama mungkin sudah dipakai)."),
    };
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

pub async fn asal_delete(State(state): State<AppState>, jar: CookieJar, Path(id): Path<u32>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = sqlx::query("UPDATE siswa SET asal_sekolah_id = NULL WHERE asal_sekolah_id = ?").bind(id).execute(&state.pool).await;
    let del = sqlx::query("DELETE FROM asal_sekolah WHERE id = ?").bind(id).execute(&state.pool).await;
    if del.is_err() {
        let suffix = format!(" [DEL-{}]", id);
        let _ = sqlx::query("UPDATE asal_sekolah SET nama_sekolah = LEFT(CONCAT(nama_sekolah, ?), 150), is_active = 0, deleted_at = NOW() WHERE id = ?")
            .bind(&suffix)
            .bind(id)
            .execute(&state.pool)
            .await;
    }
    record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "DELETE_ASAL_SEKOLAH", "asal_sekolah", None, &format!("Hapus Asal Sekolah #{}", id), None).await;
    let jar = set_flash(jar, "success", "Data asal sekolah berhasil dihapus.");
    (jar, Redirect::to(&state.url_path("/master/akademik"))).into_response()
}

// =========================================================================
// MASTER DATA SISWA (6 FIELD INTI + CELL TANGGUNGAN BERDASARKAN JENIS PEMBAYARAN)
// =========================================================================

#[derive(Serialize, Clone)]
struct SiswaTanggunganCell {
    tagihan_id: u64,
    jenis_transaksi_id: u32,
    jenis_nama: String,
    nominal: f64,
    terbayar: f64,
    sisa: f64,
    keterangan: String,
}

#[derive(Deserialize)]
struct TanggunganCellInput {
    #[serde(default)]
    tagihan_id: u64,
    #[serde(default)]
    jenis_transaksi_id: u32,
    #[serde(default)]
    nominal: f64,
    #[serde(default)]
    keterangan: String,
}

#[derive(Serialize)]
struct SiswaRow {
    id: u32,
    nis: String,
    nama_lengkap: String,
    kelas_id: u32,
    kelas_nama: String,
    status: String,
    nama_wali: String,
    hp_wali: String,
    is_alumni_tk: bool,
    potongan_alumni: f64,
    jml_tanggungan: usize,
    total_tanggungan: f64,
    sisa_tanggungan: f64,
    tahun_masuk: i64,
    tunggakan_lalu: f64,
    saldo_total: f64,
}

#[derive(Serialize)]
struct RincianCell {
    ta_nama: String,
    nama: String,
    periode_bulan: i64,
    nominal: f64,
    terbayar: f64,
    sisa: f64,
    status: String,
    lalu: bool,
}

#[derive(Deserialize)]
pub struct SiswaFilter {
    pub q: Option<String>,
}

pub async fn siswa_index(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(filter): Query<SiswaFilter>,
) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "siswa", flash).await;

    let keyword = filter.q.as_deref().unwrap_or("").trim().to_string();
    let like_kw = format!("%{}%", keyword);

    // Tahun ajaran aktif (tanggungan tahun ajaran lain dianggap tunggakan tahun sebelumnya)
    let (ta_aktif_id, tahun_aktif): (u32, i64) = sqlx::query(
        "SELECT id, CAST(YEAR(tanggal_mulai) AS SIGNED) AS thn FROM tahun_ajaran \
         WHERE deleted_at IS NULL ORDER BY is_active DESC, id DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()
    .map(|r| (r.try_get("id").unwrap_or(0), r.try_get::<i64, _>("thn").unwrap_or(0)))
    .unwrap_or((0, chrono::Local::now().format("%Y").to_string().parse().unwrap_or(2026)));

    // Muat seluruh tanggungan aktif per siswa
    let tag_rows = sqlx::query(
        "SELECT t.id, t.siswa_id, t.jenis_transaksi_id, t.nama_item_snapshot, \
                CAST(t.nominal_netto AS DOUBLE) AS nominal, \
                CAST(t.total_terbayar AS DOUBLE) AS terbayar, \
                CAST(t.sisa_tagihan AS DOUBLE) AS sisa, \
                COALESCE(t.catatan, COALESCE(t.keterangan_diskon, '')) AS ket, \
                t.tahun_ajaran_id, COALESCE(ta.nama, '-') AS ta_nama, \
                CAST(COALESCE(t.periode_bulan, 0) AS SIGNED) AS bln, t.status AS st \
         FROM tagihan_siswa t LEFT JOIN tahun_ajaran ta ON ta.id = t.tahun_ajaran_id \
         WHERE t.status <> 'VOID' ORDER BY t.id ASC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut tanggungan_map: std::collections::HashMap<u32, Vec<SiswaTanggunganCell>> = std::collections::HashMap::new();
    let mut rincian_map: std::collections::HashMap<u32, Vec<RincianCell>> = std::collections::HashMap::new();
    let mut tunggakan_map: std::collections::HashMap<u32, f64> = std::collections::HashMap::new();
    for tr in tag_rows {
        let sid: u32 = tr.try_get("siswa_id").unwrap_or(0);
        let tid: u32 = tr.try_get("tahun_ajaran_id").unwrap_or(0);
        let nominal: f64 = tr.try_get("nominal").unwrap_or(0.0);
        let terbayar: f64 = tr.try_get("terbayar").unwrap_or(0.0);
        let sisa: f64 = tr.try_get("sisa").unwrap_or(0.0);
        let nama_item: String = tr.try_get("nama_item_snapshot").unwrap_or_default();
        let lalu = tid != ta_aktif_id;

        if lalu {
            if sisa <= 0.01 {
                continue;
            }
            *tunggakan_map.entry(sid).or_insert(0.0) += sisa;
        } else {
            tanggungan_map.entry(sid).or_default().push(SiswaTanggunganCell {
                tagihan_id: tr.try_get("id").unwrap_or(0),
                jenis_transaksi_id: tr.try_get("jenis_transaksi_id").unwrap_or(0),
                jenis_nama: nama_item.clone(),
                nominal,
                terbayar,
                sisa,
                keterangan: tr.try_get("ket").unwrap_or_default(),
            });
        }
        rincian_map.entry(sid).or_default().push(RincianCell {
            ta_nama: tr.try_get("ta_nama").unwrap_or_default(),
            nama: nama_item,
            periode_bulan: tr.try_get("bln").unwrap_or(0),
            nominal,
            terbayar,
            sisa,
            status: tr.try_get("st").unwrap_or_default(),
            lalu,
        });
    }

    let rows = sqlx::query(
        "SELECT s.id, COALESCE(s.nis, '') AS nis, s.nama_lengkap, \
                CAST(COALESCE(s.kelas_id, 0) AS SIGNED) AS kelas_id, COALESCE(k.nama_kelas, '-') AS kelas_nama, \
                s.status, COALESCE(s.nama_wali, '') AS nama_wali, COALESCE(s.hp_wali, '') AS hp_wali, \
                CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk, \
                CAST(COALESCE(s.potongan_alumni, 0) AS DOUBLE) AS potongan_alumni, \
                CAST(COALESCE(s.tahun_masuk, 0) AS SIGNED) AS tahun_masuk \
         FROM siswa s \
         LEFT JOIN kelas k ON k.id = s.kelas_id \
         WHERE s.deleted_at IS NULL AND (? = '' OR s.nama_lengkap LIKE ? OR s.nis LIKE ?) \
         ORDER BY s.nama_lengkap LIMIT 300",
    )
    .bind(&keyword)
    .bind(&like_kw)
    .bind(&like_kw)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let siswa_list: Vec<SiswaRow> = rows
        .into_iter()
        .map(|r| {
            let sid: u32 = r.try_get("id").unwrap_or(0);
            let cells = tanggungan_map.get(&sid);
            let jml = cells.map(|c| c.len()).unwrap_or(0);
            let tot: f64 = cells.map(|c| c.iter().map(|x| x.nominal).sum()).unwrap_or(0.0);
            let sisa: f64 = cells.map(|c| c.iter().map(|x| x.sisa).sum()).unwrap_or(0.0);
            let lalu: f64 = tunggakan_map.get(&sid).copied().unwrap_or(0.0);
            SiswaRow {
                id: sid,
                nis: r.try_get("nis").unwrap_or_default(),
                nama_lengkap: r.try_get("nama_lengkap").unwrap_or_default(),
                kelas_id: r.try_get::<i64, _>("kelas_id").unwrap_or(0) as u32,
                kelas_nama: r.try_get("kelas_nama").unwrap_or_default(),
                status: r.try_get("status").unwrap_or_default(),
                nama_wali: r.try_get("nama_wali").unwrap_or_default(),
                hp_wali: r.try_get("hp_wali").unwrap_or_default(),
                is_alumni_tk: r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0,
                potongan_alumni: r.try_get("potongan_alumni").unwrap_or(0.0),
                jml_tanggungan: jml,
                total_tanggungan: tot,
                sisa_tanggungan: sisa,
                tahun_masuk: r.try_get::<i64, _>("tahun_masuk").unwrap_or(0),
                tunggakan_lalu: lalu,
                saldo_total: sisa + lalu,
            }
        })
        .collect();

    let kelas_list: Vec<KelasRow> = sqlx::query(
        "SELECT id, kode, nama_kelas, tingkat, COALESCE(wali_kelas, '') AS wali_kelas FROM kelas WHERE deleted_at IS NULL AND is_active = 1 ORDER BY tingkat, nama_kelas",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| KelasRow {
        id: r.try_get("id").unwrap_or(0),
        kode: r.try_get("kode").unwrap_or_default(),
        nama_kelas: r.try_get("nama_kelas").unwrap_or_default(),
        tingkat: r.try_get("tingkat").unwrap_or(1),
        wali_kelas: r.try_get("wali_kelas").unwrap_or_default(),
    })
    .collect();

    let jenis_opts: Vec<JenisRow> = sqlx::query(
        "SELECT id, kode, nama, CAST(nominal_default AS DOUBLE) AS nominal_default, sifat_penagihan AS tipe \
         FROM jenis_transaksi WHERE deleted_at IS NULL AND is_active = 1 ORDER BY urutan ASC, nama ASC",
    )
    .fetch_all(&state.pool).await.unwrap_or_default()
    .into_iter()
    .map(|r| JenisRow {
        id: r.try_get("id").unwrap_or(0),
        kode: r.try_get("kode").unwrap_or_default(),
        nama: r.try_get("nama").unwrap_or_default(),
        nominal_default: r.try_get("nominal_default").unwrap_or(0.0),
        tipe: r.try_get("tipe").unwrap_or_else(|_| "SEKALI".to_string()),
    })
    .collect();

    let total_siswa = siswa_list.len();
    let init_payload = serde_json::json!({
        "jenis_list": jenis_opts,
        "tanggungan_map": tanggungan_map,
        "rincian_map": rincian_map,
        "tahun_aktif": tahun_aktif,
    });

    ctx.insert("siswa_list", &siswa_list);
    ctx.insert("kelas_list", &kelas_list);
    ctx.insert("total_siswa", &total_siswa);
    ctx.insert("search_q", &keyword);
    ctx.insert("siswa_init_json", &init_payload.to_string());

    (jar, render_html(&state, "master/siswa.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct SiswaForm {
    pub nis: Option<String>,
    pub nama_lengkap: String,
    pub kelas_id: Option<String>,
    pub status: Option<String>,
    pub nama_wali: Option<String>,
    pub hp_wali: Option<String>,
    pub is_alumni_tk: Option<String>,
    pub potongan_alumni: Option<String>,
    pub tahun_masuk: Option<String>,
    pub tanggungan_json: Option<String>,
}

fn parse_tahun_masuk(form: &SiswaForm) -> Option<u16> {
    form.tahun_masuk
        .as_deref()
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|y| (1990..=2100).contains(y))
}

fn parse_alumni(form: &SiswaForm) -> (i8, f64) {
    let on = form.is_alumni_tk.as_deref().map(|s| matches!(s.trim(), "1" | "on" | "true")).unwrap_or(false);
    if !on {
        return (0, 0.0);
    }
    let pot = form.potongan_alumni.as_deref().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0).max(0.0).round();
    (1, pot)
}

async fn sync_siswa_tanggungan(
    pool: &sqlx::MySqlPool,
    siswa_id: u32,
    actor: &AuthUser,
    raw_json: Option<&str>,
) {
    let Some(json_str) = raw_json.map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    let Ok(cells) = serde_json::from_str::<Vec<TanggunganCellInput>>(json_str) else {
        return;
    };

    let ta_id: u32 = sqlx::query_scalar::<_, u32>(
        "SELECT id FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, id DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(1);

    let j_rows = sqlx::query(
        "SELECT id, nama, CAST(nominal_default AS DOUBLE) AS nom, sifat_penagihan AS tipe FROM jenis_transaksi WHERE deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let mut jenis_map: std::collections::HashMap<u32, (String, f64, String)> = std::collections::HashMap::new();
    for r in j_rows {
        let jid: u32 = r.try_get("id").unwrap_or(0);
        let jnama: String = r.try_get("nama").unwrap_or_default();
        let jnom: f64 = r.try_get("nom").unwrap_or(0.0);
        let jtipe: String = r.try_get("tipe").unwrap_or_default();
        jenis_map.insert(jid, (jnama, jnom, jtipe));
    }

    let keep_ids: std::collections::HashSet<u64> = cells
        .iter()
        .filter_map(|c| if c.tagihan_id > 0 && c.jenis_transaksi_id > 0 { Some(c.tagihan_id) } else { None })
        .collect();

    // Hapus (VOID) tanggungan lama yang dihapus dari cell (hanya jika belum ada pembayaran/cicilan)
    let existing_rows = sqlx::query(
        "SELECT id, CAST(total_terbayar AS DOUBLE) AS terbayar FROM tagihan_siswa WHERE siswa_id = ? AND tahun_ajaran_id = ? AND status <> 'VOID'",
    )
    .bind(siswa_id)
    .bind(ta_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    for er in existing_rows {
        let tid: u64 = er.try_get("id").unwrap_or(0);
        let terbayar: f64 = er.try_get("terbayar").unwrap_or(0.0);
        if !keep_ids.contains(&tid) && terbayar <= 0.0 {
            let _ = sqlx::query("UPDATE tagihan_siswa SET status = 'VOID' WHERE id = ? AND siswa_id = ? AND total_terbayar = 0")
                .bind(tid)
                .bind(siswa_id)
                .execute(pool)
                .await;
        }
    }

    let hari_ini = Local::now().format("%Y-%m-%d").to_string();
    let bln_ini = Local::now().format("%m").to_string().parse::<u8>().unwrap_or(1);
    let thn_ini = Local::now().format("%Y").to_string().parse::<u16>().unwrap_or(2026);

    for cell in cells {
        if cell.jenis_transaksi_id == 0 {
            continue;
        }
        let Some((j_nama, j_default, j_tipe)) = jenis_map.get(&cell.jenis_transaksi_id).cloned() else {
            continue;
        };
        let ket_trimmed = cell.keterangan.trim();
        let ket_opt = if ket_trimmed.is_empty() { None } else { Some(ket_trimmed) };

        if cell.tagihan_id > 0 {
            let cur_row = sqlx::query(
                "SELECT CAST(total_terbayar AS DOUBLE) AS terbayar FROM tagihan_siswa WHERE id = ? AND siswa_id = ? LIMIT 1",
            )
            .bind(cell.tagihan_id)
            .bind(siswa_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();

            if let Some(cr) = cur_row {
                let terbayar: f64 = cr.try_get("terbayar").unwrap_or(0.0);
                let netto = cell.nominal.round().max(terbayar).max(0.0);
                let (nom_awal, diskon, ket_diskon) = if netto + 0.01 < j_default {
                    (
                        j_default,
                        j_default - netto,
                        Some(if ket_trimmed.is_empty() { "Potongan / Penyesuaian" } else { ket_trimmed }),
                    )
                } else {
                    (netto, 0.0, None)
                };
                let sisa = (netto - terbayar).max(0.0);
                let st = if sisa <= 0.01 {
                    "PAID"
                } else if terbayar > 0.0 {
                    "PARTIAL"
                } else {
                    "UNPAID"
                };

                let _ = sqlx::query(
                    "UPDATE tagihan_siswa \
                     SET jenis_transaksi_id = ?, nama_item_snapshot = ?, nominal_awal = ?, diskon_snapshot = ?, keterangan_diskon = ?, \
                         nominal_netto = ?, sisa_tagihan = ?, status = ?, catatan = ? \
                     WHERE id = ? AND siswa_id = ?",
                )
                .bind(cell.jenis_transaksi_id)
                .bind(&j_nama)
                .bind(nom_awal)
                .bind(diskon)
                .bind(ket_diskon)
                .bind(netto)
                .bind(if st == "PAID" { 0.0 } else { sisa })
                .bind(st)
                .bind(ket_opt)
                .bind(cell.tagihan_id)
                .bind(siswa_id)
                .execute(pool)
                .await;
            }
        } else {
            let netto = cell.nominal.round().max(0.0);
            let (nom_awal, diskon, ket_diskon) = if netto + 0.01 < j_default {
                (
                    j_default,
                    j_default - netto,
                    Some(if ket_trimmed.is_empty() { "Potongan / Penyesuaian" } else { ket_trimmed }),
                )
            } else {
                (netto, 0.0, None)
            };
            let st = if netto <= 0.01 { "PAID" } else { "UNPAID" };
            let no_tagihan = format!("TGH-{}-{}", Local::now().format("%Y%m"), &Uuid::new_v4().to_string()[..6].to_uppercase());

            let _ = sqlx::query(
                "INSERT INTO tagihan_siswa \
                 (uuid, nomor_tagihan, siswa_id, tahun_ajaran_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, \
                  nominal_awal, diskon_snapshot, keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, operator_user_id, operator_name, catatan) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&no_tagihan)
            .bind(siswa_id)
            .bind(ta_id)
            .bind(cell.jenis_transaksi_id)
            .bind(&j_nama)
            .bind(if j_tipe == "BULANAN" { Some(bln_ini) } else { None })
            .bind(thn_ini)
            .bind(nom_awal)
            .bind(diskon)
            .bind(ket_diskon)
            .bind(netto)
            .bind(netto)
            .bind(&hari_ini)
            .bind(st)
            .bind(actor.id)
            .bind(&actor.nama_lengkap)
            .bind(ket_opt)
            .execute(pool)
            .await;
        }
    }
}

pub async fn siswa_store(State(state): State<AppState>, jar: CookieJar, Form(form): Form<SiswaForm>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let nama = form.nama_lengkap.trim();
    if nama.is_empty() {
        let jar = set_flash(jar, "error", "Nama lengkap siswa wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response();
    }
    let kelas_id: Option<u32> = form.kelas_id.as_deref().and_then(|s| s.trim().parse().ok()).filter(|&id| id > 0);
    let status = form.status.as_deref().unwrap_or("AKTIF");
    let uuid = Uuid::new_v4().to_string();

    let res = sqlx::query(
        "INSERT INTO siswa (uuid, nis, nama_lengkap, kelas_id, status, nama_wali, hp_wali, is_alumni_tk, potongan_alumni, tahun_masuk) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&uuid)
    .bind(form.nis.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(nama)
    .bind(kelas_id)
    .bind(status)
    .bind(form.nama_wali.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.hp_wali.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(parse_alumni(&form).0)
    .bind(parse_alumni(&form).1)
    .bind(parse_tahun_masuk(&form))
    .execute(&state.pool)
    .await;

    match res {
        Ok(ins) => {
            let new_siswa_id = ins.last_insert_id() as u32;
            sync_siswa_tanggungan(&state.pool, new_siswa_id, &actor, form.tanggungan_json.as_deref()).await;
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_SISWA", "siswa", Some(&uuid), nama, None).await;
            let jar = set_flash(jar, "success", &format!("Siswa {} beserta tanggungan pembayarannya berhasil disimpan.", nama));
            (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response()
        }
        Err(_) => {
            let jar = set_flash(jar, "error", "Gagal menambah siswa (NIS mungkin sudah terdaftar).");
            (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response()
        }
    }
}

pub async fn siswa_update(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<u32>,
    Form(form): Form<SiswaForm>,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let nama = form.nama_lengkap.trim();
    if nama.is_empty() {
        let jar = set_flash(jar, "error", "Nama lengkap siswa wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response();
    }
    let kelas_id: Option<u32> = form.kelas_id.as_deref().and_then(|s| s.trim().parse().ok()).filter(|&k| k > 0);
    let status = form.status.as_deref().unwrap_or("AKTIF");

    let res = sqlx::query(
        "UPDATE siswa SET nis = ?, nama_lengkap = ?, kelas_id = ?, status = ?, nama_wali = ?, hp_wali = ?, is_alumni_tk = ?, potongan_alumni = ?, tahun_masuk = ? \
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(form.nis.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(nama)
    .bind(kelas_id)
    .bind(status)
    .bind(form.nama_wali.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(form.hp_wali.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(parse_alumni(&form).0)
    .bind(parse_alumni(&form).1)
    .bind(parse_tahun_masuk(&form))
    .bind(id)
    .execute(&state.pool)
    .await;

    let jar = match res {
        Ok(_) => {
            sync_siswa_tanggungan(&state.pool, id, &actor, form.tanggungan_json.as_deref()).await;
            record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "UPDATE_SISWA", "siswa", None, nama, None).await;
            set_flash(jar, "success", &format!("Data siswa {} & tanggungannya berhasil diperbarui.", nama))
        }
        Err(_) => set_flash(jar, "error", "Gagal memperbarui siswa (NIS mungkin bentrok)."),
    };
    (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response()
}

pub async fn siswa_archive(State(state): State<AppState>, jar: CookieJar, Path(id): Path<u32>) -> Response {
    if let Err(resp) = require_operator(&state, &jar).await {
        return resp;
    }
    let suffix = format!("-DEL-{}", id);
    let _ = sqlx::query("UPDATE siswa SET nis = CASE WHEN nis IS NULL THEN NULL ELSE LEFT(CONCAT(nis, ?), 30) END, deleted_at = NOW() WHERE id = ?")
        .bind(&suffix)
        .bind(id)
        .execute(&state.pool)
        .await;
    let jar = set_flash(jar, "success", "Data siswa telah dihapus.");
    (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response()
}

fn cell_to_string(cell: Option<&Data>) -> String {
    match cell {
        Some(Data::String(s)) => s.trim().to_string(),
        Some(Data::Int(i)) => i.to_string(),
        Some(Data::Float(f)) => {
            if f.fract() == 0.0 {
                format!("{:.0}", f)
            } else {
                f.to_string()
            }
        }
        Some(other) => other.to_string().trim().to_string(),
        None => String::new(),
    }
}

pub async fn siswa_import_xlsx(
    State(state): State<AppState>,
    jar: CookieJar,
    mut multipart: Multipart,
) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let mut file_bytes: Option<Vec<u8>> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file_xlsx") {
            if let Ok(b) = field.bytes().await {
                if !b.is_empty() {
                    file_bytes = Some(b.to_vec());
                }
            }
        }
    }

    let Some(bytes) = file_bytes else {
        let jar = set_flash(jar, "error", "Pilih berkas Excel (.xlsx) terlebih dahulu.");
        return (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response();
    };

    let cursor = Cursor::new(bytes);
    let mut wb: Xlsx<_> = match open_workbook_from_rs(cursor) {
        Ok(w) => w,
        Err(e) => {
            let jar = set_flash(jar, "error", &format!("Berkas bukan Excel .xlsx yang valid: {}", e));
            return (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response();
        }
    };

    let sheet_name = wb.sheet_names().first().cloned().unwrap_or_default();
    let Ok(range) = wb.worksheet_range(&sheet_name) else {
        let jar = set_flash(jar, "error", "Sheet Excel tidak dapat dibaca.");
        return (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response();
    };

    // Muat kamus kelas untuk pencocokan nama/kode kelas saat impor Excel
    let kelas_rows = sqlx::query("SELECT id, kode, nama_kelas FROM kelas WHERE deleted_at IS NULL")
        .fetch_all(&state.pool)
        .await
        .unwrap_or_default();
    let mut kelas_lookup: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for kr in kelas_rows {
        let kid: u32 = kr.try_get("id").unwrap_or(0);
        let kkode: String = kr.try_get("kode").unwrap_or_default();
        let knama: String = kr.try_get("nama_kelas").unwrap_or_default();
        if !kkode.is_empty() {
            kelas_lookup.insert(kkode.trim().to_uppercase(), kid);
        }
        if !knama.is_empty() {
            kelas_lookup.insert(knama.trim().to_uppercase(), kid);
        }
    }

    let mut imported = 0u32;
    // Baris 1 = header: NIS | Nama Lengkap | Kelas | Status | Nama Walimurid | No HP / WA Wali
    for (idx, row) in range.rows().enumerate() {
        if idx == 0 {
            continue;
        }
        let nis = cell_to_string(row.first());
        let nama = cell_to_string(row.get(1));
        let kelas_str = cell_to_string(row.get(2)).to_uppercase();
        let status_raw = cell_to_string(row.get(3)).to_uppercase();
        let wali = cell_to_string(row.get(4));
        let hp = cell_to_string(row.get(5));

        if nama.is_empty() {
            continue;
        }

        let kelas_id = kelas_lookup.get(&kelas_str).copied();
        let status = match status_raw.as_str() {
            "CALON_PPDB" | "CALON PPDB" => "CALON_PPDB".to_string(),
            "AKTIF" | "LULUS" | "PINDAH" | "BATAL" => status_raw,
            _ => "AKTIF".to_string(),
        };

        let res = sqlx::query(
            "INSERT INTO siswa (uuid, nis, nama_lengkap, kelas_id, status, nama_wali, hp_wali) \
             VALUES (?, ?, ?, ?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE nama_lengkap = VALUES(nama_lengkap), kelas_id = COALESCE(VALUES(kelas_id), kelas_id), status = VALUES(status), nama_wali = VALUES(nama_wali), hp_wali = VALUES(hp_wali)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(if nis.is_empty() { None } else { Some(nis) })
        .bind(&nama)
        .bind(kelas_id)
        .bind(&status)
        .bind(if wali.is_empty() { None } else { Some(wali) })
        .bind(if hp.is_empty() { None } else { Some(hp) })
        .execute(&state.pool)
        .await;

        if res.is_ok() {
            imported += 1;
        }
    }

    record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "IMPORT_SISWA_XLSX", "siswa", None, &format!("Impor {} siswa dari .xlsx", imported), None).await;

    let jar = set_flash(jar, "success", &format!("Berhasil mengimpor {} data siswa dari Excel (.xlsx).", imported));
    (jar, Redirect::to(&state.url_path("/master/siswa"))).into_response()
}

// =========================================================================
// MASTER COA (510–600) & PAGU RKAS
// =========================================================================

#[derive(Serialize)]
struct CoaRkasRow {
    id: u32,
    kode_akun: String,
    nama_akun: String,
    tipe: String,
    level: u8,
    is_header: bool,
    pagu_anggaran: f64,
    mode_kontrol: String,
}

pub async fn coa_index(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "coa", flash).await;

    let active_ta_id: Option<u32> = sqlx::query_scalar(
        "SELECT id FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, tanggal_mulai DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let rows = sqlx::query(
        "SELECT c.id, c.kode_akun, c.nama_akun, c.tipe, c.level, c.is_header, \
                COALESCE(CAST(r.pagu_anggaran AS DOUBLE), 0) AS pagu_anggaran, \
                COALESCE(r.mode_kontrol, 'PERINGATAN') AS mode_kontrol \
         FROM coa_accounts c \
         LEFT JOIN rkas_anggaran r ON r.coa_id = c.id AND r.tahun_ajaran_id = ? \
         WHERE c.deleted_at IS NULL \
         ORDER BY c.kode_akun",
    )
    .bind(active_ta_id.unwrap_or(0))
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let coas: Vec<CoaRkasRow> = rows
        .into_iter()
        .map(|r| CoaRkasRow {
            id: r.try_get("id").unwrap_or(0),
            kode_akun: r.try_get("kode_akun").unwrap_or_default(),
            nama_akun: r.try_get("nama_akun").unwrap_or_default(),
            tipe: r.try_get("tipe").unwrap_or_default(),
            level: r.try_get("level").unwrap_or(1),
            is_header: r.try_get::<i8, _>("is_header").unwrap_or(0) != 0,
            pagu_anggaran: r.try_get("pagu_anggaran").unwrap_or(0.0),
            mode_kontrol: r.try_get("mode_kontrol").unwrap_or_else(|_| "PERINGATAN".to_string()),
        })
        .collect();

    let total_pagu: f64 = coas.iter().map(|c| c.pagu_anggaran).sum();

    ctx.insert("coas", &coas);
    ctx.insert("total_pagu", &total_pagu);
    ctx.insert("has_active_ta", &active_ta_id.is_some());

    (jar, render_html(&state, "master/coa.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct CoaForm {
    pub kode_akun: String,
    pub nama_akun: String,
    pub tipe: String,
    pub level: u8,
    pub is_header: Option<String>,
    pub pagu_anggaran: Option<f64>,
    pub mode_kontrol: Option<String>,
}

pub async fn coa_store(State(state): State<AppState>, jar: CookieJar, Form(form): Form<CoaForm>) -> Response {
    let actor = match require_operator(&state, &jar).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let uuid = Uuid::new_v4().to_string();
    let res = sqlx::query(
        "INSERT INTO coa_accounts (uuid, kode_akun, nama_akun, tipe, level, is_header, is_active) VALUES (?, ?, ?, ?, ?, ?, 1)",
    )
    .bind(&uuid)
    .bind(form.kode_akun.trim().to_uppercase())
    .bind(form.nama_akun.trim())
    .bind(&form.tipe)
    .bind(form.level.clamp(1, 5))
    .bind(if form.is_header.is_some() { 1i8 } else { 0i8 })
    .execute(&state.pool)
    .await;

    let Ok(insert_res) = res else {
        let jar = set_flash(jar, "error", "Gagal menambah akun COA (kode akun harus unik).");
        return (jar, Redirect::to(&state.url_path("/master/coa"))).into_response();
    };

    let coa_id = insert_res.last_insert_id() as u32;
    let pagu = form.pagu_anggaran.unwrap_or(0.0).max(0.0);

    if pagu > 0.0 {
        if let Ok(Some(ta_id)) = sqlx::query_scalar::<_, u32>(
            "SELECT id FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, tanggal_mulai DESC LIMIT 1",
        )
        .fetch_optional(&state.pool)
        .await
        {
            let mode = form.mode_kontrol.as_deref().unwrap_or("PERINGATAN");
            let _ = sqlx::query(
                "INSERT INTO rkas_anggaran (uuid, tahun_ajaran_id, coa_id, pagu_anggaran, mode_kontrol) VALUES (?, ?, ?, ?, ?) \
                 ON DUPLICATE KEY UPDATE pagu_anggaran = VALUES(pagu_anggaran), mode_kontrol = VALUES(mode_kontrol)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(ta_id)
            .bind(coa_id)
            .bind(pagu)
            .bind(mode)
            .execute(&state.pool)
            .await;
        }
    }

    record_audit(&state.pool, Some(actor.id), &actor.nama_lengkap, "WEB", None, "CREATE_COA", "coa_accounts", Some(&uuid), form.nama_akun.trim(), None).await;

    let jar = set_flash(jar, "success", &format!("Akun COA {} ({}) berhasil ditambahkan.", form.kode_akun.trim(), form.nama_akun.trim()));
    (jar, Redirect::to(&state.url_path("/master/coa"))).into_response()
}

pub async fn coa_archive(State(state): State<AppState>, jar: CookieJar, Path(id): Path<u32>) -> Response {
    if let Err(resp) = require_operator(&state, &jar).await {
        return resp;
    }
    let _ = sqlx::query("UPDATE coa_accounts SET is_active = 0, deleted_at = NOW() WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await;
    let jar = set_flash(jar, "success", "Akun COA telah diarsipkan.");
    (jar, Redirect::to(&state.url_path("/master/coa"))).into_response()
}
