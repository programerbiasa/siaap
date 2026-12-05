mod api;
mod auth;
mod branding;
mod pembayaran;
mod reports;
mod state;
mod updater;
mod web_client;
mod web_master;

use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use axum::Router;
use sqlx::mysql::MySqlPoolOptions;
use state::{tera_rupiah_filter, AppConfig, AppState};
use std::path::PathBuf;
use std::sync::Arc;
use tera::Tera;
use tokio::sync::RwLock;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("siaap_server=info,tower_http=info")),
        )
        .init();

    let bind_addr = std::env::var("APP_BIND").unwrap_or_else(|_| "127.0.0.1:8000".to_string());
    let base_path = std::env::var("APP_BASE_PATH")
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_string();
    let secret = std::env::var("APP_SECRET")
        .unwrap_or_else(|_| "siaap-local-dev-secret-change-in-production".to_string());
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:pastijuara1@127.0.0.1:3306/siaap_db".to_string());

    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .min_connections(2)
        .connect(&database_url)
        .await?;

    // Pastikan kolom Alumni TK, Potongan Alumni TK, serta default kas/metode/TA siap pakai
    pembayaran::ensure_spp_schema_and_defaults(&pool).await;

    let mut tera = Tera::new("templates/**/*")?;
    tera.autoescape_on(vec![".html", ".htm", ".xml"]);
    tera.register_filter("rupiah", tera_rupiah_filter);
    tera.register_filter("tanggal", state::tera_tanggal_filter);

    let config = AppConfig {
        base_path: base_path.clone(),
        secret,
        default_github_repo: std::env::var("SIAAP_GITHUB_REPO")
            .unwrap_or_else(|_| "programerbiasa/siaap".to_string()),
        default_web_prefix: std::env::var("SIAAP_WEB_TAG_PREFIX")
            .unwrap_or_else(|_| "web-v".to_string()),
        default_desktop_prefix: std::env::var("SIAAP_DESKTOP_TAG_PREFIX")
            .unwrap_or_else(|_| "desktop-v".to_string()),
        static_dir: PathBuf::from("static"),
        desktop_updates_dir: PathBuf::from("data/desktop-updates"),
    };

    let http = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(180))
        .build()?;

    let app_state = AppState {
        pool,
        tera: Arc::new(tera),
        config: Arc::new(config.clone()),
        http,
        last_update_check: Arc::new(RwLock::new(None)),
    };

    let core_routes = Router::new()
        // Web Auth & Dashboard
        .route("/", get(auth::root_redirect))
        .route("/login", get(auth::show_login).post(auth::handle_login))
        .route("/logout", post(auth::handle_logout))
        .route("/dashboard", get(web_master::dashboard))
        // PWA & Aplikasi Web Client (Loket Kasir TU Offline-First + Portal Wali Murid)
        .route("/manifest.webmanifest", get(web_client::pwa_manifest))
        .route("/sw.js", get(web_client::service_worker))
        .route("/assets/pwa-icon.svg", get(web_client::pwa_icon_svg))
        .route("/kasir", get(web_client::kasir_page))
        .route("/api/v1/client/bootstrap", get(web_client::client_bootstrap))
        .route("/api/v1/client/sync", post(web_client::client_sync))
        .route("/cek-tagihan", get(web_client::cek_tagihan_page))
        .route("/cek-tagihan/kuitansi/{uuid}", get(web_client::cek_tagihan_kuitansi))
        // Pembayaran SPP, Potongan Alumni TK, Cicilan & Kuitansi
        .route("/pembayaran", get(pembayaran::index))
        .route("/pembayaran/tagihan", post(pembayaran::create_tagihan))
        .route("/pembayaran/generate-massal", post(pembayaran::generate_massal))
        .route("/pembayaran/bayar", post(pembayaran::bayar_tagihan))
        .route("/pembayaran/tagihan/{id}/batal", post(pembayaran::batal_tagihan))
        .route("/pembayaran/kuitansi/{id}", get(pembayaran::cetak_kuitansi))
        // Master Identitas & Logo
        .route("/master/branding", get(web_master::branding_edit).post(web_master::branding_update))
        // Master User & Pejabat Penanda Tangan
        .route("/master/users", get(web_master::users_index).post(web_master::users_store))
        .route("/master/users/{id}/update", post(web_master::users_update))
        .route("/master/users/{id}/archive", post(web_master::users_archive))
        // Master Rekening Kas & Bank
        .route("/master/rekening", get(web_master::rekening_index).post(web_master::rekening_store))
        .route("/master/rekening/{id}/archive", post(web_master::rekening_archive))
        // Master Jenis Pembayaran
        .route("/master/jenis-transaksi", get(web_master::jenis_index).post(web_master::jenis_store))
        .route("/master/jenis-transaksi/{id}/update", post(web_master::jenis_update))
        .route("/master/jenis-transaksi/{id}/archive", post(web_master::jenis_archive))
        // Master Akademik CRUD (Tahun Ajaran, Kelas, Kategori Siswa, Asal Sekolah)
        .route("/master/akademik", get(web_master::akademik_index))
        .route("/master/akademik/tahun-ajaran", post(web_master::ta_store))
        .route("/master/akademik/tahun-ajaran/{id}/update", post(web_master::ta_update))
        .route("/master/akademik/tahun-ajaran/{id}/delete", post(web_master::ta_delete))
        .route("/master/akademik/kelas", post(web_master::kelas_store))
        .route("/master/akademik/kelas/{id}/update", post(web_master::kelas_update))
        .route("/master/akademik/kelas/{id}/delete", post(web_master::kelas_delete))
        .route("/master/akademik/kategori", post(web_master::kategori_store))
        .route("/master/akademik/kategori/{id}/update", post(web_master::kategori_update))
        .route("/master/akademik/kategori/{id}/delete", post(web_master::kategori_delete))
        .route("/master/akademik/asal-sekolah", post(web_master::asal_store))
        .route("/master/akademik/asal-sekolah/{id}/update", post(web_master::asal_update))
        .route("/master/akademik/asal-sekolah/{id}/delete", post(web_master::asal_delete))
        // Master Siswa (+ Alumni TK, Edit, Impor & Ekspor .xlsx)
        .route("/master/siswa", get(web_master::siswa_index).post(web_master::siswa_store))
        .route("/master/siswa/{id}/update", post(web_master::siswa_update))
        .route("/master/siswa/{id}/archive", post(web_master::siswa_archive))
        .route("/master/siswa/import-xlsx", post(web_master::siswa_import_xlsx))
        .route("/master/siswa/export-xlsx", get(reports::export_siswa_xlsx))
        // Laporan Pembayaran SPP & Tunggakan Siswa (Web, Excel .xlsx, Print PDF)
        .route("/laporan/pembayaran", get(reports::laporan_pembayaran_index))
        .route("/laporan/pembayaran-xlsx", get(reports::export_pembayaran_xlsx))
        .route("/laporan/pembayaran-cetak", get(reports::print_pembayaran_report))
        // Master COA & Pagu RKAS (tetap tersedia di belakang layar bila diperlukan)
        .route("/master/coa", get(web_master::coa_index).post(web_master::coa_store))
        .route("/master/coa/{id}/archive", post(web_master::coa_archive))
        .route("/laporan/rkas-xlsx", get(reports::export_rkas_xlsx))
        .route("/laporan/rkas-cetak", get(reports::print_rkas_report))
        // Cek Update GitHub & Mirror Desktop (.exe)
        .route("/master/updates", get(updater::page_updates))
        .route("/master/updates/config", post(updater::save_update_config))
        .route("/master/updates/check", post(updater::trigger_check_updates))
        .route("/master/updates/mirror-desktop", post(updater::trigger_mirror_desktop))
        // API Kompatibel 100% dengan Xojo Desktop & Feed Pimpinan
        .route("/api/server-status", get(api::server_status))
        .route("/api/v1/server-status", get(api::server_status))
        .route("/api/v1/auth/login", post(api::xojo_login))
        .route("/api/v1/auth/quick-switch", post(api::xojo_quick_switch))
        .route("/api/v1/sync/pull", get(api::sync_pull))
        .route("/api/v1/sync/push", post(api::sync_push))
        .route("/api/v1/desktop/latest", get(api::desktop_latest))
        .route("/api/v1/desktop/download", get(api::desktop_download))
        .route("/api/v1/notifications/feed", get(api::notifications_feed))
        .route("/api/v1/dashboard/chart", get(api::dashboard_chart))
        // Aset Statis Lokal (CSS/JS/Upload Logo)
        .nest_service("/assets", ServeDir::new(config.static_dir.join("assets")))
        .nest_service("/uploads", ServeDir::new(config.static_dir.join("uploads")))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(app_state);

    let app = if base_path.is_empty() {
        core_routes
    } else {
        Router::new().nest(&base_path, core_routes)
    };

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    tracing::info!("SIAAP Rust server berjalan di http://{}{}", bind_addr, base_path);
    axum::serve(listener, app).await?;
    Ok(())
}
