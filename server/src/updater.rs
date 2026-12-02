use crate::auth::{base_context, current_user, render_html, set_flash, take_flash};
use crate::branding::{get_setting, record_audit, upsert_setting};
use crate::state::{
    AppState, GitHubCheckResult, LocalDesktopManifest, RemoteReleaseAsset, APP_VERSION,
};
use axum::extract::State;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use axum_extra::extract::cookie::CookieJar;
use chrono::Local;
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

pub fn normalize_version(raw: &str, prefix: &str) -> String {
    let mut v = raw.trim();
    if !prefix.is_empty() {
        if let Some(stripped) = v.strip_prefix(prefix) {
            v = stripped;
        }
    }
    v = v.trim_start_matches(['v', 'V', '.', '-', '_']);
    let mut parts: Vec<&str> = v.split('.').take(3).collect();
    while parts.len() < 3 {
        parts.push("0");
    }
    let clean: Vec<String> = parts
        .into_iter()
        .map(|p| {
            let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                "0".to_string()
            } else {
                digits
            }
        })
        .collect();
    clean.join(".")
}

pub fn version_is_newer(remote: &str, local: &str) -> bool {
    let r = semver::Version::parse(&normalize_version(remote, ""));
    let l = semver::Version::parse(&normalize_version(local, ""));
    match (r, l) {
        (Ok(rv), Ok(lv)) => rv > lv,
        _ => remote.trim() != local.trim(),
    }
}

pub fn sanitize_exe_filename(raw: &str) -> Result<String, String> {
    let base = std::path::Path::new(raw.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("SIAAP-Desktop-Setup.exe");
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    if !clean.to_lowercase().ends_with(".exe") {
        return Err("Aset installer desktop harus berakhiran .exe.".to_string());
    }
    Ok(clean)
}

pub struct GitHubConfig {
    pub repo: String,
    pub web_prefix: String,
    pub desktop_prefix: String,
    pub token: Option<String>,
}

pub async fn load_github_config(state: &AppState) -> GitHubConfig {
    let repo = get_setting(&state.pool, "github_repo")
        .await
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| state.config.default_github_repo.clone());
    let web_prefix = get_setting(&state.pool, "github_web_prefix")
        .await
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| state.config.default_web_prefix.clone());
    let desktop_prefix = get_setting(&state.pool, "github_desktop_prefix")
        .await
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| state.config.default_desktop_prefix.clone());
    let token = get_setting(&state.pool, "github_token_plain")
        .await
        .filter(|s| !s.trim().is_empty());

    GitHubConfig {
        repo,
        web_prefix,
        desktop_prefix,
        token,
    }
}

pub async fn load_local_desktop_manifest(state: &AppState) -> LocalDesktopManifest {
    let Some(raw) = get_setting(&state.pool, "desktop_local_manifest").await else {
        return LocalDesktopManifest::default();
    };
    let Ok(mut m) = serde_json::from_str::<LocalDesktopManifest>(&raw) else {
        return LocalDesktopManifest::default();
    };
    let Some(fname) = m.filename.clone().and_then(|f| sanitize_exe_filename(&f).ok()) else {
        return LocalDesktopManifest::default();
    };
    let full = state.config.desktop_updates_dir.join(&fname);
    if !full.is_file() {
        return LocalDesktopManifest::default();
    }
    m.available = true;
    m.filename = Some(fname);
    m.file_path = Some(full);
    m
}

