use crate::auth::role_label;
use crate::branding::{load_branding, record_audit};
use crate::state::{sha256_hex, verify_password, AppState, APP_VERSION};
use crate::updater::{load_local_desktop_manifest, version_is_newer};
use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Local;
use rand::Rng;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Column, MySqlPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

fn request_origin(headers: &HeaderMap) -> (String, String) {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("127.0.0.1:8000")
        .to_string();
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    (host.clone(), format!("{}://{}", scheme, host))
}

fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    raw.strip_prefix("Bearer ")
        .or_else(|| raw.strip_prefix("bearer "))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

struct OperatorInfo {
    id: u32,
    uuid: String,
    username: String,
    nama_lengkap: String,
    jabatan: String,
    role: String,
}

async fn authenticate_bearer(pool: &MySqlPool, headers: &HeaderMap) -> Option<OperatorInfo> {
    let token = bearer_token(headers)?;
    let hash = sha256_hex(&token);
    let row = sqlx::query(
        "SELECT id, uuid, username, nama_lengkap, COALESCE(jabatan, '') AS jabatan, role \
         FROM users WHERE active_session_token = ? AND is_active = 1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(hash)
    .fetch_optional(pool)
    .await
    .ok()??;

    Some(OperatorInfo {
        id: row.try_get("id").ok()?,
        uuid: row.try_get("uuid").unwrap_or_default(),
        username: row.try_get("username").unwrap_or_default(),
        nama_lengkap: row.try_get("nama_lengkap").unwrap_or_default(),
        jabatan: row.try_get("jabatan").unwrap_or_default(),
        role: row.try_get("role").unwrap_or_else(|_| "admin_tu".to_string()),
    })
}

pub async fn server_status(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let (web_host, origin) = request_origin(&headers);
    let (db_online, db_error) = match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => (true, Value::Null),
        Err(e) => (false, Value::String(e.to_string())),
    };

    let branding = load_branding(&state, Some(&origin)).await;
    let desktop_local = load_local_desktop_manifest(&state).await;
    let download_url = if desktop_local.available {
        Some(format!("{}{}", origin, state.url_path("/api/v1/desktop/download")))
    } else {
        None
    };

    let now = Local::now();
    Json(json!({
        "status": if db_online { "success" } else { "degraded" },
        "engine": "rust-axum",
        "app": branding.short_name,
        "app_full_name": branding.full_name,
        "instansi": branding.instansi,
        "web_version": APP_VERSION,
        "branding": branding,
        "desktop_update": {
            "available": desktop_local.available,
            "version": desktop_local.version,
            "filename": desktop_local.filename,
            "size_bytes": desktop_local.size_bytes,
            "sha256": desktop_local.sha256,
            "download_url": download_url,
        },
        "timestamp": now.timestamp(),
        "server_time": now.format("%Y-%m-%d %H:%M:%S").to_string(),
        "web_host": web_host,
        "base_url": format!("{}{}", origin, state.config.base_path),
        "db": {
            "online": db_online,
            "driver": "mysql",
            "name": "siaap_db",
            "error": db_error,
        },
    }))
}

#[derive(Deserialize)]
pub struct XojoLoginReq {
    pub username: String,
    pub password: String,
    pub device_name: Option<String>,
}

#[derive(Deserialize)]
pub struct XojoQuickSwitchReq {
    pub username: String,
    pub pin: String,
    pub device_name: Option<String>,
}

fn random_token_64() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill(&mut bytes);
    hex::encode(bytes)
}

async fn issue_xojo_token(
    state: &AppState,
    origin: &str,
    op: OperatorInfo,
    device_name: &str,
    audit_action: &str,
) -> Response {
    let plain_token = random_token_64();
    let token_hash = sha256_hex(&plain_token);

    let _ = sqlx::query(
        "UPDATE users SET active_session_token = ?, active_device_name = ?, last_active_at = NOW() WHERE id = ?",
    )
    .bind(&token_hash)
    .bind(device_name)
    .bind(op.id)
    .execute(&state.pool)
    .await;

    record_audit(
        &state.pool,
        Some(op.id),
        &op.nama_lengkap,
        "XOJO",
        Some(device_name),
        audit_action,
        "users",
        Some(&op.uuid),
        &format!("Sesi Desktop aktif di perangkat {}", device_name),
        None,
    )
    .await;

    let branding = load_branding(state, Some(origin)).await;
    Json(json!({
        "status": "success",
        "token": plain_token,
        "user": {
            "id": op.id,
            "uuid": op.uuid,
            "username": op.username,
            "nama_lengkap": op.nama_lengkap,
            "jabatan": op.jabatan,
            "role": op.role,
            "role_label": role_label(&op.role),
        },
        "branding": branding,
    }))
    .into_response()
}

