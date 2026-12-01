<?php
/**
 * API Konfigurasi & Pengujian Koneksi Server SIAAP
 * Menguji jalur http://<ipserver>/siaap/ dan koneksi database siaap_db
 * tanpa pernah menimpa config.ini produksi server.
 */

define('SIAAP_ALLOW_DB_OFFLINE', true);

header('Content-Type: application/json; charset=UTF-8');

if (($_SERVER['REQUEST_METHOD'] ?? '') === 'OPTIONS') {
    http_response_code(200);
    exit;
}

require_once __DIR__ . '/../config/database.php';

$raw_input = file_get_contents('php://input');
$json_input = !empty($raw_input) ? json_decode($raw_input, true) : null;
$request_data = is_array($json_input) ? array_merge($_GET, $_POST, $json_input) : array_merge($_GET, $_POST);

$action = strtolower(trim((string)($request_data['action'] ?? 'get')));

function siaap_parse_target(string $raw, string $app_path): array {
    $raw = trim($raw);
    if ($raw === '') {
        $raw = '127.0.0.1';
    }
    if (!preg_match('~^https?://~i', $raw)) {
        $raw = 'http://' . $raw;
    }

    $parsed = parse_url($raw);
    $scheme = !empty($parsed['scheme']) ? strtolower($parsed['scheme']) : 'http';
    $host = !empty($parsed['host']) ? strtolower($parsed['host']) : '127.0.0.1';
    $port = !empty($parsed['port']) ? (int)$parsed['port'] : ($scheme === 'https' ? 443 : 80);

    $port_suffix = (($scheme === 'http' && $port === 80) || ($scheme === 'https' && $port === 443))
        ? ''
        : ':' . $port;

    $full_url = "{$scheme}://{$host}{$port_suffix}{$app_path}";
    $db_host = ($host === 'localhost' || $host === '::1') ? '127.0.0.1' : $host;

    return [
        'full_url' => $full_url,
        'scheme'   => $scheme,
        'host'     => $host,
        'port'     => $port,
        'db_host'  => $db_host,
    ];
}

if ($action === 'get') {
    echo json_encode([
        'success' => true,
        'data'    => [
            'web_host'       => siaap_current_host(),
            'app_path'       => siaap_app_path(),
            'base_url'       => siaap_base_url(),
            'access_channel' => siaap_access_channel(),
            'lan_ip'         => $siaap_config['SERVER']['lan_ip'] ?? '192.168.1.254',
            'db_host'        => $GLOBALS['active_db_host'] ?? $db_host,
            'db_port'        => (int)$db_port,
            'db_name'        => $db_name,
            'db_online'      => $db_connected,
            'local_override' => (bool)($siaap_config['_META']['has_local_override'] ?? false),
        ],
    ], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'test') {
    $target_raw = (string)($request_data['target'] ?? ($request_data['ip'] ?? siaap_current_hostname()));
    $parsed = siaap_parse_target($target_raw, siaap_app_path());

    $web_result = [
        'ok'      => false,
        'url'     => $parsed['full_url'],
        'message' => 'Tidak dapat terhubung ke web server.',
    ];
    $db_result = [
        'ok'      => false,
        'host'    => $parsed['db_host'],
        'port'    => (int)$db_port,
        'name'    => $db_name,
        'message' => "Tidak dapat terhubung ke database {$db_name}.",
    ];

    $ctx = stream_context_create([
        'http' => [
            'method'  => 'GET',
            'timeout' => 2.5,
            'header'  => "User-Agent: SIAAP-Ping/1.0\r\n",
        ],
        'ssl' => [
            'verify_peer'      => false,
            'verify_peer_name' => false,
        ],
    ]);

    $probe_url = rtrim($parsed['full_url'], '/') . '/api/server_status.php';
    $fp = @file_get_contents($probe_url, false, $ctx, 0, 500);
    if ($fp !== false || (!empty($http_response_header) && preg_match('~HTTP/\d\.\d\s+(\d+)~i', $http_response_header[0] ?? ''))) {
        $web_result['ok'] = true;
        $web_result['message'] = 'Web server SIAAP aktif di ' . $parsed['full_url'];
    } else {
        $web_result['message'] = "Web server pada {$parsed['full_url']} tidak merespon.";
    }

    $test_hosts = array_values(array_unique([$parsed['db_host'], '127.0.0.1']));
    $test_passwords = array_values(array_unique([$db_pass, '']));
    $last_err = '';

    foreach ($test_hosts as $thost) {
        foreach ($test_passwords as $tpass) {
            try {
                $test_dsn = "mysql:host={$thost};port={$db_port};dbname={$db_name};charset=utf8mb4";
                new PDO($test_dsn, $db_user, $tpass, [
                    PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
                    PDO::ATTR_TIMEOUT => 2,
                ]);
                $db_result['ok'] = true;
                $db_result['host'] = $thost;
                $db_result['message'] = "Koneksi database '{$db_name}' di {$thost}:{$db_port} berhasil.";
                break 2;
            } catch (PDOException $pex) {
                $last_err = $pex->getMessage();
            }
        }
    }

    if (!$db_result['ok']) {
        $db_result['message'] = "Database '{$db_name}' gagal terhubung: {$last_err}";
    }

    echo json_encode([
        'success'  => $web_result['ok'] && $db_result['ok'],
        'web'      => $web_result,
        'database' => $db_result,
    ], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'save_local') {
    $target_host = trim((string)($request_data['db_host'] ?? ($request_data['ip'] ?? '')));
    if ($target_host === '' || preg_match('~[\r\n\s]~', $target_host)) {
        http_response_code(400);
        echo json_encode([
            'success' => false,
            'message' => 'Nilai db_host tidak valid.',
        ]);
        exit;
    }

    $local_ini_path = dirname(__DIR__) . '/config.local.ini';
    $content = "; Override dev lokal/remote (diabaikan Git agar tidak mengganggu produksi)\n"
        . "[DATABASE]\n"
        . "db_host={$target_host}\n"
        . "db_port={$db_port}\n"
        . "db_user={$db_user}\n"
        . "db_password={$db_pass}\n"
        . "db_name={$db_name}\n";

    if (@file_put_contents($local_ini_path, $content) === false) {
        http_response_code(500);
        echo json_encode([
            'success' => false,
            'message' => 'Gagal menulis config.local.ini.',
        ]);
        exit;
    }

    echo json_encode([
        'success' => true,
        'message' => 'Override config.local.ini berhasil disimpan tanpa mengubah config.ini produksi.',
        'db_host' => $target_host,
        'db_name' => $db_name,
    ], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    exit;
}

http_response_code(400);
echo json_encode([
    'success' => false,
    'message' => 'Aksi tidak dikenali. Gunakan action=get, test, atau save_local.',
], JSON_UNESCAPED_UNICODE);
