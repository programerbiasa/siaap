use crate::auth::{base_context, current_user, render_html, role_label};
use crate::branding::{load_branding, record_audit};
use crate::pembayaran::nama_bulan_id;
use crate::state::{sha256_hex, AppState};
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use axum_extra::extract::cookie::CookieJar;
use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::Row;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Serialize)]
pub struct ClientOperator {
    pub id: u32,
    pub username: String,
    pub nama_lengkap: String,
    pub role: String,
    pub role_label: String,
}

async fn resolve_operator(
    state: &AppState,
    headers: &HeaderMap,
    jar: &CookieJar,
) -> Option<ClientOperator> {
    if let Some(u) = current_user(state, jar).await {
        if u.is_operator() {
            return Some(ClientOperator {
                id: u.id,
                username: u.username,
                nama_lengkap: u.nama_lengkap,
                role_label: u.role_label.clone(),
                role: u.role,
            });
        }
    }

    let auth_hdr = headers.get(header::AUTHORIZATION)?.to_str().ok()?.trim();
    let token = auth_hdr.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        return None;
    }
    let hashed = sha256_hex(token);
    let row = sqlx::query(
        "SELECT id, username, nama_lengkap, role FROM users \
         WHERE active_session_token = ? AND is_active = 1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&hashed)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()?;

    let role: String = row.try_get("role").unwrap_or_else(|_| "admin_tu".to_string());
    if !matches!(role.as_str(), "superadmin" | "admin_tu") {
        return None;
    }
    Some(ClientOperator {
        id: row.try_get("id").unwrap_or(0),
        username: row.try_get("username").unwrap_or_default(),
        nama_lengkap: row.try_get("nama_lengkap").unwrap_or_default(),
        role_label: role_label(&role).to_string(),
        role,
    })
}

fn origin_from_headers(headers: &HeaderMap) -> String {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("127.0.0.1:717");
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    format!("{}://{}", scheme, host)
}

// =========================================================================
// 1. PWA MANIFEST (/manifest.webmanifest) & SERVICE WORKER (/sw.js)
// =========================================================================

pub async fn pwa_manifest(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let origin = origin_from_headers(&headers);
    let branding = load_branding(&state, Some(&origin)).await;
    let base = &state.config.base_path;
    let start_url = format!("{}/kasir", base);
    let scope = if base.is_empty() { "/".to_string() } else { format!("{}/", base) };

    let icons = if let Some(ref logo_url) = branding.logo_url {
        json!([
            { "src": logo_url, "sizes": "192x192", "type": "image/png", "purpose": "any" },
            { "src": logo_url, "sizes": "512x512", "type": "image/png", "purpose": "any" }
        ])
    } else {
        json!([
            { "src": format!("{}/assets/pwa-icon.svg", base), "sizes": "any", "type": "image/svg+xml", "purpose": "any" }
        ])
    };

    let manifest = json!({
        "name": format!("{} — {}", branding.short_name, branding.instansi),
        "short_name": branding.short_name,
        "description": format!("Aplikasi Client Loket Pembayaran SPP & Portal Wali Murid — {}", branding.instansi),
        "start_url": start_url,
        "scope": scope,
        "display": "standalone",
        "orientation": "any",
        "background_color": "#0f172a",
        "theme_color": "#059669",
        "icons": icons,
    });

    let mut resp = Response::new(Body::from(manifest.to_string()));
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/manifest+json; charset=utf-8"),
    );
    resp
}

pub async fn pwa_icon_svg(State(state): State<AppState>) -> Response {
    let branding = load_branding(&state, None).await;
    let initials: String = branding
        .short_name
        .chars()
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
<rect width="256" height="256" rx="52" fill="#059669"/>
<text x="128" y="152" font-family="Arial,Helvetica,sans-serif" font-size="96" font-weight="bold" fill="#ffffff" text-anchor="middle">{}</text>
</svg>"##,
        initials
    );
    let mut resp = Response::new(Body::from(svg));
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/svg+xml; charset=utf-8"),
    );
    resp
}

pub async fn service_worker(State(state): State<AppState>) -> Response {
    let bp = &state.config.base_path;
    let js = format!(
        r#"const CACHE_NAME = 'siaap-pwa-v1';
const BP = '{bp}';
const CORE_URLS = [
  BP + '/kasir',
  BP + '/cek-tagihan',
  BP + '/assets/app.css',
  BP + '/assets/app.js',
  BP + '/assets/kasir.js',
  BP + '/manifest.webmanifest'
];

self.addEventListener('install', (event) => {{
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(CORE_URLS)).catch(() => {{}})
  );
  self.skipWaiting();
}});

self.addEventListener('activate', (event) => {{
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k)))
    )
  );
  self.clients.claim();
}});