pub async fn xojo_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<XojoLoginReq>,
) -> Response {
    let (_, origin) = request_origin(&headers);
    let uname = req.username.trim().to_lowercase();

    let row = sqlx::query(
        "SELECT id, uuid, username, password, nama_lengkap, COALESCE(jabatan, '') AS jabatan, role \
         FROM users WHERE username = ? AND is_active = 1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&uname)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(row) = row else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "Username atau kata sandi salah." })),
        )
            .into_response();
    };

    let pass_hash: String = row.try_get("password").unwrap_or_default();
    if !verify_password(&req.password, &pass_hash) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "Username atau kata sandi salah." })),
        )
            .into_response();
    }

    let op = OperatorInfo {
        id: row.try_get("id").unwrap_or(0),
        uuid: row.try_get("uuid").unwrap_or_default(),
        username: row.try_get("username").unwrap_or_default(),
        nama_lengkap: row.try_get("nama_lengkap").unwrap_or_default(),
        jabatan: row.try_get("jabatan").unwrap_or_default(),
        role: row.try_get("role").unwrap_or_else(|_| "admin_tu".to_string()),
    };
    let dev = req.device_name.as_deref().unwrap_or("Xojo-Desktop");
    issue_xojo_token(&state, &origin, op, dev, "XOJO_LOGIN").await
}

pub async fn xojo_quick_switch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<XojoQuickSwitchReq>,
) -> Response {
    let (_, origin) = request_origin(&headers);
    let uname = req.username.trim().to_lowercase();

    let row = sqlx::query(
        "SELECT id, uuid, username, COALESCE(pin_hash, '') AS pin_hash, nama_lengkap, COALESCE(jabatan, '') AS jabatan, role \
         FROM users WHERE username = ? AND is_active = 1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&uname)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(row) = row else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "PIN petugas tidak valid atau belum diatur." })),
        )
            .into_response();
    };

    let pin_hash: String = row.try_get("pin_hash").unwrap_or_default();
    if pin_hash.is_empty() || !verify_password(&req.pin, &pin_hash) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "PIN petugas tidak valid atau belum diatur." })),
        )
            .into_response();
    }

    let op = OperatorInfo {
        id: row.try_get("id").unwrap_or(0),
        uuid: row.try_get("uuid").unwrap_or_default(),
        username: row.try_get("username").unwrap_or_default(),
        nama_lengkap: row.try_get("nama_lengkap").unwrap_or_default(),
        jabatan: row.try_get("jabatan").unwrap_or_default(),
        role: row.try_get("role").unwrap_or_else(|_| "admin_tu".to_string()),
    };
    let dev = req.device_name.as_deref().unwrap_or("Xojo-Desktop");
    issue_xojo_token(&state, &origin, op, dev, "XOJO_QUICK_SWITCH").await
}

