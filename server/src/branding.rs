use crate::state::AppState;
use serde::{Deserialize, Serialize};
use sqlx::{MySqlPool, Row};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Branding {
    pub short_name: String,
    pub full_name: String,
    pub display_name: String,
    pub tagline: String,
    pub instansi: String,
    pub yayasan: String,
    pub alamat: String,
    pub telepon: String,
    pub email: String,
    pub kota_cetak: String,
    pub app_path: String,
    pub logo_path: Option<String>,
    pub logo_url: Option<String>,
    pub logo_version: String,
}

pub async fn load_branding(state: &AppState, host_origin: Option<&str>) -> Branding {
    let mut map: HashMap<String, String> = HashMap::new();
    if let Ok(rows) = sqlx::query("SELECT kunci, COALESCE(nilai, '') AS nilai FROM pengaturan")
        .fetch_all(&state.pool)
        .await
    {
        for r in rows {
            let k: String = r.try_get("kunci").unwrap_or_default();
            let v: String = r.try_get("nilai").unwrap_or_default();
            map.insert(k, v);
        }
    }

    let get = |k: &str, def: &str| -> String {
        map.get(k)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| def.to_string())
    };

    let short_name = get("singkatan_aplikasi", "SIAAP");
    let full_name = get(
        "nama_aplikasi",
        "Sistem Informasi dan Aplikasi Administrasi Perbendaharaan",
    );
    let instansi = get("nama_instansi", "SD Kreatif Cendekia");
    let logo_rel = get("logo_aplikasi", "");
    let logo_ver = get("logo_version", "1");

    let logo_exists = !logo_rel.is_empty()
        && state
            .config
            .static_dir
            .join(logo_rel.trim_start_matches('/'))
            .is_file();

    let (logo_path, logo_url) = if logo_exists {
        let rel_url = state.url_path(&format!("/{}?v={}", logo_rel.trim_start_matches('/'), logo_ver));
        let full_url = match host_origin {
            Some(origin) if !origin.is_empty() => format!("{}{}", origin.trim_end_matches('/'), rel_url),
            _ => rel_url,
        };
        (Some(logo_rel), Some(full_url))
    } else {
        (None, None)
    };

    Branding {
        display_name: format!("{} — {}", short_name, instansi),
        short_name,
        full_name,
        tagline: get("tagline_aplikasi", "Administrasi Keuangan & Perbendaharaan Sekolah"),
        instansi,
        yayasan: map.get("nama_yayasan").cloned().unwrap_or_default(),
        alamat: map.get("alamat_instansi").cloned().unwrap_or_default(),
        telepon: map.get("telepon_instansi").cloned().unwrap_or_default(),
        email: map.get("email_instansi").cloned().unwrap_or_default(),
        kota_cetak: map.get("kota_cetak").cloned().unwrap_or_default(),
        app_path: get("app_path", "/siaap/"),
        logo_path,
        logo_url,
        logo_version: logo_ver,
    }
}

pub async fn upsert_setting(pool: &MySqlPool, kunci: &str, nilai: &str, keterangan: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO pengaturan (kunci, nilai, keterangan) VALUES (?, ?, ?) \
         ON DUPLICATE KEY UPDATE nilai = VALUES(nilai), keterangan = IF(VALUES(keterangan) <> '', VALUES(keterangan), keterangan)",
    )
    .bind(kunci)
    .bind(nilai)
    .bind(keterangan)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_setting(pool: &MySqlPool, kunci: &str) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>("SELECT nilai FROM pengaturan WHERE kunci = ? LIMIT 1")
        .bind(kunci)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .flatten()
}

pub async fn record_audit(
    pool: &MySqlPool,
    user_id: Option<u32>,
    operator_name: &str,
    channel: &str,
    device_code: Option<&str>,
    aksi: &str,
    entity_type: &str,
    entity_uuid: Option<&str>,
    keterangan: &str,
    ip_address: Option<&str>,
) {
    let _ = sqlx::query(
        "INSERT INTO audit_logs (uuid, user_id, operator_name, channel, device_code, aksi, entity_type, entity_uuid, keterangan, ip_address) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(user_id)
    .bind(operator_name)
    .bind(channel)
    .bind(device_code)
    .bind(aksi)
    .bind(entity_type)
    .bind(entity_uuid)
    .bind(keterangan)
    .bind(ip_address)
    .execute(pool)
    .await;
}