self.addEventListener('fetch', (event) => {{
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;
  if (url.pathname.includes('/api/')) return;

  // Aset statis & logo -> Stale-While-Revalidate (cepat & offline-ready)
  if (url.pathname.includes('/assets/') || url.pathname.includes('/uploads/')) {{
    event.respondWith(
      caches.open(CACHE_NAME).then(async (cache) => {{
        const cached = await cache.match(req);
        const net = fetch(req).then((res) => {{
          if (res && res.ok) cache.put(req, res.clone());
          return res;
        }}).catch(() => cached);
        return cached || net;
      }})
    );
    return;
  }}

  // Halaman /kasir & /cek-tagihan -> Network-First dengan fallback cache saat offline/mati lampu
  if (url.pathname.endsWith('/kasir') || url.pathname.endsWith('/cek-tagihan')) {{
    event.respondWith(
      fetch(req).then((res) => {{
        if (res && res.ok) {{
          const copy = res.clone();
          caches.open(CACHE_NAME).then((c) => c.put(req, copy));
        }}
        return res;
      }}).catch(async () => {{
        const cached = await caches.match(req);
        return cached || caches.match(BP + '/kasir');
      }})
    );
  }}
}});
"#
    );

    let mut resp = Response::new(Body::from(js));
    let h = resp.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/javascript; charset=utf-8"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache"),
    );
    if let Ok(v) = HeaderValue::from_str(if bp.is_empty() { "/" } else { bp }) {
        h.insert("service-worker-allowed", v);
    }
    resp
}

// =========================================================================
// 2. APLIKASI CLIENT #1: LOKET KASIR TU WEB OFFLINE-FIRST (/kasir)
// =========================================================================

pub async fn kasir_page(State(state): State<AppState>, jar: CookieJar) -> Response {
    let user_opt = current_user(&state, &jar).await.filter(|u| u.is_operator());
    let mut ctx = base_context(&state, user_opt.as_ref(), "kasir", None).await;
    let op_json = match user_opt {
        Some(ref u) => serde_json::to_string(&ClientOperator {
            id: u.id,
            username: u.username.clone(),
            nama_lengkap: u.nama_lengkap.clone(),
            role: u.role.clone(),
            role_label: u.role_label.clone(),
        })
        .unwrap_or_else(|_| "null".to_string()),
        None => "null".to_string(),
    };
    ctx.insert("initial_operator_json", &op_json);
    render_html(&state, "client/kasir.html", &ctx).into_response()
}

#[derive(Serialize)]
struct KasirRiwayatItem {
    uuid: String,
    nomor_kuitansi: String,
    tanggal_bayar: String,
    nominal: f64,
    metode_nama: String,
    operator_name: String,
}

#[derive(Serialize)]
struct KasirTagihanItem {
    id: u64,
    uuid: String,
    nomor_tagihan: String,
    siswa_id: u32,
    jenis_transaksi_id: u32,
    jenis_nama: String,
    periode_bulan: Option<u8>,
    periode_tahun: Option<u16>,
    periode_label: String,
    nominal_awal: f64,
    diskon_snapshot: f64,
    keterangan_diskon: String,
    nominal_netto: f64,
    total_terbayar: f64,
    sisa_tagihan: f64,
    bisa_dicicil: bool,
    status: String,
    riwayat: Vec<KasirRiwayatItem>,
}