async fn fetch_json_rows(pool: &MySqlPool, sql: &str) -> Vec<Value> {
    let rows = match sqlx::query(sql).fetch_all(pool).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("sync_pull query error: {e} | SQL: {sql}");
            return vec![];
        }
    };
    rows.into_iter()
        .map(|row| {
            let mut obj = serde_json::Map::new();
            for col in row.columns() {
                let name = col.name();
                let val: Value = if let Ok(v) = row.try_get::<Option<String>, _>(name) {
                    v.map(Value::String).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<i64>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<u64>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<u32>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<i32>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<i8>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<u8>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<u16>, _>(name) {
                    v.map(|n| json!(n)).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<Decimal>, _>(name) {
                    v.map(|d| json!(d.to_string())).unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveDate>, _>(name) {
                    v.map(|d| Value::String(d.format("%Y-%m-%d").to_string()))
                        .unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveDateTime>, _>(name) {
                    v.map(|d| Value::String(d.format("%Y-%m-%d %H:%M:%S").to_string()))
                        .unwrap_or(Value::Null)
                } else if let Ok(v) = row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>(name) {
                    v.map(|d| Value::String(d.format("%Y-%m-%d %H:%M:%S").to_string()))
                        .unwrap_or(Value::Null)
                } else {
                    Value::Null
                };
                obj.insert(name.to_string(), val);
            }
            Value::Object(obj)
        })
        .collect()
}

pub async fn sync_pull(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_, origin) = request_origin(&headers);
    if authenticate_bearer(&state.pool, &headers).await.is_none() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "Token sesi tidak valid." })),
        )
            .into_response();
    }

    let branding = load_branding(&state, Some(&origin)).await;

    let data = json!({
        "pengaturan": fetch_json_rows(&state.pool, "SELECT kunci, nilai, keterangan FROM pengaturan WHERE kunci NOT LIKE 'github_token%'").await,
        "users": fetch_json_rows(&state.pool, "SELECT id, uuid, username, nama_lengkap, nip_niy, jabatan, role, is_default_signatory, is_active FROM users WHERE deleted_at IS NULL").await,
        "tahun_ajaran": fetch_json_rows(&state.pool, "SELECT id, uuid, kode, nama, tanggal_mulai, tanggal_selesai, is_active FROM tahun_ajaran WHERE deleted_at IS NULL").await,
        "periode_akuntansi": fetch_json_rows(&state.pool, "SELECT id, uuid, tahun_ajaran_id, tahun, bulan, nama_periode, status FROM periode_akuntansi").await,
        "format_nomor_dokumen": fetch_json_rows(&state.pool, "SELECT id, uuid, kode_dokumen, prefix, pola, padding, reset_mode, last_period, last_seq FROM format_nomor_dokumen").await,
        "coa_accounts": fetch_json_rows(&state.pool, "SELECT id, uuid, parent_id, kode_akun, nama_akun, tipe, level, is_header, urutan, is_active FROM coa_accounts WHERE deleted_at IS NULL").await,
        "rkas_anggaran": fetch_json_rows(&state.pool, "SELECT id, uuid, tahun_ajaran_id, coa_id, pagu_anggaran, mode_kontrol, keterangan FROM rkas_anggaran").await,
        "jenis_transaksi": fetch_json_rows(&state.pool, "SELECT id, uuid, kode, nama, arah, coa_id, sifat_penagihan, trigger_otomatis, nominal_default, COALESCE(potongan_alumni_tk, 0) AS potongan_alumni_tk, max_termin_angsuran, jatuh_tempo_hari, is_active FROM jenis_transaksi WHERE deleted_at IS NULL").await,
        "rekening_kas_bank": fetch_json_rows(&state.pool, "SELECT id, uuid, kode, nama_akun, jenis, nama_bank, nomor_rekening, atas_nama, saldo_awal, is_active FROM rekening_kas_bank WHERE deleted_at IS NULL").await,
        "metode_pembayaran": fetch_json_rows(&state.pool, "SELECT id, uuid, kode, nama_metode, rekening_default_id, wajib_referensi, wajib_bukti_foto, is_active FROM metode_pembayaran WHERE deleted_at IS NULL").await,
        "kelas": fetch_json_rows(&state.pool, "SELECT id, uuid, kode, nama_kelas, tingkat, wali_kelas, is_active FROM kelas WHERE deleted_at IS NULL").await,
        "kategori_siswa": fetch_json_rows(&state.pool, "SELECT id, uuid, kode, nama_kategori, COALESCE(keterangan, '') AS keterangan, is_active FROM kategori_siswa WHERE deleted_at IS NULL").await,
        "asal_sekolah": fetch_json_rows(&state.pool, "SELECT id, uuid, nama_sekolah, COALESCE(alamat, '') AS alamat, is_internal_yayasan, is_active FROM asal_sekolah WHERE deleted_at IS NULL").await,
        "siswa": fetch_json_rows(&state.pool, "SELECT id, uuid, nis, nisn, nama_lengkap, kelas_id, kategori_siswa_id, asal_sekolah_id, COALESCE(is_alumni_tk, 0) AS is_alumni_tk, nama_wali, hp_wali, status FROM siswa WHERE deleted_at IS NULL").await,
        "tagihan_siswa": fetch_json_rows(&state.pool, "SELECT id, uuid, nomor_tagihan, siswa_id, tahun_ajaran_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, nominal_awal, diskon_snapshot, COALESCE(keterangan_diskon, '') AS keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, COALESCE(catatan, '') AS catatan FROM tagihan_siswa WHERE status <> 'VOID'").await,
        "printer_profiles": fetch_json_rows(&state.pool, "SELECT id, uuid, nama_profil, jalur_koneksi, target_port_nama, baud_rate, lebar_kertas, karakter_per_baris, auto_cut, open_cash_drawer, feed_lines, qr_mode, jumlah_copy, is_active FROM printer_profiles WHERE deleted_at IS NULL").await,
        "receipt_templates": fetch_json_rows(&state.pool, "SELECT id, uuid, nama_template, header_text, footer_text, tampil_logo, tampil_qr, tampil_petugas, karakter_garis, is_default FROM receipt_templates WHERE deleted_at IS NULL").await,
    });

    Json(json!({
        "status": "success",
        "server_time": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "branding": branding,
        "data": data,
    }))
    .into_response()
}