pub async fn check_github_releases(state: &AppState) -> Result<GitHubCheckResult, String> {
    let cfg = load_github_config(state).await;
    if cfg.repo.trim().is_empty() {
        return Err("Repositori GitHub belum diatur.".to_string());
    }

    let url = format!(
        "https://api.github.com/repos/{}/releases?per_page=15",
        cfg.repo.trim()
    );
    let mut req = state
        .http
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "SIAAP-Rust-Updater/1.0")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(tok) = &cfg.token {
        req = req.bearer_auth(tok);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Gagal menghubungi GitHub: {}", e))?;
    if !resp.status().is_success() {
        let code = resp.status();
        let body: Value = resp.json().await.unwrap_or_default();
        let msg = body
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Error");
        return Err(format!("Gagal memeriksa GitHub Releases ({}): {}", code, msg));
    }

    let releases: Vec<Value> = resp
        .json()
        .await
        .map_err(|e| format!("Respons GitHub bukan JSON valid: {}", e))?;

    let mut remote_web: Option<RemoteReleaseAsset> = None;
    let mut remote_desktop: Option<RemoteReleaseAsset> = None;

    for rel in releases {
        if rel.get("draft").and_then(|v| v.as_bool()).unwrap_or(false)
            || rel.get("prerelease").and_then(|v| v.as_bool()).unwrap_or(false)
        {
            continue;
        }
        let tag = rel.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let name = rel.get("name").and_then(|v| v.as_str()).unwrap_or(&tag).to_string();
        let notes = rel.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let published_at = rel.get("published_at").and_then(|v| v.as_str()).map(|s| s.to_string());
        let assets = rel.get("assets").and_then(|v| v.as_array()).cloned().unwrap_or_default();

        if remote_web.is_none() {
            for asset in &assets {
                let aname = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let lower = aname.to_lowercase();
                let is_web_pkg = (lower.ends_with(".zip") || lower.ends_with(".tar.gz"))
                    && !lower.contains("desktop");
                if is_web_pkg && (tag.starts_with(&cfg.web_prefix) || lower.contains("web") || lower.contains("siaap-server")) {
                    remote_web = Some(RemoteReleaseAsset {
                        tag: tag.clone(),
                        version: normalize_version(&tag, &cfg.web_prefix),
                        name: name.clone(),
                        notes: notes.clone(),
                        published_at: published_at.clone(),
                        asset_name: aname.to_string(),
                        asset_size: asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                        browser_download_url: asset.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        asset_api_url: asset.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    });
                    break;
                }
            }
        }

        if remote_desktop.is_none() {
            for asset in &assets {
                let aname = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if aname.to_lowercase().ends_with(".exe") {
                    remote_desktop = Some(RemoteReleaseAsset {
                        tag: tag.clone(),
                        version: normalize_version(&tag, &cfg.desktop_prefix),
                        name: name.clone(),
                        notes: notes.clone(),
                        published_at: published_at.clone(),
                        asset_name: aname.to_string(),
                        asset_size: asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                        browser_download_url: asset.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        asset_api_url: asset.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    });
                    break;
                }
            }
        }
    }

    let local_desktop = load_local_desktop_manifest(state).await;
    let web_has_update = remote_web
        .as_ref()
        .map(|w| version_is_newer(&w.version, APP_VERSION))
        .unwrap_or(false);
    let desktop_has_update = remote_desktop
        .as_ref()
        .map(|d| {
            !local_desktop.available
                || version_is_newer(&d.version, local_desktop.version.as_deref().unwrap_or("0.0.0"))
        })
        .unwrap_or(false);

    let result = GitHubCheckResult {
        checked_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        repo: cfg.repo,
        installed_web_version: APP_VERSION.to_string(),
        local_desktop,
        remote_web,
        remote_desktop,
        web_has_update,
        desktop_has_update,
    };

    *state.last_update_check.write().await = Some(result.clone());
    Ok(result)
}

