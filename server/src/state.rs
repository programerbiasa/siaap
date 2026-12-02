use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tera::Tera;
use tokio::sync::RwLock;

type HmacSha256 = Hmac<Sha256>;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)]
pub struct AppConfig {
    pub base_path: String,
    pub secret: String,
    pub default_github_repo: String,
    pub default_web_prefix: String,
    pub default_desktop_prefix: String,
    pub static_dir: PathBuf,
    pub desktop_updates_dir: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RemoteReleaseAsset {
    pub tag: String,
    pub version: String,
    pub name: String,
    pub notes: String,
    pub published_at: Option<String>,
    pub asset_name: String,
    pub asset_size: u64,
    pub browser_download_url: String,
    pub asset_api_url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalDesktopManifest {
    pub available: bool,
    pub version: Option<String>,
    pub tag: Option<String>,
    pub filename: Option<String>,
    pub size_bytes: u64,
    pub sha256: Option<String>,
    pub downloaded_at: Option<String>,
    pub release_notes: Option<String>,
    #[serde(skip)]
    pub file_path: Option<PathBuf>,
}

impl Default for LocalDesktopManifest {
    fn default() -> Self {
        Self {
            available: false,
            version: None,
            tag: None,
            filename: None,
            size_bytes: 0,
            sha256: None,
            downloaded_at: None,
            release_notes: None,
            file_path: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GitHubCheckResult {
    pub checked_at: String,
    pub repo: String,
    pub installed_web_version: String,
    pub local_desktop: LocalDesktopManifest,
    pub remote_web: Option<RemoteReleaseAsset>,
    pub remote_desktop: Option<RemoteReleaseAsset>,
    pub web_has_update: bool,
    pub desktop_has_update: bool,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub tera: Arc<Tera>,
    pub config: Arc<AppConfig>,
    pub http: reqwest::Client,
    pub last_update_check: Arc<RwLock<Option<GitHubCheckResult>>>,
}

impl AppState {
    pub fn url_path(&self, path: &str) -> String {
        let base = self.config.base_path.trim_end_matches('/');
        let clean = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{}", path)
        };
        if base.is_empty() {
            clean
        } else {
            format!("{}{}", base, clean)
        }
    }
}

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn verify_password(plain: &str, hash: &str) -> bool {
    // PHP bcrypt menghasilkan prefix $2y$; crate bcrypt Rust menerima $2b$ / $2a$
    let normalized = if let Some(rest) = hash.strip_prefix("$2y$") {
        format!("$2b${}", rest)
    } else {
        hash.to_string()
    };
    bcrypt::verify(plain, &normalized).unwrap_or(false)
}

pub fn hash_password(plain: &str) -> Result<String, bcrypt::BcryptError> {
    bcrypt::hash(plain, 10)
}

pub fn sign_session_token(user_id: u32, secret: &str) -> String {
    let ts = chrono::Utc::now().timestamp();
    let payload = format!("{}.{}", user_id, ts);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC key");
    mac.update(payload.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());
    format!("{}.{}", payload, sig)
}

pub fn verify_session_token(token: &str, secret: &str) -> Option<u32> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let user_id: u32 = parts[0].parse().ok()?;
    let ts: i64 = parts[1].parse().ok()?;
    let sig_hex = parts[2];

    // Masa berlaku sesi 12 jam
    let now = chrono::Utc::now().timestamp();
    if (now - ts).abs() > 43200 {
        return None;
    }

    let payload = format!("{}.{}", parts[0], parts[1]);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(payload.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());
    if expected.len() == sig_hex.len()
        && expected
            .as_bytes()
            .iter()
            .zip(sig_hex.as_bytes())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
    {
        Some(user_id)
    } else {
        None
    }
}

pub fn format_rupiah(val: f64) -> String {
    format_rupiah_i64(val.round() as i64)
}

pub fn format_rupiah_i64(val: i64) -> String {
    let negative = val < 0;
    let abs_str = val.unsigned_abs().to_string();
    let mut out = String::new();
    for (idx, ch) in abs_str.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if negative {
        format!("-Rp {}", formatted)
    } else {
        format!("Rp {}", formatted)
    }
}

pub fn tera_rupiah_filter(
    value: &tera::Value,
    _args: &HashMap<String, tera::Value>,
) -> tera::Result<tera::Value> {
    let n: f64 = match value {
        tera::Value::Number(num) => num.as_f64().unwrap_or(0.0),
        tera::Value::String(s) => s.parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    };
    Ok(tera::Value::String(format_rupiah_i64(n.round() as i64)))
}

const BULAN_ID: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni",
    "Juli", "Agustus", "September", "Oktober", "November", "Desember",
];

/// Ubah "2026-12-03" atau "2026-12-03 06:08[:09]" menjadi "3 Desember 2026" (+ ", 06.08" bila ada jam).
/// Teks yang bukan format ISO dikembalikan apa adanya.
pub fn tanggal_id(raw: &str) -> String {
    let s = raw.trim();
    let (date_part, time_part) = match s.split_once(|c| c == ' ' || c == 'T') {
        Some((d, t)) => (d, Some(t)),
        None => (s, None),
    };
    let mut it = date_part.split('-');
    let (Some(y), Some(m), Some(d)) = (it.next(), it.next(), it.next()) else {
        return raw.to_string();
    };
    let (Ok(y), Ok(m), Ok(d)) = (y.parse::<u32>(), m.parse::<usize>(), d.parse::<u32>()) else {
        return raw.to_string();
    };
    if !(1..=12).contains(&m) || y < 1000 {
        return raw.to_string();
    }
    let base = format!("{} {} {}", d, BULAN_ID[m - 1], y);
    match time_part {
        Some(t) if t.len() >= 5 && !t.starts_with("00:00") => format!("{}, {}", base, t[..5].replace(':', ".")),
        _ => base,
    }
}

pub fn tanggal_id_sekarang(dengan_jam: bool) -> String {
    let fmt = if dengan_jam { "%Y-%m-%d %H:%M" } else { "%Y-%m-%d" };
    tanggal_id(&chrono::Local::now().format(fmt).to_string())
}

pub fn tera_tanggal_filter(
    value: &tera::Value,
    _args: &HashMap<String, tera::Value>,
) -> tera::Result<tera::Value> {
    match value {
        tera::Value::String(s) => Ok(tera::Value::String(tanggal_id(s))),
        other => Ok(other.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rupiah_and_session_and_php_bcrypt() {
        assert_eq!(format_rupiah_i64(450000), "Rp 450.000");
        assert_eq!(format_rupiah_i64(-90000), "-Rp 90.000");
        assert_eq!(tanggal_id("2026-12-03"), "3 Desember 2026");
        assert_eq!(tanggal_id("2026-01-15 06:08:09"), "15 Januari 2026, 06.08");
        assert_eq!(tanggal_id("bukan tanggal"), "bukan tanggal");

        let tok = sign_session_token(7, "rahasia-test");
        assert_eq!(verify_session_token(&tok, "rahasia-test"), Some(7));
        assert_eq!(verify_session_token(&tok, "salah"), None);

        let h = hash_password("admin123").unwrap();
        let php_style = h.replacen("$2b$", "$2y$", 1);
        assert!(verify_password("admin123", &php_style));
        assert!(!verify_password("salah", &php_style));
    }
}