#[derive(Deserialize)]
pub struct SyncPushReq {
    pub device_code: String,
    pub source_channel: Option<String>,
    pub items: Vec<SyncPushItem>,
}

#[derive(Deserialize)]
pub struct SyncPushItem {
    pub idempotency_key: String,
    pub entity_type: String,
    pub entity_uuid: String,
    pub operator_name: Option<String>,
    pub client_created_at: Option<String>,
    pub payload: Value,
}

pub async fn sync_push(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SyncPushReq>,
) -> Response {
    let Some(operator) = authenticate_bearer(&state.pool, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "Token sesi tidak valid." })),
        )
            .into_response();
    };

    let channel = match req.source_channel.as_deref() {
        Some("XOJO_OFFLINE_SYNC") => "XOJO_OFFLINE_SYNC",
        _ => "XOJO_ONLINE",
    };

    let mut results = Vec::with_capacity(req.items.len());

    for item in req.items {
        let key = item.idempotency_key.clone();
        let tx_res: Result<&'static str, sqlx::Error> = async {
            let mut tx = state.pool.begin().await?;

            let existing = sqlx::query_scalar::<_, u64>(
                "SELECT id FROM sync_logs WHERE idempotency_key = ? FOR UPDATE",
            )
            .bind(&key)
            .fetch_optional(&mut *tx)
            .await?;

            if existing.is_some() {
                tx.commit().await?;
                return Ok("DUPLICATE_IGNORED");
            }

            let op_name = item
                .operator_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&operator.nama_lengkap);
            let now_str = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            let occurred_at = item.client_created_at.as_deref().unwrap_or(&now_str);

            sqlx::query(
                "INSERT INTO sync_logs (idempotency_key, device_code, entity_type, entity_uuid, operator_user_id, operator_name, status, pesan, client_created_at) \
                 VALUES (?, ?, ?, ?, ?, ?, 'SYNCED', 'Diterima server SIAAP', ?)",
            )
            .bind(&key)
            .bind(&req.device_code)
            .bind(&item.entity_type)
            .bind(&item.entity_uuid)
            .bind(operator.id)
            .bind(op_name)
            .bind(occurred_at)
            .execute(&mut *tx)
            .await?;

            let judul = item
                .payload
                .get("judul")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Transaksi {}", item.entity_type));
            let ringkasan = item
                .payload
                .get("ringkasan")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Dicatat oleh {} via {}", op_name, req.device_code));
            let nominal: f64 = item
                .payload
                .get("nominal")
                .and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
                .unwrap_or(0.0);
            let rekening_nama = item.payload.get("rekening_nama").and_then(|v| v.as_str());
            let metode_nama = item.payload.get("metode_nama").and_then(|v| v.as_str());

            sqlx::query(
                "INSERT INTO notifikasi_aktivitas (uuid, tipe_aktivitas, judul, ringkasan, nominal, rekening_nama, metode_nama, operator_user_id, operator_name, source_channel, entity_type, entity_uuid, occurred_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(item.entity_type.to_uppercase())
            .bind(&judul)
            .bind(&ringkasan)
            .bind(nominal)
            .bind(rekening_nama)
            .bind(metode_nama)
            .bind(operator.id)
            .bind(op_name)
            .bind(channel)
            .bind(&item.entity_type)
            .bind(&item.entity_uuid)
            .bind(occurred_at)
            .execute(&mut *tx)
            .await?;

            tx.commit().await?;
            Ok("SYNCED")
        }
        .await;

        match tx_res {
            Ok(st) => results.push(json!({ "idempotency_key": key, "status": st })),
            Err(e) => results.push(json!({ "idempotency_key": key, "status": "FAILED", "message": e.to_string() })),
        }
    }

    Json(json!({
        "status": "success",
        "server_time": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "results": results,
    }))
    .into_response()
}