pub async fn client_bootstrap(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let Some(operator) = resolve_operator(&state, &headers, &jar).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "Silakan login petugas TU terlebih dahulu." })),
        )
            .into_response();
    };
    let origin = origin_from_headers(&headers);
    let branding = load_branding(&state, Some(&origin)).await;

    let kelas_list: Vec<Value> = sqlx::query(
        "SELECT id, kode, nama_kelas, tingkat FROM kelas WHERE deleted_at IS NULL AND is_active = 1 ORDER BY tingkat, urutan, nama_kelas",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|r| {
        json!({
            "id": r.try_get::<u32, _>("id").unwrap_or(0),
            "kode": r.try_get::<String, _>("kode").unwrap_or_default(),
            "nama_kelas": r.try_get::<String, _>("nama_kelas").unwrap_or_default(),
            "tingkat": r.try_get::<u8, _>("tingkat").unwrap_or(1),
        })
    })
    .collect();

    let metode_list: Vec<Value> = sqlx::query(
        "SELECT id, kode, nama_metode FROM metode_pembayaran WHERE deleted_at IS NULL AND is_active = 1 ORDER BY id ASC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|r| {
        json!({
            "id": r.try_get::<u32, _>("id").unwrap_or(0),
            "kode": r.try_get::<String, _>("kode").unwrap_or_default(),
            "nama_metode": r.try_get::<String, _>("nama_metode").unwrap_or_default(),
        })
    })
    .collect();

    let jenis_list: Vec<Value> = sqlx::query(
        "SELECT id, kode, nama, sifat_penagihan, CAST(nominal_default AS DOUBLE) AS nominal_default, \
                CAST(COALESCE(potongan_alumni_tk, 0) AS DOUBLE) AS potongan_alumni_tk, \
                CAST(COALESCE(max_termin_angsuran, 1) AS SIGNED) AS max_termin \
         FROM jenis_transaksi WHERE deleted_at IS NULL AND is_active = 1 ORDER BY urutan, nama",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|r| {
        let max_t: i64 = r.try_get("max_termin").unwrap_or(1);
        json!({
            "id": r.try_get::<u32, _>("id").unwrap_or(0),
            "kode": r.try_get::<String, _>("kode").unwrap_or_default(),
            "nama": r.try_get::<String, _>("nama").unwrap_or_default(),
            "sifat_penagihan": r.try_get::<String, _>("sifat_penagihan").unwrap_or_default(),
            "nominal_default": r.try_get::<f64, _>("nominal_default").unwrap_or(0.0),
            "potongan_alumni_tk": r.try_get::<f64, _>("potongan_alumni_tk").unwrap_or(0.0),
            "bisa_dicicil": max_t > 1,
        })
    })
    .collect();

    let siswa_list: Vec<Value> = sqlx::query(
        "SELECT s.id, s.uuid, COALESCE(s.nis, '-') AS nis, s.nama_lengkap, \
                CAST(COALESCE(s.kelas_id, 0) AS SIGNED) AS kelas_id, COALESCE(k.nama_kelas, '-') AS kelas_nama, \
                CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk, \
                COALESCE(s.nama_wali, '') AS nama_wali, COALESCE(s.hp_wali, '') AS hp_wali, s.status \
         FROM siswa s LEFT JOIN kelas k ON k.id = s.kelas_id \
         WHERE s.deleted_at IS NULL AND s.status IN ('AKTIF', 'CALON_PPDB') ORDER BY s.nama_lengkap",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|r| {
        json!({
            "id": r.try_get::<u32, _>("id").unwrap_or(0),
            "uuid": r.try_get::<String, _>("uuid").unwrap_or_default(),
            "nis": r.try_get::<String, _>("nis").unwrap_or_default(),
            "nama_lengkap": r.try_get::<String, _>("nama_lengkap").unwrap_or_default(),
            "kelas_id": r.try_get::<i64, _>("kelas_id").unwrap_or(0),
            "kelas_nama": r.try_get::<String, _>("kelas_nama").unwrap_or_default(),
            "is_alumni_tk": r.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0,
            "nama_wali": r.try_get::<String, _>("nama_wali").unwrap_or_default(),
            "hp_wali": r.try_get::<String, _>("hp_wali").unwrap_or_default(),
            "status": r.try_get::<String, _>("status").unwrap_or_default(),
        })
    })
    .collect();

    let alok_rows = sqlx::query(
        "SELECT ap.tagihan_id, p.uuid, p.nomor_kuitansi, \
                DATE_FORMAT(p.tanggal_bayar, '%Y-%m-%d %H:%i') AS tgl, \
                CAST(ap.nominal_alokasi AS DOUBLE) AS nominal, \
                COALESCE(m.nama_metode, 'Tunai') AS metode_nama, p.operator_name \
         FROM alokasi_pembayaran ap \
         JOIN pembayaran p ON p.id = ap.pembayaran_id \
         LEFT JOIN metode_pembayaran m ON m.id = p.metode_bayar_id \
         WHERE p.status = 'POSTED' ORDER BY p.id ASC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut riwayat_map: HashMap<u64, Vec<KasirRiwayatItem>> = HashMap::new();
    for r in alok_rows {
        let tid: u64 = r.try_get("tagihan_id").unwrap_or(0);
        riwayat_map.entry(tid).or_default().push(KasirRiwayatItem {
            uuid: r.try_get("uuid").unwrap_or_default(),
            nomor_kuitansi: r.try_get("nomor_kuitansi").unwrap_or_default(),
            tanggal_bayar: r.try_get("tgl").unwrap_or_default(),
            nominal: r.try_get("nominal").unwrap_or(0.0),
            metode_nama: r.try_get("metode_nama").unwrap_or_default(),
            operator_name: r.try_get("operator_name").unwrap_or_default(),
        });
    }

    let tagihan_rows = sqlx::query(
        "SELECT t.id, t.uuid, t.nomor_tagihan, t.siswa_id, t.jenis_transaksi_id, t.nama_item_snapshot, \
                t.periode_bulan, t.periode_tahun, \
                CAST(t.nominal_awal AS DOUBLE) AS nominal_awal, \
                CAST(t.diskon_snapshot AS DOUBLE) AS diskon_snapshot, \
                COALESCE(t.keterangan_diskon, '') AS keterangan_diskon, \
                CAST(t.nominal_netto AS DOUBLE) AS nominal_netto, \
                CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, \
                CAST(COALESCE(j.max_termin_angsuran, 1) AS SIGNED) AS max_termin, \
                t.status \
         FROM tagihan_siswa t \
         LEFT JOIN jenis_transaksi j ON j.id = t.jenis_transaksi_id \
         WHERE t.status <> 'VOID' ORDER BY t.id DESC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let tagihan_list: Vec<KasirTagihanItem> = tagihan_rows
        .into_iter()
        .map(|r| {
            let id: u64 = r.try_get("id").unwrap_or(0);
            let p_bln: Option<u8> = r.try_get("periode_bulan").ok().flatten();
            let p_thn: Option<u16> = r.try_get("periode_tahun").ok().flatten();
            let periode_label = match (p_bln, p_thn) {
                (Some(b), Some(y)) if (1..=12).contains(&b) => format!("{} {}", nama_bulan_id(b), y),
                (_, Some(y)) => format!("Tahun {}", y),
                _ => "Sekali Bayar".to_string(),
            };
            KasirTagihanItem {
                id,
                uuid: r.try_get("uuid").unwrap_or_default(),
                nomor_tagihan: r.try_get("nomor_tagihan").unwrap_or_default(),
                siswa_id: r.try_get("siswa_id").unwrap_or(0),
                jenis_transaksi_id: r.try_get("jenis_transaksi_id").unwrap_or(0),
                jenis_nama: r.try_get("nama_item_snapshot").unwrap_or_default(),
                periode_bulan: p_bln,
                periode_tahun: p_thn,
                periode_label,
                nominal_awal: r.try_get("nominal_awal").unwrap_or(0.0),
                diskon_snapshot: r.try_get("diskon_snapshot").unwrap_or(0.0),
                keterangan_diskon: r.try_get("keterangan_diskon").unwrap_or_default(),
                nominal_netto: r.try_get("nominal_netto").unwrap_or(0.0),
                total_terbayar: r.try_get("total_terbayar").unwrap_or(0.0),
                sisa_tagihan: r.try_get("sisa_tagihan").unwrap_or(0.0),
                bisa_dicicil: r.try_get::<i64, _>("max_termin").unwrap_or(1) > 1,
                status: r.try_get("status").unwrap_or_default(),
                riwayat: riwayat_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect();

    Json(json!({
        "status": "success",
        "server_time": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "operator": operator,
        "branding": branding,
        "kelas": kelas_list,
        "metode_pembayaran": metode_list,
        "jenis_transaksi": jenis_list,
        "siswa": siswa_list,
        "tagihan_siswa": tagihan_list,
    }))
    .into_response()
}

// --- SINKRONISASI TRANSAKSI OFFLINE-FIRST WEB CLIENT (ACID + IDEMPOTENT) ---

#[derive(Deserialize)]
pub struct ClientSyncReq {
    pub device_code: Option<String>,
    pub items: Vec<ClientSyncAction>,
}

#[derive(Deserialize)]
pub struct ClientSyncAction {
    pub idempotency_key: String,
    pub action_type: String,
    pub entity_uuid: String,
    pub client_created_at: Option<String>,
    pub payload: Value,
}

pub async fn client_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Json(req): Json<ClientSyncReq>,
) -> Response {
    let Some(operator) = resolve_operator(&state, &headers, &jar).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "status": "error", "message": "Sesi berakhir, silakan login ulang." })),
        )
            .into_response();
    };

    let dev_code = req
        .device_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("WEB-KASIR");

    let active_ta_id: u32 = sqlx::query_scalar::<_, u32>(
        "SELECT id FROM tahun_ajaran WHERE deleted_at IS NULL ORDER BY is_active DESC, id DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(1);

    let default_rek_id: u32 = sqlx::query_scalar::<_, u32>(
        "SELECT id FROM rekening_kas_bank WHERE deleted_at IS NULL ORDER BY id ASC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(1);

    let mut results = Vec::with_capacity(req.items.len());

    for item in req.items {
        let key = item.idempotency_key.trim().to_string();
        if key.is_empty() || key.len() > 36 {
            results.push(json!({
                "idempotency_key": item.idempotency_key,
                "status": "FAILED",
                "message": "idempotency_key tidak valid."
            }));
            continue;
        }

        let now_local = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let occurred_at = item
            .client_created_at
            .as_deref()
            .filter(|s| s.len() >= 10)
            .unwrap_or(&now_local)
            .to_string();

        let tx_out: Result<Value, String> = async {
            let mut tx = state.pool.begin().await.map_err(|e| e.to_string())?;

            let existing = sqlx::query_scalar::<_, u64>(
                "SELECT id FROM sync_logs WHERE idempotency_key = ? FOR UPDATE",
            )
            .bind(&key)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

            if existing.is_some() {
                tx.commit().await.map_err(|e| e.to_string())?;
                return Ok(json!({ "idempotency_key": key, "status": "DUPLICATE_IGNORED" }));
            }

            match item.action_type.as_str() {
                "CREATE_TAGIHAN" => {
                    let siswa_id = item.payload.get("siswa_id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    let jenis_id = item.payload.get("jenis_transaksi_id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    let bln = item.payload.get("periode_bulan").and_then(|v| v.as_u64()).map(|n| n as u8).filter(|&b| (1..=12).contains(&b));
                    let thn = item.payload.get("periode_tahun").and_then(|v| v.as_u64()).map(|n| n as u16).or(Some(Local::now().year() as u16));
                    let catatan = item.payload.get("catatan").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty());

                    let sr = sqlx::query(
                        "SELECT nama_lengkap, CAST(COALESCE(is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk FROM siswa WHERE id = ? AND deleted_at IS NULL",
                    )
                    .bind(siswa_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "Siswa tidak ditemukan.".to_string())?;

                    let is_alumni = sr.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0;

                    let jr = sqlx::query(
                        "SELECT nama, sifat_penagihan, CAST(nominal_default AS DOUBLE) AS nom, CAST(COALESCE(potongan_alumni_tk, 0) AS DOUBLE) AS pot \
                         FROM jenis_transaksi WHERE id = ? AND deleted_at IS NULL",
                    )
                    .bind(jenis_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "Jenis pembayaran tidak ditemukan.".to_string())?;

                    let jenis_nama: String = jr.try_get("nama").unwrap_or_default();
                    let sifat: String = jr.try_get("sifat_penagihan").unwrap_or_default();
                    let nominal_awal: f64 = jr.try_get("nom").unwrap_or(0.0);
                    let pot_alumni: f64 = jr.try_get("pot").unwrap_or(0.0);
                    let eff_bln = if sifat == "BULANAN" { bln.or(Some(Local::now().month() as u8)) } else { None };

                    let (diskon, ket_diskon) = if is_alumni && pot_alumni > 0.0 {
                        (pot_alumni.min(nominal_awal), Some("Potongan Alumni TK"))
                    } else {
                        (0.0, None)
                    };
                    let netto = (nominal_awal - diskon).max(0.0);
                    let no_tagihan = item
                        .payload
                        .get("nomor_tagihan")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .unwrap_or_else(|| format!("TGH-{}", &Uuid::new_v4().to_string()[..8].to_uppercase()));
                    let hari_ini = Local::now().format("%Y-%m-%d").to_string();
                    let status_awal = if netto <= 0.0 { "PAID" } else { "UNPAID" };

                    let ins = sqlx::query(
                        "INSERT INTO tagihan_siswa \
                         (uuid, nomor_tagihan, siswa_id, tahun_ajaran_id, jenis_transaksi_id, nama_item_snapshot, periode_bulan, periode_tahun, \
                          nominal_awal, diskon_snapshot, keterangan_diskon, nominal_netto, total_terbayar, sisa_tagihan, tanggal_terbit, status, operator_user_id, operator_name, catatan) \
                         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?, ?, ?)",
                    )
                    .bind(&item.entity_uuid)
                    .bind(&no_tagihan)
                    .bind(siswa_id)
                    .bind(active_ta_id)
                    .bind(jenis_id)
                    .bind(&jenis_nama)
                    .bind(eff_bln)
                    .bind(thn)
                    .bind(nominal_awal)
                    .bind(diskon)
                    .bind(ket_diskon)
                    .bind(netto)
                    .bind(netto)
                    .bind(&hari_ini)
                    .bind(status_awal)
                    .bind(operator.id)
                    .bind(&operator.nama_lengkap)
                    .bind(catatan)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    sqlx::query(
                        "INSERT INTO sync_logs (idempotency_key, device_code, entity_type, entity_uuid, operator_user_id, operator_name, status, pesan, client_created_at) \
                         VALUES (?, ?, 'tagihan_siswa', ?, ?, ?, 'SYNCED', 'Tagihan dibuat via Web Kasir', ?)",
                    )
                    .bind(&key)
                    .bind(dev_code)
                    .bind(&item.entity_uuid)
                    .bind(operator.id)
                    .bind(&operator.nama_lengkap)
                    .bind(&occurred_at)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    tx.commit().await.map_err(|e| e.to_string())?;
                    Ok(json!({
                        "idempotency_key": key,
                        "status": "SYNCED",
                        "tagihan_id": ins.last_insert_id(),
                        "tagihan_uuid": item.entity_uuid,
                    }))
                }

                "BAYAR_CICILAN" => {
                    let tagihan_uuid = item.payload.get("tagihan_uuid").and_then(|v| v.as_str()).unwrap_or("");
                    let tagihan_id_hint = item.payload.get("tagihan_id").and_then(|v| v.as_u64()).unwrap_or(0);
                    let nominal = item.payload.get("nominal_bayar").and_then(|v| v.as_f64()).unwrap_or(0.0).round();
                    let metode_id = item.payload.get("metode_bayar_id").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
                    let keterangan = item.payload.get("keterangan").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty());

                    if nominal <= 0.0 {
                        return Err("Nominal pembayaran harus > 0.".to_string());
                    }

                    let t_row = sqlx::query(
                        "SELECT t.id, t.siswa_id, t.jenis_transaksi_id, t.nama_item_snapshot, \
                                CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                                CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, \
                                t.status, s.nama_lengkap, COALESCE(j.kode, 'SPP') AS jenis_kode, \
                                CAST(COALESCE(j.max_termin_angsuran, 1) AS SIGNED) AS max_termin \
                         FROM tagihan_siswa t \
                         JOIN siswa s ON s.id = t.siswa_id \
                         LEFT JOIN jenis_transaksi j ON j.id = t.jenis_transaksi_id \
                         WHERE (t.uuid = ? OR (? > 0 AND t.id = ?)) LIMIT 1 FOR UPDATE",
                    )
                    .bind(tagihan_uuid)
                    .bind(tagihan_id_hint)
                    .bind(tagihan_id_hint)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "Tagihan tujuan tidak ditemukan.".to_string())?;

                    let tagihan_id: u64 = t_row.try_get("id").unwrap_or(0);
                    let status_now: String = t_row.try_get("status").unwrap_or_default();
                    if status_now == "PAID" || status_now == "VOID" {
                        return Err("Tagihan sudah lunas atau dibatalkan.".to_string());
                    }

                    let sisa: f64 = t_row.try_get("sisa_tagihan").unwrap_or(0.0);
                    let terbayar_lama: f64 = t_row.try_get("total_terbayar").unwrap_or(0.0);
                    let max_termin: i64 = t_row.try_get("max_termin").unwrap_or(1);

                    if nominal > sisa + 0.01 {
                        return Err("Nominal melebihi sisa tagihan.".to_string());
                    }
                    if max_termin <= 1 && nominal + 0.01 < sisa {
                        return Err("Jenis pembayaran ini harus dilunasi sekaligus.".to_string());
                    }

                    let mr = sqlx::query(
                        "SELECT m.id, m.nama_metode, m.rekening_default_id, COALESCE(r.nama_akun, 'Kas Tunai') AS rek_nama \
                         FROM metode_pembayaran m LEFT JOIN rekening_kas_bank r ON r.id = m.rekening_default_id \
                         WHERE m.id = ? LIMIT 1",
                    )
                    .bind(metode_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    let (eff_metode_id, metode_nama, rek_id, rek_nama) = match mr {
                        Some(r) => (
                            r.try_get::<u32, _>("id").unwrap_or(1),
                            r.try_get::<String, _>("nama_metode").unwrap_or_else(|_| "Tunai".to_string()),
                            r.try_get::<Option<u32>, _>("rekening_default_id").ok().flatten().unwrap_or(default_rek_id),
                            r.try_get::<String, _>("rek_nama").unwrap_or_else(|_| "Kas Tunai".to_string()),
                        ),
                        None => (1u32, "Tunai".to_string(), default_rek_id, "Kas Tunai".to_string()),
                    };

                    let siswa_id: u32 = t_row.try_get("siswa_id").unwrap_or(0);
                    let siswa_nama: String = t_row.try_get("nama_lengkap").unwrap_or_default();
                    let jenis_id: u32 = t_row.try_get("jenis_transaksi_id").unwrap_or(0);
                    let jenis_nama: String = t_row.try_get("nama_item_snapshot").unwrap_or_default();
                    let jenis_kode: String = t_row.try_get("jenis_kode").unwrap_or_default();

                    let terbayar_baru = terbayar_lama + nominal;
                    let sisa_baru = (sisa - nominal).max(0.0);
                    let is_lunas = sisa_baru <= 0.01;
                    let status_baru = if is_lunas { "PAID" } else { "PARTIAL" };

                    let no_kwt = item
                        .payload
                        .get("nomor_kuitansi")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .unwrap_or_else(|| format!("KWT-{}-{}", Local::now().format("%Y%m%d"), &Uuid::new_v4().to_string()[..6].to_uppercase()));

                    let ins_p = sqlx::query(
                        "INSERT INTO pembayaran \
                         (uuid, idempotency_key, nomor_kuitansi, kategori_penerimaan, siswa_id, jenis_transaksi_id, rekening_id, metode_bayar_id, \
                          tanggal_bayar, total_bayar, uang_diterima, kembalian, keterangan, status, operator_user_id, operator_name, device_code) \
                         VALUES (?, ?, ?, 'SISWA', ?, ?, ?, ?, ?, ?, ?, 0, ?, 'POSTED', ?, ?, ?)",
                    )
                    .bind(&item.entity_uuid)
                    .bind(&key)
                    .bind(&no_kwt)
                    .bind(siswa_id)
                    .bind(jenis_id)
                    .bind(rek_id)
                    .bind(eff_metode_id)
                    .bind(&occurred_at)
                    .bind(nominal)
                    .bind(nominal)
                    .bind(keterangan)
                    .bind(operator.id)
                    .bind(&operator.nama_lengkap)
                    .bind(dev_code)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    let pembayaran_id = ins_p.last_insert_id();

                    sqlx::query(
                        "INSERT INTO alokasi_pembayaran (uuid, pembayaran_id, tagihan_id, nominal_alokasi) VALUES (?, ?, ?, ?)",
                    )
                    .bind(Uuid::new_v4().to_string())
                    .bind(pembayaran_id)
                    .bind(tagihan_id)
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
                    .bind(tagihan_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    let judul = format!(
                        "{} — {} ({})",
                        jenis_nama,
                        siswa_nama,
                        if is_lunas { "Lunas" } else { "Cicilan" }
                    );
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
                    .bind(operator.id)
                    .bind(&operator.nama_lengkap)
                    .bind(&item.entity_uuid)
                    .bind(&occurred_at)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    sqlx::query(
                        "INSERT INTO sync_logs (idempotency_key, device_code, entity_type, entity_uuid, operator_user_id, operator_name, status, pesan, client_created_at) \
                         VALUES (?, ?, 'pembayaran', ?, ?, ?, 'SYNCED', 'Pembayaran Loket Web Kasir', ?)",
                    )
                    .bind(&key)
                    .bind(dev_code)
                    .bind(&item.entity_uuid)
                    .bind(operator.id)
                    .bind(&operator.nama_lengkap)
                    .bind(&occurred_at)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?;

                    tx.commit().await.map_err(|e| e.to_string())?;
                    Ok(json!({
                        "idempotency_key": key,
                        "status": "SYNCED",
                        "pembayaran_uuid": item.entity_uuid,
                        "nomor_kuitansi": no_kwt,
                    }))
                }

                _ => Err("Tipe aksi sinkronisasi tidak dikenali.".to_string()),
            }
        }
        .await;

        match tx_out {
            Ok(val) => {
                record_audit(
                    &state.pool,
                    Some(operator.id),
                    &operator.nama_lengkap,
                    "WEB",
                    None,
                    "WEB_CLIENT_SYNC",
                    &item.action_type,
                    Some(&item.entity_uuid),
                    &format!("Sync {} ({})", item.action_type, key),
                    None,
                )
                .await;
                results.push(val);
            }
            Err(err_msg) => {
                results.push(json!({
                    "idempotency_key": key,
                    "status": "FAILED",
                    "message": err_msg,
                }));
            }
        }
    }

    Json(json!({
        "status": "success",
        "server_time": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "results": results,
    }))
    .into_response()
}

// =========================================================================
// 3. APLIKASI CLIENT #2: PORTAL CEK TAGIHAN WALI MURID (/cek-tagihan)
// =========================================================================

#[derive(Deserialize)]
pub struct CekTagihanQuery {
    pub nis: Option<String>,
    pub hp4: Option<String>,
}

#[derive(Serialize)]
struct WaliMuridSiswaInfo {
    nama_lengkap: String,
    nis: String,
    kelas_nama: String,
    is_alumni_tk: bool,
    nama_wali: String,
}

pub async fn cek_tagihan_page(
    State(state): State<AppState>,
    Query(q): Query<CekTagihanQuery>,
) -> Response {
    let mut ctx = base_context(&state, None, "cek_tagihan", None).await;
    let nis_q = q.nis.as_deref().unwrap_or("").trim().to_string();
    let hp4_q: String = q
        .hp4
        .as_deref()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    ctx.insert("nis_q", &nis_q);
    ctx.insert("hp4_q", &hp4_q);

    if nis_q.is_empty() {
        ctx.insert("searched", &false);
        return render_html(&state, "client/cek_tagihan.html", &ctx).into_response();
    }
    ctx.insert("searched", &true);

    let s_row = sqlx::query(
        "SELECT s.id, s.nama_lengkap, COALESCE(s.nis, '-') AS nis, \
                COALESCE(k.nama_kelas, '-') AS kelas_nama, \
                CAST(COALESCE(s.is_alumni_tk, 0) AS SIGNED) AS is_alumni_tk, \
                COALESCE(s.nama_wali, '-') AS nama_wali, COALESCE(s.hp_wali, '') AS hp_wali \
         FROM siswa s LEFT JOIN kelas k ON k.id = s.kelas_id \
         WHERE s.deleted_at IS NULL AND (s.nis = ? OR s.nisn = ?) LIMIT 1",
    )
    .bind(&nis_q)
    .bind(&nis_q)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(sr) = s_row else {
        ctx.insert("error_msg", &"Data siswa dengan NIS/NISN tersebut tidak ditemukan.");
        return render_html(&state, "client/cek_tagihan.html", &ctx).into_response();
    };

    let stored_hp_digits: String = sr
        .try_get::<String, _>("hp_wali")
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    if stored_hp_digits.len() >= 4 {
        let last4 = &stored_hp_digits[stored_hp_digits.len() - 4..];
        if hp4_q != last4 {
            ctx.insert(
                "error_msg",
                &"Untuk keamanan privasi, masukkan juga 4 angka terakhir Nomor HP/WA Wali yang terdaftar.",
            );
            ctx.insert("need_hp4", &true);
            return render_html(&state, "client/cek_tagihan.html", &ctx).into_response();
        }
    }

    let siswa_id: u32 = sr.try_get("id").unwrap_or(0);
    let siswa_info = WaliMuridSiswaInfo {
        nama_lengkap: sr.try_get("nama_lengkap").unwrap_or_default(),
        nis: sr.try_get("nis").unwrap_or_default(),
        kelas_nama: sr.try_get("kelas_nama").unwrap_or_default(),
        is_alumni_tk: sr.try_get::<i64, _>("is_alumni_tk").unwrap_or(0) != 0,
        nama_wali: sr.try_get("nama_wali").unwrap_or_default(),
    };

    let alok_rows = sqlx::query(
        "SELECT ap.tagihan_id, p.uuid, p.nomor_kuitansi, \
                DATE_FORMAT(p.tanggal_bayar, '%Y-%m-%d %H:%i') AS tgl, \
                CAST(ap.nominal_alokasi AS DOUBLE) AS nominal, \
                COALESCE(m.nama_metode, 'Tunai') AS metode_nama, p.operator_name \
         FROM alokasi_pembayaran ap \
         JOIN pembayaran p ON p.id = ap.pembayaran_id \
         JOIN tagihan_siswa t ON t.id = ap.tagihan_id \
         LEFT JOIN metode_pembayaran m ON m.id = p.metode_bayar_id \
         WHERE p.status = 'POSTED' AND t.siswa_id = ? ORDER BY p.id ASC",
    )
    .bind(siswa_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut riwayat_map: HashMap<u64, Vec<KasirRiwayatItem>> = HashMap::new();
    for r in alok_rows {
        let tid: u64 = r.try_get("tagihan_id").unwrap_or(0);
        riwayat_map.entry(tid).or_default().push(KasirRiwayatItem {
            uuid: r.try_get("uuid").unwrap_or_default(),
            nomor_kuitansi: r.try_get("nomor_kuitansi").unwrap_or_default(),
            tanggal_bayar: r.try_get("tgl").unwrap_or_default(),
            nominal: r.try_get("nominal").unwrap_or(0.0),
            metode_nama: r.try_get("metode_nama").unwrap_or_default(),
            operator_name: r.try_get("operator_name").unwrap_or_default(),
        });
    }

    let t_rows = sqlx::query(
        "SELECT t.id, t.uuid, t.nomor_tagihan, t.siswa_id, t.jenis_transaksi_id, t.nama_item_snapshot, \
                t.periode_bulan, t.periode_tahun, \
                CAST(t.nominal_awal AS DOUBLE) AS nominal_awal, \
                CAST(t.diskon_snapshot AS DOUBLE) AS diskon_snapshot, \
                COALESCE(t.keterangan_diskon, '') AS keterangan_diskon, \
                CAST(t.nominal_netto AS DOUBLE) AS nominal_netto, \
                CAST(t.total_terbayar AS DOUBLE) AS total_terbayar, \
                CAST(t.sisa_tagihan AS DOUBLE) AS sisa_tagihan, \
                CAST(COALESCE(j.max_termin_angsuran, 1) AS SIGNED) AS max_termin, t.status \
         FROM tagihan_siswa t LEFT JOIN jenis_transaksi j ON j.id = t.jenis_transaksi_id \
         WHERE t.siswa_id = ? AND t.status <> 'VOID' \
         ORDER BY FIELD(t.status, 'PARTIAL', 'UNPAID', 'PAID'), t.id DESC",
    )
    .bind(siswa_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let mut sum_diskon = 0.0_f64;
    let mut sum_netto = 0.0_f64;
    let mut sum_bayar = 0.0_f64;
    let mut sum_sisa = 0.0_f64;

    let tagihan_list: Vec<KasirTagihanItem> = t_rows
        .into_iter()
        .map(|r| {
            let id: u64 = r.try_get("id").unwrap_or(0);
            let diskon: f64 = r.try_get("diskon_snapshot").unwrap_or(0.0);
            let netto: f64 = r.try_get("nominal_netto").unwrap_or(0.0);
            let bayar: f64 = r.try_get("total_terbayar").unwrap_or(0.0);
            let sisa: f64 = r.try_get("sisa_tagihan").unwrap_or(0.0);
            sum_diskon += diskon;
            sum_netto += netto;
            sum_bayar += bayar;
            sum_sisa += sisa;

            let p_bln: Option<u8> = r.try_get("periode_bulan").ok().flatten();
            let p_thn: Option<u16> = r.try_get("periode_tahun").ok().flatten();
            let periode_label = match (p_bln, p_thn) {
                (Some(b), Some(y)) if (1..=12).contains(&b) => format!("{} {}", nama_bulan_id(b), y),
                (_, Some(y)) => format!("Tahun {}", y),
                _ => "Sekali Bayar".to_string(),
            };

            KasirTagihanItem {
                id,
                uuid: r.try_get("uuid").unwrap_or_default(),
                nomor_tagihan: r.try_get("nomor_tagihan").unwrap_or_default(),
                siswa_id,
                jenis_transaksi_id: r.try_get("jenis_transaksi_id").unwrap_or(0),
                jenis_nama: r.try_get("nama_item_snapshot").unwrap_or_default(),
                periode_bulan: p_bln,
                periode_tahun: p_thn,
                periode_label,
                nominal_awal: r.try_get("nominal_awal").unwrap_or(0.0),
                diskon_snapshot: diskon,
                keterangan_diskon: r.try_get("keterangan_diskon").unwrap_or_default(),
                nominal_netto: netto,
                total_terbayar: bayar,
                sisa_tagihan: sisa,
                bisa_dicicil: r.try_get::<i64, _>("max_termin").unwrap_or(1) > 1,
                status: r.try_get("status").unwrap_or_default(),
                riwayat: riwayat_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect();

    ctx.insert("siswa_info", &siswa_info);
    ctx.insert("tagihan_list", &tagihan_list);
    ctx.insert("sum_diskon", &sum_diskon);
    ctx.insert("sum_netto", &sum_netto);
    ctx.insert("sum_bayar", &sum_bayar);
    ctx.insert("sum_sisa", &sum_sisa);

    render_html(&state, "client/cek_tagihan.html", &ctx).into_response()
}

pub async fn cek_tagihan_kuitansi(
    State(state): State<AppState>,
    Path(pembayaran_uuid): Path<String>,
) -> Response {
    let mut ctx = base_context(&state, None, "cek_tagihan", None).await;

    let row = sqlx::query(
        "SELECT p.nomor_kuitansi, DATE_FORMAT(p.tanggal_bayar, '%Y-%m-%d %H:%i') AS tgl, \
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
         WHERE p.uuid = ? AND p.status = 'POSTED' LIMIT 1",
    )
    .bind(pembayaran_uuid.trim())
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some(r) = row else {
        return Redirect::to(&state.url_path("/cek-tagihan")).into_response();
    };

    let p_bln: Option<u8> = r.try_get("periode_bulan").ok().flatten();
    let p_thn: Option<u16> = r.try_get("periode_tahun").ok().flatten();
    let periode_label = match (p_bln, p_thn) {
        (Some(b), Some(y)) if (1..=12).contains(&b) => format!("{} {}", nama_bulan_id(b), y),
        (_, Some(y)) => format!("Tahun {}", y),
        _ => "Sekali Bayar".to_string(),
    };

    ctx.insert("public_mode", &true);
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