pub async fn mirror_desktop_installer(
    state: &AppState,
    asset: &RemoteReleaseAsset,
    actor_id: u32,
    actor_name: &str,
) -> Result<LocalDesktopManifest, String> {
    let cfg = load_github_config(state).await;
    let safe_name = sanitize_exe_filename(&asset.asset_name)?;

    tokio::fs::create_dir_all(&state.config.desktop_updates_dir)
        .await
        .map_err(|e| format!("Gagal membuat folder mirror desktop: {}", e))?;

    let part_path = state
        .config
        .desktop_updates_dir
        .join(format!("{}.part", safe_name));
    let final_path = state.config.desktop_updates_dir.join(&safe_name);

    let url = if cfg.token.is_some() && !asset.asset_api_url.is_empty() {
        &asset.asset_api_url
    } else {
        &asset.browser_download_url
    };

    let mut req = state
        .http
        .get(url)
        .header("Accept", "application/octet-stream")
        .header("User-Agent", "SIAAP-Rust-Updater/1.0");
    if let Some(tok) = &cfg.token {
        req = req.bearer_auth(tok);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh installer: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Unduh installer gagal (HTTP {}).", resp.status()));
    }

    let mut file = tokio::fs::File::create(&part_path)
        .await
        .map_err(|e| format!("Gagal membuat berkas sementara: {}", e))?;
    let mut stream = resp.bytes_stream();
    let mut hasher = Sha256::new();
    let mut total_bytes: u64 = 0;

    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| format!("Gagal membaca stream unduhan: {}", e))?;
        hasher.update(&data);
        total_bytes += data.len() as u64;
        file.write_all(&data)
            .await
            .map_err(|e| format!("Gagal menulis berkas installer: {}", e))?;
    }
    file.flush().await.ok();
    drop(file);

    if total_bytes == 0 {
        let _ = tokio::fs::remove_file(&part_path).await;
        return Err("File installer yang diunduh kosong.".to_string());
    }

    // Bersihkan file .exe lama agar hemat SSD Raspberry Pi
    if let Ok(mut entries) = tokio::fs::read_dir(&state.config.desktop_updates_dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            let p = entry.path();
            if p != final_path && p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("exe")).unwrap_or(false) {
                let _ = tokio::fs::remove_file(p).await;
            }
        }
    }

    if final_path.exists() {
        let _ = tokio::fs::remove_file(&final_path).await;
    }
    tokio::fs::rename(&part_path, &final_path)
        .await
        .map_err(|e| format!("Gagal menyimpan installer final: {}", e))?;

    let sha256_str = hex::encode(hasher.finalize());
    let manifest = LocalDesktopManifest {
        available: true,
        version: Some(asset.version.clone()),
        tag: Some(asset.tag.clone()),
        filename: Some(safe_name.clone()),
        size_bytes: total_bytes,
        sha256: Some(sha256_str),
        downloaded_at: Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
        release_notes: Some(asset.notes.clone()),
        file_path: Some(final_path),
    };

    let json_val = serde_json::to_string(&manifest).unwrap_or_default();
    upsert_setting(
        &state.pool,
        "desktop_local_manifest",
        &json_val,
        "Metadata installer desktop (.exe) tersimpan lokal di server",
    )
    .await
    .map_err(|e| format!("Gagal simpan metadata manifest: {}", e))?;

    record_audit(
        &state.pool,
        Some(actor_id),
        actor_name,
        "WEB",
        None,
        "MIRROR_DESKTOP_INSTALLER",
        "desktop_updates",
        None,
        &format!("Mengunduh installer {} (v{}) ke server lokal", safe_name, asset.version),
        None,
    )
    .await;

    *state.last_update_check.write().await = None;
    Ok(manifest)
}

pub async fn page_updates(State(state): State<AppState>, jar: CookieJar) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    if !user.is_operator() {
        return Redirect::to(&state.url_path("/dashboard")).into_response();
    }

    let (jar, flash) = take_flash(jar);
    let mut ctx = base_context(&state, Some(&user), "updates", flash).await;
    let cfg = load_github_config(&state).await;
    let local_desktop = load_local_desktop_manifest(&state).await;
    let last_check = state.last_update_check.read().await.clone();

    ctx.insert("github_repo", &cfg.repo);
    ctx.insert("github_web_prefix", &cfg.web_prefix);
    ctx.insert("github_desktop_prefix", &cfg.desktop_prefix);
    ctx.insert("has_token", &cfg.token.is_some());
    ctx.insert("local_desktop", &local_desktop);
    ctx.insert("last_check", &last_check);

    (jar, render_html(&state, "master/updates.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct UpdateConfigForm {
    pub github_repo: String,
    pub github_web_prefix: String,
    pub github_desktop_prefix: String,
    pub github_token: Option<String>,
    pub clear_token: Option<String>,
}

pub async fn save_update_config(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<UpdateConfigForm>,
) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    if !user.is_operator() {
        return Redirect::to(&state.url_path("/dashboard")).into_response();
    }

    let repo = form.github_repo.trim();
    if !repo.contains('/') || repo.contains(' ') {
        let jar = set_flash(jar, "error", "Format repo harus pemilik/nama-repo (mis. programerbiasa/siaap).");
        return (jar, Redirect::to(&state.url_path("/master/updates"))).into_response();
    }

    let _ = upsert_setting(&state.pool, "github_repo", repo, "Repositori GitHub SIAAP").await;
    let _ = upsert_setting(&state.pool, "github_web_prefix", form.github_web_prefix.trim(), "Prefix tag Web").await;
    let _ = upsert_setting(&state.pool, "github_desktop_prefix", form.github_desktop_prefix.trim(), "Prefix tag Desktop").await;

    if form.clear_token.is_some() {
        let _ = sqlx::query("DELETE FROM pengaturan WHERE kunci = 'github_token_plain'")
            .execute(&state.pool)
            .await;
    } else if let Some(tok) = form.github_token.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let _ = upsert_setting(&state.pool, "github_token_plain", tok, "Token GitHub untuk repo privat").await;
    }

    *state.last_update_check.write().await = None;
    let jar = set_flash(jar, "success", "Konfigurasi repositori GitHub berhasil disimpan.");
    (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
}