#[derive(Deserialize)]
pub struct DesktopLatestQuery {
    pub current_version: Option<String>,
}

pub async fn desktop_latest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<DesktopLatestQuery>,
) -> impl IntoResponse {
    let (_, origin) = request_origin(&headers);
    let manifest = load_local_desktop_manifest(&state).await;

    if !manifest.available {
        return Json(json!({
            "status": "success",
            "available": false,
            "update_required": false,
            "offline_mirror": true,
            "message": "Belum ada installer desktop (.exe) yang tersimpan di server lokal.",
        }));
    }

    let remote_ver = manifest.version.as_deref().unwrap_or("0.0.0");
    let update_required = match q.current_version.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(cur) => version_is_newer(remote_ver, cur),
        None => true,
    };

    Json(json!({
        "status": "success",
        "available": true,
        "update_required": update_required,
        "offline_mirror": true,
        "version": manifest.version,
        "tag": manifest.tag,
        "filename": manifest.filename,
        "size_bytes": manifest.size_bytes,
        "sha256": manifest.sha256,
        "downloaded_at": manifest.downloaded_at,
        "release_notes": manifest.release_notes,
        "download_url": format!("{}{}", origin, state.url_path("/api/v1/desktop/download")),
    }))
}

pub async fn desktop_download(State(state): State<AppState>) -> Response {
    let manifest = load_local_desktop_manifest(&state).await;
    let (Some(path), Some(filename)) = (manifest.file_path, manifest.filename) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "status": "error", "message": "Installer lokal belum tersedia. Unduh lewat Web Admin terlebih dahulu." })),
        )
            .into_response();
    };

    match tokio::fs::read(&path).await {
        Ok(bytes) => {
            let mut resp = Response::new(Body::from(bytes));
            let headers = resp.headers_mut();
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/vnd.microsoft.portable-executable"),
            );
            if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", filename)) {
                headers.insert(header::CONTENT_DISPOSITION, v);
            }
            if let Some(ver) = manifest.version.as_deref().and_then(|s| HeaderValue::from_str(s).ok()) {
                headers.insert("x-siaap-version", ver);
            }
            if let Some(sha) = manifest.sha256.as_deref().and_then(|s| HeaderValue::from_str(s).ok()) {
                headers.insert("x-siaap-file-sha256", sha);
            }
            resp
        }
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "status": "error", "message": "Berkas installer gagal dibaca dari penyimpanan lokal." })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
pub struct FeedQuery {
    pub after_id: Option<u64>,
    pub limit: Option<i64>,
}

