<?php
/**
 * Konfigurasi Koneksi Database & Jaringan SIAAP
 * Sistem Informasi dan Aplikasi Administrasi Perbendaharaan — SD Kreatif Cendekia
 *
 * Prinsip Jaringan Produksi:
 * - Di SD Kreatif Cendekia, aplikasi hanya memakai server LAN lokal (192.168.1.254),
 *   dan PHP + MariaDB berjalan di mesin yang sama sehingga DB menggunakan 127.0.0.1.
 * - URL web selalu mengikuti HTTP_HOST request masuk atau memakai path relatif,
 *   tanpa hardcode IP apa pun.
 * - Override lokal saat pengembangan PC developer memakai file config.local.ini (.gitignore).
 */

error_reporting(E_ALL);
ini_set('display_errors', '0');

if (!function_exists('siaap_load_ini_config')) {
    /**
     * Muat konfigurasi dari config.ini lalu timpa dengan config.local.ini jika ada.
     */
    function siaap_load_ini_config(): array {
        $root_dir = dirname(__DIR__);
        $base_ini = $root_dir . '/config.ini';
        $local_ini = $root_dir . '/config.local.ini';

        $config = [
            'SERVER' => [
                'app_path' => '/siaap/',
                'lan_ip'   => '192.168.1.254',
            ],
            'DATABASE' => [
                'db_host'     => '127.0.0.1',
                'db_port'     => '3306',
                'db_user'     => 'root',
                'db_password' => '',
                'db_name'     => 'siaap_db',
            ],
            '_META' => [
                'has_local_override' => false,
            ],
        ];

        foreach ([$base_ini, $local_ini] as $index => $path) {
            if (!is_file($path)) {
                continue;
            }
            $parsed = @parse_ini_file($path, true, INI_SCANNER_RAW);
            if (!is_array($parsed)) {
                continue;
            }
            if ($index === 1) {
                $config['_META']['has_local_override'] = true;
            }
            foreach (['SERVER', 'DATABASE'] as $section) {
                if (!empty($parsed[$section]) && is_array($parsed[$section])) {
                    foreach ($parsed[$section] as $key => $val) {
                        $config[$section][$key] = trim((string)$val);
                    }
                }
            }
        }

        return $config;
    }
}

$siaap_config = siaap_load_ini_config();

if (!function_exists('siaap_app_path')) {
    /**
     * Mengembalikan path aplikasi yang dikonfigurasi (default: /siaap/).
     */
    function siaap_app_path(): string {
        global $siaap_config;
        $raw = $siaap_config['SERVER']['app_path'] ?? '/siaap/';
        $trimmed = trim($raw, '/');
        return $trimmed === '' ? '/' : '/' . $trimmed . '/';
    }
}

if (!function_exists('siaap_current_host')) {
    /**
     * Mengambil host dari request HTTP masuk (misal LAN sekolah 192.168.1.254 atau localhost).
     */
    function siaap_current_host(): string {
        if (!empty($_SERVER['HTTP_HOST'])) {
            return (string)$_SERVER['HTTP_HOST'];
        }
        if (!empty($_SERVER['SERVER_ADDR'])) {
            return (string)$_SERVER['SERVER_ADDR'];
        }
        return '127.0.0.1';
    }
}

if (!function_exists('siaap_current_hostname')) {
    /**
     * Mengambil hostname/IP tanpa port.
     */
    function siaap_current_hostname(): string {
        $host = siaap_current_host();
        if (str_starts_with($host, '[')) {
            $end = strpos($host, ']');
            return $end !== false ? substr($host, 0, $end + 1) : $host;
        }
        return strtolower(explode(':', $host)[0]);
    }
}