#[derive(Deserialize)]
pub struct CheckUpdateForm {
    pub auto_mirror_desktop: Option<String>,
}

pub async fn trigger_check_updates(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<CheckUpdateForm>,
) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    if !user.is_operator() {
        return Redirect::to(&state.url_path("/dashboard")).into_response();
    }

    match check_github_releases(&state).await {
        Ok(res) => {
            let mut msgs: Vec<String> = vec![];
            if form.auto_mirror_desktop.is_some() && res.desktop_has_update {
                if let Some(asset) = &res.remote_desktop {
                    match mirror_desktop_installer(&state, asset, user.id, &user.nama_lengkap).await {
                        Ok(m) => msgs.push(format!(
                            "Installer Desktop {} (v{}) berhasil diunduh ke server lokal.",
                            m.filename.unwrap_or_default(),
                            m.version.unwrap_or_default()
                        )),
                        Err(e) => {
                            let jar = set_flash(jar, "error", &e);
                            return (jar, Redirect::to(&state.url_path("/master/updates"))).into_response();
                        }
                    }
                }
            }
            if res.web_has_update {
                if let Some(w) = &res.remote_web {
                    msgs.push(format!("Rilis Web v{} tersedia di GitHub.", w.version));
                }
            }
            if form.auto_mirror_desktop.is_none() && res.desktop_has_update {
                if let Some(d) = &res.remote_desktop {
                    msgs.push(format!("Installer Desktop {} (v{}) tersedia di GitHub.", d.asset_name, d.version));
                }
            }
            let summary = if msgs.is_empty() {
                "Pemeriksaan selesai: semua komponen sudah versi terbaru.".to_string()
            } else {
                msgs.join(" ")
            };
            let jar = set_flash(jar, "success", &summary);
            (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
        }
        Err(e) => {
            let jar = set_flash(jar, "error", &e);
            (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
        }
    }
}

pub async fn trigger_mirror_desktop(State(state): State<AppState>, jar: CookieJar) -> Response {
    let Some(user) = current_user(&state, &jar).await else {
        return Redirect::to(&state.url_path("/login")).into_response();
    };
    if !user.is_operator() {
        return Redirect::to(&state.url_path("/dashboard")).into_response();
    }

    match check_github_releases(&state).await {
        Ok(res) => match res.remote_desktop {
            Some(asset) => match mirror_desktop_installer(&state, &asset, user.id, &user.nama_lengkap).await {
                Ok(m) => {
                    let jar = set_flash(
                        jar,
                        "success",
                        &format!(
                            "Installer {} (v{}) berhasil disimpan di server lokal untuk PC Admin TU.",
                            m.filename.unwrap_or_default(),
                            m.version.unwrap_or_default()
                        ),
                    );
                    (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
                }
                Err(e) => {
                    let jar = set_flash(jar, "error", &e);
                    (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
                }
            },
            None => {
                let jar = set_flash(jar, "error", "Belum ditemukan aset installer .exe di GitHub Releases.");
                (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
            }
        },
        Err(e) => {
            let jar = set_flash(jar, "error", &e);
            (jar, Redirect::to(&state.url_path("/master/updates"))).into_response()
        }
    }
}
