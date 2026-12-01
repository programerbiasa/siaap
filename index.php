<?php
/**
 * Titik Masuk Utama SIAAP
 * Sistem Informasi dan Aplikasi Administrasi Perbendaharaan — SD Kreatif Cendekia
 * Akses standar: http://<ipserver>/siaap/
 */

define('SIAAP_ALLOW_DB_OFFLINE', true);

require_once __DIR__ . '/config/auth.php';

$current_host = siaap_current_host();
$access_channel = siaap_access_channel();
$base_url = siaap_base_url();
$db_err_msg = $connection_error ? $connection_error->getMessage() : null;
$branding = get_app_branding();
?>
<!DOCTYPE html>
<html lang="id">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?= e($branding['display_name']) ?></title>
    <?php if (!empty($branding['logo_url'])): ?>
        <link rel="icon" href="<?= e($branding['logo_url']) ?>">
    <?php endif; ?>
    <style>
        * { box-sizing: border-box; }
        body {
            margin: 0;
            background: radial-gradient(circle at top right, #1e293b, #0b1120);
            color: #f1f5f9;
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 24px;
            font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
        }
        .wrap { width: 100%; max-width: 820px; }
        .siaap-card {
            background: #111827;
            border: 1px solid #334155;
            border-radius: 18px;
            padding: 28px;
            box-shadow: 0 20px 50px rgba(0, 0, 0, .5);
        }
        .top-row { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-start; gap: 16px; margin-bottom: 24px; }
        .brand-wrap { display: flex; align-items: center; gap: 14px; }
        .brand-logo { width: 56px; height: 56px; object-fit: contain; border-radius: 12px; background: #0f172a; padding: 6px; border: 1px solid #334155; }
        .pill { display: inline-block; font-size: 12px; font-weight: 600; padding: 4px 12px; border-radius: 999px; }
        .pill-info { background: rgba(56, 189, 248, .15); color: #38bdf8; border: 1px solid rgba(56, 189, 248, .3); margin-bottom: 6px; }
        .pill-ok { background: #16a34a; color: #fff; }
        .pill-warn { background: #f59e0b; color: #111827; }
        h1 { margin: 0 0 4px; font-size: 24px; color: #fff; }
        .muted { color: #94a3b8; font-size: 14px; margin: 0; }
        .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 14px; margin-bottom: 20px; }
        .status-tile { background: #0f172a; border: 1px solid #1e293b; border-radius: 12px; padding: 14px; }
        .tile-label { font-size: 12px; color: #94a3b8; margin-bottom: 6px; }
        .tile-val { font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 14px; font-weight: 600; color: #fff; word-break: break-all; }
        .tile-sub { font-size: 12px; color: #94a3b8; margin-top: 4px; }
        .alert-warn { background: rgba(245, 158, 11, .15); border: 1px solid rgba(245, 158, 11, .35); color: #fde68a; border-radius: 10px; padding: 12px 14px; font-size: 13px; margin-bottom: 18px; }
        .footer-row { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px; padding-top: 16px; border-top: 1px solid #1e293b; }
        .btn { display: inline-block; font-size: 13px; font-weight: 600; padding: 8px 16px; border-radius: 999px; cursor: pointer; text-decoration: none; border: 1px solid transparent; }
        .btn-outline { color: #38bdf8; border-color: #38bdf8; background: transparent; }
        .btn-primary { background: #2563eb; color: #fff; }
        pre { background: #020617; color: #4ade80; border: 1px solid #1e293b; border-radius: 10px; padding: 12px; font-size: 12px; overflow: auto; margin-top: 14px; }
        .d-none { display: none; }
    </style>
</head>
<body>
<div class="wrap">
    <div class="siaap-card">
        <div class="top-row">
            <div class="brand-wrap">
                <?php if (!empty($branding['logo_url'])): ?>
                    <img src="<?= e($branding['logo_url']) ?>" alt="Logo" class="brand-logo">
                <?php endif; ?>
                <div>
                    <span class="pill pill-info"><?= e($branding['instansi']) ?></span>
                    <h1><?= e($branding['short_name']) ?></h1>
                    <p class="muted"><?= e($branding['full_name']) ?></p>
                </div>
            </div>
            <span class="pill <?= $db_connected ? 'pill-ok' : 'pill-warn' ?>">
                <?= $db_connected ? 'Database ' . e($db_name) . ' Terhubung' : 'Database Belum Siap' ?>
            </span>
        </div>

        <div class="grid">
            <div class="status-tile">
                <div class="tile-label">Host & Jalur Akses Aktif</div>
                <div class="tile-val"><?= e($current_host) ?></div>
                <div class="tile-sub" style="color:#38bdf8;"><?= e($access_channel) ?></div>
            </div>
            <div class="status-tile">
                <div class="tile-label">URL Aplikasi Dinamis</div>
                <div class="tile-val"><?= e($base_url) ?></div>
                <div class="tile-sub">Mengikuti host akses lokal</div>
            </div>
            <div class="status-tile">
                <div class="tile-label">Koneksi Database</div>
                <div class="tile-val"><?= e($GLOBALS['active_db_host'] ?? $db_host) ?>:<?= e($db_port) ?> / <?= e($db_name) ?></div>
                <div class="tile-sub"><?= !empty($siaap_config['_META']['has_local_override']) ? 'Mode override dev (config.local.ini)' : 'Mode konfigurasi standar (config.ini)' ?></div>
            </div>
            <div class="status-tile">
                <div class="tile-label">Jaringan Lokal Sekolah</div>
                <div class="tile-val">LAN: <?= e($siaap_config['SERVER']['lan_ip'] ?? '192.168.1.254') ?></div>
                <div class="tile-sub">Murni lokal LAN sekolah tanpa hardcode IP luar</div>
            </div>
        </div>

        <?php if (!$db_connected): ?>
            <div class="alert-warn">
                <strong>Perhatian Database:</strong> <?= e($db_err_msg ?? 'Koneksi ke siaap_db belum aktif.') ?>
                <br>Import file <code>database.sql</code> ke MySQL/MariaDB untuk menginisialisasi database <code><?= e($db_name) ?></code>.
            </div>
        <?php endif; ?>

        <div class="footer-row">
            <span class="muted">Fondasi Server &amp; Database <?= e($branding['short_name']) ?> siap untuk pengembangan Fase 1.</span>
            <div style="display:flex; gap:8px;">
                <a href="api/server_status.php" target="_blank" class="btn btn-outline">Cek Status JSON</a>
                <button type="button" class="btn btn-primary" onclick="checkLiveStatus()">Uji API Lokal</button>
            </div>
        </div>

        <pre id="apiOutput" class="d-none"></pre>
    </div>
</div>

<script>
async function checkLiveStatus() {
    const out = document.getElementById('apiOutput');
    out.classList.remove('d-none');
    out.textContent = 'Memeriksa api/server_status.php...';
    try {
        const res = await fetch('api/server_status.php', { cache: 'no-store' });
        const data = await res.json();
        out.textContent = JSON.stringify(data, null, 2);
    } catch (err) {
        out.textContent = 'Gagal memanggil api/server_status.php: ' + err.message;
    }
}
</script>
</body>
</html>
