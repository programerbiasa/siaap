use crate::branding::{load_branding, record_audit};
use crate::state::{sign_session_token, verify_password, verify_session_token, AppState};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::Form;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use sqlx::Row;

pub const SESSION_COOKIE: &str = "siaap_session";
pub const FLASH_COOKIE: &str = "siaap_flash";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: u32,
    pub uuid: String,
    pub username: String,
    pub nama_lengkap: String,
    pub jabatan: String,
    pub role: String,
    pub role_label: String,
}

impl AuthUser {
    pub fn is_operator(&self) -> bool {
        matches!(self.role.as_str(), "superadmin" | "admin_tu")
    }
}

pub fn role_label(role: &str) -> &'static str {
    match role {
        "superadmin" => "SuperAdmin",
        "admin_tu" => "Admin TU",
        "kepsek" => "Kepsek",
        "ketua_yayasan" => "Ketua Yayasan",
        _ => "Pengguna",
    }
}

pub async fn current_user(state: &AppState, jar: &CookieJar) -> Option<AuthUser> {
    let raw = jar.get(SESSION_COOKIE)?.value();
    let uid = verify_session_token(raw, &state.config.secret)?;

    let row = sqlx::query(
        "SELECT id, uuid, username, nama_lengkap, COALESCE(jabatan, '') AS jabatan, role \
         FROM users WHERE id = ? AND is_active = 1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(uid)
    .fetch_optional(&state.pool)
    .await
    .ok()??;

    let role: String = row.try_get("role").unwrap_or_else(|_| "admin_tu".to_string());
    Some(AuthUser {
        id: row.try_get("id").ok()?,
        uuid: row.try_get("uuid").unwrap_or_default(),
        username: row.try_get("username").unwrap_or_default(),
        nama_lengkap: row.try_get("nama_lengkap").unwrap_or_default(),
        jabatan: row.try_get("jabatan").unwrap_or_default(),
        role_label: role_label(&role).to_string(),
        role,
    })
}

pub fn set_flash(jar: CookieJar, kind: &str, msg: &str) -> CookieJar {
    let val = format!("{}|{}", kind, msg);
    let mut c = Cookie::new(FLASH_COOKIE, val);
    c.set_path("/");
    c.set_http_only(true);
    c.set_same_site(SameSite::Lax);
    jar.add(c)
}

pub fn take_flash(jar: CookieJar) -> (CookieJar, Option<(String, String)>) {
    if let Some(c) = jar.get(FLASH_COOKIE) {
        let raw = c.value().to_string();
        let mut del = Cookie::from(FLASH_COOKIE);
        del.set_path("/");
        let new_jar = jar.remove(del);
        if let Some((kind, msg)) = raw.split_once('|') {
            return (new_jar, Some((kind.to_string(), msg.to_string())));
        }
        return (new_jar, None);
    }
    (jar, None)
}

pub async fn base_context(
    state: &AppState,
    user: Option<&AuthUser>,
    active_nav: &str,
    flash: Option<(String, String)>,
) -> tera::Context {
    let branding = load_branding(state, None).await;
    let mut ctx = tera::Context::new();
    ctx.insert("branding", &branding);
    ctx.insert("base_path", &state.config.base_path);
    ctx.insert("active_nav", active_nav);
    ctx.insert("app_version", crate::state::APP_VERSION);
    if let Some(u) = user {
        ctx.insert("user", u);
        ctx.insert("is_operator", &u.is_operator());
    }
    if let Some((kind, msg)) = flash {
        ctx.insert("flash_kind", &kind);
        ctx.insert("flash_msg", &msg);
    }
    ctx
}

pub fn render_html(state: &AppState, template: &str, ctx: &tera::Context) -> Response {
    match state.tera.render(template, ctx) {
        Ok(html) => Html(html).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Template render error ({}): {:?}", template, e),
        )
            .into_response(),
    }
}

pub async fn root_redirect(State(state): State<AppState>, jar: CookieJar) -> impl IntoResponse {
    if current_user(&state, &jar).await.is_some() {
        Redirect::to(&state.url_path("/dashboard"))
    } else {
        Redirect::to(&state.url_path("/login"))
    }
}

pub async fn show_login(State(state): State<AppState>, jar: CookieJar) -> Response {
    if current_user(&state, &jar).await.is_some() {
        return Redirect::to(&state.url_path("/dashboard")).into_response();
    }
    let (jar, flash) = take_flash(jar);
    let ctx = base_context(&state, None, "login", flash).await;
    (jar, render_html(&state, "login.html", &ctx)).into_response()
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

pub async fn handle_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Response {
    let uname = form.username.trim().to_lowercase();
    if uname.is_empty() || form.password.is_empty() {
        let jar = set_flash(jar, "error", "Username dan kata sandi wajib diisi.");
        return (jar, Redirect::to(&state.url_path("/login"))).into_response();
    }

    let row = sqlx::query(
        "SELECT id, uuid, username, password, nama_lengkap, role, is_active \
         FROM users WHERE username = ? AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&uname)
    .fetch_optional(&state.pool)
    .await;

    let Ok(Some(row)) = row else {
        let jar = set_flash(jar, "error", "Username atau kata sandi tidak cocok.");
        return (jar, Redirect::to(&state.url_path("/login"))).into_response();
    };

    let is_active: i8 = row.try_get("is_active").unwrap_or(0);
    let pass_hash: String = row.try_get("password").unwrap_or_default();

    if !verify_password(&form.password, &pass_hash) {
        let jar = set_flash(jar, "error", "Username atau kata sandi tidak cocok.");
        return (jar, Redirect::to(&state.url_path("/login"))).into_response();
    }

    if is_active == 0 {
        let jar = set_flash(jar, "error", "Akun Anda sedang dinonaktifkan. Hubungi SuperAdmin.");
        return (jar, Redirect::to(&state.url_path("/login"))).into_response();
    }

    let uid: u32 = row.try_get("id").unwrap_or(0);
    let uuid: String = row.try_get("uuid").unwrap_or_default();
    let nama: String = row.try_get("nama_lengkap").unwrap_or_default();
    let role: String = row.try_get("role").unwrap_or_default();

    let _ = sqlx::query("UPDATE users SET last_active_at = NOW() WHERE id = ?")
        .bind(uid)
        .execute(&state.pool)
        .await;

    record_audit(
        &state.pool,
        Some(uid),
        &nama,
        "WEB",
        None,
        "LOGIN",
        "users",
        Some(&uuid),
        &format!("Login Web SIAAP sebagai {}", role_label(&role)),
        None,
    )
    .await;

    let token = sign_session_token(uid, &state.config.secret);
    let mut cookie = Cookie::new(SESSION_COOKIE, token);
    cookie.set_path("/");
    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Lax);

    let jar = jar.add(cookie);
    (jar, Redirect::to(&state.url_path("/dashboard"))).into_response()
}

pub async fn handle_logout(State(state): State<AppState>, jar: CookieJar) -> Response {
    if let Some(u) = current_user(&state, &jar).await {
        record_audit(
            &state.pool,
            Some(u.id),
            &u.nama_lengkap,
            "WEB",
            None,
            "LOGOUT",
            "users",
            Some(&u.uuid),
            "Logout Web SIAAP",
            None,
        )
        .await;
    }

    let mut del = Cookie::from(SESSION_COOKIE);
    del.set_path("/");
    let jar = jar.remove(del);
    let jar = set_flash(jar, "success", "Anda telah keluar dari sistem.");
    (jar, Redirect::to(&state.url_path("/login"))).into_response()
}