if (!function_exists('siaap_base_url')) {
    /**
     * Membangun base URL secara dinamis dari request aktif tanpa hardcode IP.
     */
    function siaap_base_url(): string {
        $is_https = (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off')
            || ((int)($_SERVER['SERVER_PORT'] ?? 80) === 443);
        $scheme = $is_https ? 'https' : 'http';
        return $scheme . '://' . siaap_current_host() . siaap_app_path();
    }
}

if (!function_exists('siaap_access_channel')) {
    /**
     * Mendeteksi jalur akses saat ini untuk tampilan diagnostik status.
     */
    function siaap_access_channel(): string {
        global $siaap_config;
        $hostname = siaap_current_hostname();
        $lan_ip = strtolower((string)($siaap_config['SERVER']['lan_ip'] ?? '192.168.1.254'));

        if ($hostname === $lan_ip || str_starts_with($hostname, '192.168.') || str_starts_with($hostname, '172.16.') || str_starts_with($hostname, '10.')) {
            return 'LAN Lokal Sekolah';
        }
        if (in_array($hostname, ['localhost', '127.0.0.1', '::1'], true)) {
            return 'Lokalhost / Dev';
        }
        return 'Jaringan / Custom Host';
    }
}

$db_host = getenv('DB_HOST') !== false && getenv('DB_HOST') !== ''
    ? getenv('DB_HOST')
    : ($siaap_config['DATABASE']['db_host'] ?? '127.0.0.1');
$db_port = getenv('DB_PORT') !== false && getenv('DB_PORT') !== ''
    ? getenv('DB_PORT')
    : ($siaap_config['DATABASE']['db_port'] ?? '3306');
$db_user = getenv('DB_USER') !== false && getenv('DB_USER') !== ''
    ? getenv('DB_USER')
    : ($siaap_config['DATABASE']['db_user'] ?? 'root');
$db_pass = getenv('DB_PASS') !== false
    ? getenv('DB_PASS')
    : ($siaap_config['DATABASE']['db_password'] ?? '');
$db_name = getenv('DB_NAME') !== false && getenv('DB_NAME') !== ''
    ? getenv('DB_NAME')
    : ($siaap_config['DATABASE']['db_name'] ?? 'siaap_db');
$db_charset = 'utf8mb4';

// Prioritaskan host konfigurasi (127.0.0.1 di server, atau host pada config.local.ini),
// lalu fallback lokal jika dijalankan langsung pada mesin database.
$candidate_hosts = array_values(array_unique(array_filter([$db_host, '127.0.0.1', 'localhost'])));
$candidate_passwords = array_values(array_unique([$db_pass, '']));

$pdo_options = [
    PDO::ATTR_ERRMODE            => PDO::ERRMODE_EXCEPTION,
    PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
    PDO::ATTR_EMULATE_PREPARES   => false,
    PDO::ATTR_TIMEOUT            => 2,
];

$pdo = null;
$connected_host = null;
$connection_error = null;
$db_connected = false;

foreach ($candidate_hosts as $try_host) {
    foreach ($candidate_passwords as $try_pass) {
        try {
            $dsn = "mysql:host={$try_host};port={$db_port};dbname={$db_name};charset={$db_charset}";
            $pdo = new PDO($dsn, $db_user, $try_pass, $pdo_options);
            $connected_host = $try_host;
            $db_host = $try_host;
            $db_pass = $try_pass;
            $db_connected = true;
            $GLOBALS['active_db_host'] = $try_host;
            break 2;
        } catch (PDOException $ex) {
            $connection_error = $ex;
        }
    }
}

if (!function_exists('e')) {
    function e($string): string {
        return htmlspecialchars((string)$string, ENT_QUOTES, 'UTF-8');
    }
}

if (!function_exists('rupiah')) {
    function rupiah($angka): string {
        return 'Rp ' . number_format((float)$angka, 0, ',', '.');
    }
}

if (!function_exists('get_setting')) {
    function get_setting(string $key, string $default = ''): string {
        global $pdo;
        static $cache = [];
        if (isset($cache[$key])) {
            return $cache[$key];
        }
        if (!$pdo instanceof PDO) {
            return $default;
        }
        try {
            $stmt = $pdo->prepare('SELECT nilai FROM pengaturan WHERE kunci = ? LIMIT 1');
            $stmt->execute([$key]);
            $row = $stmt->fetch();
            if ($row && $row['nilai'] !== null && $row['nilai'] !== '') {
                $cache[$key] = (string)$row['nilai'];
                return $cache[$key];
            }
        } catch (PDOException $ex) {
            // Abaikan jika tabel belum diinisialisasi
        }
        $cache[$key] = $default;
        return $default;
    }
}

if (!function_exists('set_setting')) {
    function set_setting(string $key, string $val, string $keterangan = ''): bool {
        global $pdo;
        if (!$pdo instanceof PDO) {
            return false;
        }
        try {
            $stmt = $pdo->prepare(
                'INSERT INTO pengaturan (kunci, nilai, keterangan)
                 VALUES (?, ?, ?)
                 ON DUPLICATE KEY UPDATE nilai = VALUES(nilai), keterangan = VALUES(keterangan)'
            );
            return $stmt->execute([$key, $val, $keterangan]);
        } catch (PDOException $ex) {
            return false;
        }
    }
}

if (!function_exists('get_app_name')) {
    function get_app_name(): string {
        return get_setting('singkatan_aplikasi', 'SIAAP') . ' — ' . get_setting('nama_instansi', 'SD Kreatif Cendekia');
    }
}

if (!function_exists('get_app_logo_path')) {
    function get_app_logo_path(): ?string {
        $rel = ltrim(get_setting('logo_aplikasi', 'assets/images/logo.png'), '/');
        $abs = dirname(__DIR__) . '/' . $rel;
        return is_file($abs) ? $rel : null;
    }
}

if (!function_exists('get_app_logo')) {
    function get_app_logo(string $prefix = ''): ?string {
        $rel = get_app_logo_path();
        if ($rel === null) {
            return null;
        }
        $abs = dirname(__DIR__) . '/' . $rel;
        $ver = get_setting('logo_version', (string)(@filemtime($abs) ?: '1'));
        return $prefix . $rel . '?v=' . rawurlencode($ver);
    }
}

if (!function_exists('get_app_branding')) {
    function get_app_branding(string $prefix = ''): array {
        $short_name = get_setting('singkatan_aplikasi', 'SIAAP');
        $full_name = get_setting('nama_aplikasi', 'Sistem Informasi dan Aplikasi Administrasi Perbendaharaan');
        $instansi = get_setting('nama_instansi', 'SD Kreatif Cendekia');
        $logo_rel = get_app_logo_path();
        $logo_ver = get_setting('logo_version', '1');
        $logo_url = get_app_logo($prefix);

        return [
            'short_name'   => $short_name,
            'full_name'    => $full_name,
            'instansi'     => $instansi,
            'display_name' => $short_name . ' — ' . $instansi,
            'logo_path'    => $logo_rel,
            'logo_url'     => $logo_url,
            'logo_version' => $logo_ver,
        ];
    }
}

if (!$db_connected && !defined('SIAAP_ALLOW_DB_OFFLINE')) {
    http_response_code(500);
    $err_msg = $connection_error ? $connection_error->getMessage() : 'Gagal terhubung ke MySQL server.';
    $accept_json = str_contains($_SERVER['HTTP_ACCEPT'] ?? '', 'application/json');
    if ($accept_json) {
        header('Content-Type: application/json; charset=UTF-8');
        echo json_encode([
            'success' => false,
            'message' => 'Koneksi ke database siaap_db gagal.',
            'error'   => $err_msg,
        ], JSON_UNESCAPED_SLASHES);
        exit;
    }
    ?>
<!DOCTYPE html>
<html lang="id">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Koneksi Database Gagal - SIAAP</title>
    <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.3.2/dist/css/bootstrap.min.css" rel="stylesheet">
    <style>
        body { background: #0f172a; color: #f8fafc; font-family: 'Segoe UI', system-ui, sans-serif; }
        .card-err { max-width: 640px; margin: 60px auto; background: #1e293b; border: 1px solid #334155; border-radius: 16px; }
    </style>
</head>
<body>
<div class="container px-3">
    <div class="card card-err p-4 p-md-5 shadow-lg">
        <h3 class="fw-bold text-danger mb-2">Koneksi Database SIAAP Gagal</h3>
        <p class="text-secondary mb-3">Aplikasi belum dapat terhubung ke database <code><?= e($db_name) ?></code>.</p>
        <div class="alert alert-danger small text-break mb-3"><?= e($err_msg) ?></div>
        <ul class="small text-secondary mb-4">
            <li><strong>Host Web:</strong> <?= e(siaap_current_host()) ?> (<?= e(siaap_access_channel()) ?>)</li>
            <li><strong>Kandidat DB Host:</strong> <?= e(implode(', ', $candidate_hosts)) ?>:<?= e($db_port) ?></li>
            <li><strong>Database Target:</strong> <code><?= e($db_name) ?></code></li>
        </ul>
        <p class="small text-secondary mb-3">Pastikan MySQL/MariaDB aktif dan skrip <code>database.sql</code> sudah dijalankan untuk membuat database <code>siaap_db</code>.</p>
        <button onclick="location.reload();" class="btn btn-primary">Coba Lagi</button>
    </div>
</div>
</body>
</html>
    <?php
    exit;
}

if (session_status() === PHP_SESSION_NONE && PHP_SAPI !== 'cli') {
    session_start();
}