pub async fn notifications_feed(
    State(state): State<AppState>,
    Query(q): Query<FeedQuery>,
) -> impl IntoResponse {
    let after_id = q.after_id.unwrap_or(0);
    let limit = q.limit.unwrap_or(20).clamp(1, 50);

    let rows = sqlx::query(
        "SELECT id, uuid, tipe_aktivitas, judul, COALESCE(ringkasan, '') AS ringkasan, \
                CAST(nominal AS DOUBLE) AS nominal, rekening_nama, metode_nama, operator_name, source_channel, \
                DATE_FORMAT(occurred_at, '%Y-%m-%d %H:%i:%s') AS occurred_at \
         FROM notifikasi_aktivitas \
         WHERE id > ? \
         ORDER BY id DESC LIMIT ?",
    )
    .bind(after_id)
    .bind(limit)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.try_get::<u64, _>("id").unwrap_or(0),
                "uuid": r.try_get::<String, _>("uuid").unwrap_or_default(),
                "tipe_aktivitas": r.try_get::<String, _>("tipe_aktivitas").unwrap_or_default(),
                "judul": r.try_get::<String, _>("judul").unwrap_or_default(),
                "ringkasan": r.try_get::<String, _>("ringkasan").unwrap_or_default(),
                "nominal": r.try_get::<f64, _>("nominal").unwrap_or(0.0),
                "rekening_nama": r.try_get::<Option<String>, _>("rekening_nama").ok().flatten(),
                "metode_nama": r.try_get::<Option<String>, _>("metode_nama").ok().flatten(),
                "operator_name": r.try_get::<String, _>("operator_name").unwrap_or_default(),
                "source_channel": r.try_get::<String, _>("source_channel").unwrap_or_default(),
                "occurred_at": r.try_get::<String, _>("occurred_at").unwrap_or_default(),
            })
        })
        .collect();

    let latest_id: u64 = sqlx::query_scalar::<_, Option<u64>>("SELECT MAX(id) FROM notifikasi_aktivitas")
        .fetch_one(&state.pool)
        .await
        .ok()
        .flatten()
        .unwrap_or(0);

    Json(json!({
        "status": "success",
        "latest_id": latest_id,
        "server_time": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "items": items,
    }))
}

#[derive(Serialize, Clone)]
pub struct ChartBarItem {
    pub kode: String,
    pub nama: String,
    pub arah: String,
    pub total_nominal: f64,
    pub jumlah_transaksi: i64,
}

#[derive(Serialize)]
pub struct DashboardChartPayload {
    pub period: String,
    pub period_label: String,
    pub arah: String,
    pub total_pemasukan: f64,
    pub total_pengeluaran: f64,
    pub total_transaksi: i64,
    pub items: Vec<ChartBarItem>,
}

fn period_date_filter(col: &str, period: &str) -> String {
    match period {
        "today" => format!("DATE({col}) = CURDATE()"),
        "year" => format!("YEAR({col}) = YEAR(CURDATE())"),
        "all" => "1 = 1".to_string(),
        _ => format!("YEAR({col}) = YEAR(CURDATE()) AND MONTH({col}) = MONTH(CURDATE())"),
    }
}

pub async fn fetch_dashboard_chart(
    pool: &MySqlPool,
    period_raw: &str,
    arah_raw: &str,
) -> DashboardChartPayload {
    let (period, period_label) = match period_raw {
        "today" => ("today", "Hari Ini"),
        "year" => ("year", "Tahun Ini"),
        "all" => ("all", "Semua Waktu"),
        _ => ("month", "Bulan Ini"),
    };
    let arah_filter = match arah_raw.to_uppercase().as_str() {
        "PEMASUKAN" => "PEMASUKAN",
        "PENGELUARAN" => "PENGELUARAN",
        _ => "ALL",
    };

    // 1. Muat master jenis_transaksi aktif agar urutan, nama, kode & arah akurat
    let master_rows = sqlx::query(
        "SELECT id, kode, nama, arah, urutan \
         FROM jenis_transaksi WHERE deleted_at IS NULL AND is_active = 1 \
         ORDER BY urutan ASC, nama ASC",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    struct Acc {
        kode: String,
        nama: String,
        arah: String,
        urutan: i32,
        nominal: f64,
        trx: i64,
    }

    let mut by_id: HashMap<u64, Acc> = HashMap::new();
    for r in master_rows {
        let id: u64 = r.try_get("id").unwrap_or(0);
        let raw_arah = r.try_get::<String, _>("arah").unwrap_or_else(|_| "PEMASUKAN_SISWA".to_string());
        let norm_arah = if raw_arah == "PENGELUARAN" {
            "PENGELUARAN".to_string()
        } else {
            "PEMASUKAN".to_string()
        };
        by_id.insert(
            id,
            Acc {
                kode: r.try_get("kode").unwrap_or_default(),
                nama: r.try_get("nama").unwrap_or_default(),
                arah: norm_arah,
                urutan: r.try_get("urutan").unwrap_or(0),
                nominal: 0.0,
                trx: 0,
            },
        );
    }

    let mut has_ledger_rows = false;

    // 2a. Pemasukan dari alokasi pembayaran tagihan siswa
    let f_bayar = period_date_filter("p.tanggal_bayar", period);
    let sql_alokasi = format!(
        "SELECT t.jenis_transaksi_id AS jid, \
                COALESCE(CAST(SUM(ap.nominal_alokasi) AS DOUBLE), 0) AS total_nom, \
                COUNT(DISTINCT p.id) AS jml \
         FROM alokasi_pembayaran ap \
         JOIN pembayaran p ON p.id = ap.pembayaran_id \
         JOIN tagihan_siswa t ON t.id = ap.tagihan_id \
         WHERE p.status = 'POSTED' AND {f_bayar} \
         GROUP BY t.jenis_transaksi_id"
    );
    if let Ok(rows) = sqlx::query(&sql_alokasi).fetch_all(pool).await {
        for r in rows {
            let jid: u64 = r.try_get("jid").unwrap_or(0);
            let nom: f64 = r.try_get("total_nom").unwrap_or(0.0);
            let jml: i64 = r.try_get("jml").unwrap_or(0);
            if nom > 0.0 || jml > 0 {
                has_ledger_rows = true;
            }
            if let Some(acc) = by_id.get_mut(&jid) {
                acc.nominal += nom;
                acc.trx += jml;
            }
        }
    }

    // 2b. Pemasukan langsung di tabel pembayaran (pemasukan umum / tanpa alokasi tagihan)
    let sql_pemasukan_direct = format!(
        "SELECT p.jenis_transaksi_id AS jid, \
                COALESCE(CAST(SUM(p.total_bayar) AS DOUBLE), 0) AS total_nom, \
                COUNT(*) AS jml \
         FROM pembayaran p \
         WHERE p.status = 'POSTED' AND p.jenis_transaksi_id IS NOT NULL \
           AND NOT EXISTS (SELECT 1 FROM alokasi_pembayaran ap WHERE ap.pembayaran_id = p.id) \
           AND {f_bayar} \
         GROUP BY p.jenis_transaksi_id"
    );
    if let Ok(rows) = sqlx::query(&sql_pemasukan_direct).fetch_all(pool).await {
        for r in rows {
            let jid: u64 = r.try_get("jid").unwrap_or(0);
            let nom: f64 = r.try_get("total_nom").unwrap_or(0.0);
            let jml: i64 = r.try_get("jml").unwrap_or(0);
            if nom > 0.0 || jml > 0 {
                has_ledger_rows = true;
            }
            if let Some(acc) = by_id.get_mut(&jid) {
                acc.nominal += nom;
                acc.trx += jml;
            }
        }
    }

    // 2c. Pengeluaran kas/bank per jenis transaksi
    let f_keluar = period_date_filter("e.tanggal_transaksi", period);
    let sql_keluar = format!(
        "SELECT e.jenis_transaksi_id AS jid, \
                COALESCE(CAST(SUM(e.nominal) AS DOUBLE), 0) AS total_nom, \
                COUNT(*) AS jml \
         FROM pengeluaran e \
         WHERE e.status = 'POSTED' AND e.jenis_transaksi_id IS NOT NULL AND {f_keluar} \
         GROUP BY e.jenis_transaksi_id"
    );
    if let Ok(rows) = sqlx::query(&sql_keluar).fetch_all(pool).await {
        for r in rows {
            let jid: u64 = r.try_get("jid").unwrap_or(0);
            let nom: f64 = r.try_get("total_nom").unwrap_or(0.0);
            let jml: i64 = r.try_get("jml").unwrap_or(0);
            if nom > 0.0 || jml > 0 {
                has_ledger_rows = true;
            }
            if let Some(acc) = by_id.get_mut(&jid) {
                acc.nominal += nom;
                acc.trx += jml;
            }
        }
    }

    let mut all_items: Vec<(i32, ChartBarItem)> = by_id
        .into_values()
        .map(|a| {
            (
                a.urutan,
                ChartBarItem {
                    kode: a.kode,
                    nama: a.nama,
                    arah: a.arah,
                    total_nominal: a.nominal,
                    jumlah_transaksi: a.trx,
                },
            )
        })
        .collect();

    // 3. Fallback cerdas dari notifikasi_aktivitas bila tabel pembayaran/pengeluaran masih kosong
    if !has_ledger_rows {
        let f_notif = period_date_filter("occurred_at", period);
        let sql_notif = format!(
            "SELECT tipe_aktivitas, \
                    COALESCE(CAST(SUM(nominal) AS DOUBLE), 0) AS total_nom, \
                    COUNT(*) AS jml \
             FROM notifikasi_aktivitas \
             WHERE {f_notif} \
             GROUP BY tipe_aktivitas \
             ORDER BY total_nom DESC"
        );
        if let Ok(rows) = sqlx::query(&sql_notif).fetch_all(pool).await {
            for r in rows {
                let tipe: String = r.try_get("tipe_aktivitas").unwrap_or_default();
                let nom: f64 = r.try_get("total_nom").unwrap_or(0.0);
                let jml: i64 = r.try_get("jml").unwrap_or(0);
                if tipe.trim().is_empty() {
                    continue;
                }
                let upper = tipe.to_uppercase();
                let arah = if upper.contains("KELUAR") || upper.contains("BELANJA") || upper.contains("BIAYA") {
                    "PENGELUARAN"
                } else {
                    "PEMASUKAN"
                };
                if let Some((_, existing)) = all_items.iter_mut().find(|(_, it)| {
                    it.kode.eq_ignore_ascii_case(&tipe) || it.nama.eq_ignore_ascii_case(&tipe)
                }) {
                    existing.total_nominal += nom;
                    existing.jumlah_transaksi += jml;
                } else {
                    all_items.push((
                        999,
                        ChartBarItem {
                            kode: upper.clone(),
                            nama: tipe.replace('_', " "),
                            arah: arah.to_string(),
                            total_nominal: nom,
                            jumlah_transaksi: jml,
                        },
                    ));
                }
            }
        }
    }

    let mut total_pemasukan = 0.0_f64;
    let mut total_pengeluaran = 0.0_f64;
    let mut total_transaksi = 0_i64;
    for (_, it) in &all_items {
        if it.arah == "PENGELUARAN" {
            total_pengeluaran += it.total_nominal;
        } else {
            total_pemasukan += it.total_nominal;
        }
        total_transaksi += it.jumlah_transaksi;
    }

    // Filter arah + urutkan nominal tertinggi dulu agar grafik langsung fokus
    let mut filtered: Vec<(i32, ChartBarItem)> = all_items
        .into_iter()
        .filter(|(_, it)| arah_filter == "ALL" || it.arah == arah_filter)
        .collect();

    filtered.sort_by(|a, b| {
        b.1.total_nominal
            .partial_cmp(&a.1.total_nominal)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
            .then_with(|| a.1.nama.cmp(&b.1.nama))
    });

    let items: Vec<ChartBarItem> = filtered.into_iter().take(10).map(|(_, it)| it).collect();

    DashboardChartPayload {
        period: period.to_string(),
        period_label: period_label.to_string(),
        arah: arah_filter.to_string(),
        total_pemasukan,
        total_pengeluaran,
        total_transaksi,
        items,
    }
}

#[derive(Deserialize)]
pub struct ChartQuery {
    pub period: Option<String>,
    pub arah: Option<String>,
}

pub async fn dashboard_chart(
    State(state): State<AppState>,
    Query(q): Query<ChartQuery>,
) -> impl IntoResponse {
    let payload = fetch_dashboard_chart(
        &state.pool,
        q.period.as_deref().unwrap_or("month"),
        q.arah.as_deref().unwrap_or("ALL"),
    )
    .await;
    Json(json!({
        "status": "success",
        "server_time": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "chart": payload,
    }))
}
