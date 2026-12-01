<?php
/**
 * API Status Server Real-Time SIAAP
 * Memantau jalur akses lokal, host aktif, dan status database siaap_db.
 */

define('SIAAP_ALLOW_DB_OFFLINE', true);

header('Content-Type: application/json; charset=utf-8');

require_once __DIR__ . '/../config/database.php';

$server_ip = $_SERVER['SERVER_ADDR'] ?? ($_SERVER['LOCAL_ADDR'] ?? '127.0.0.1');
if (PHP_OS_FAMILY === 'Linux') {
    $ip_cmd = @shell_exec('hostname -I 2>/dev/null');
    if (is_string($ip_cmd) && trim($ip_cmd) !== '') {
        $ips = preg_split('/\s+/', trim($ip_cmd));
        if (!empty($ips[0])) {
            $server_ip = $ips[0];
        }
    }
}

$db_online = false;
$db_error_msg = null;
$active_host = $GLOBALS['active_db_host'] ?? ($connected_host ?? $db_host);

if ($pdo instanceof PDO) {
    try {
        $pdo->query('SELECT 1');
        $db_online = true;
    } catch (Throwable $t) {
        $db_online = false;
        $db_error_msg = $t->getMessage();
    }
} elseif ($connection_error instanceof Throwable) {
    $db_error_msg = $connection_error->getMessage();
}

$load = null;
if (function_exists('sys_getloadavg')) {
    $la = @sys_getloadavg();
    if (is_array($la) && isset($la[0])) {
        $load = round((float)$la[0], 2);
    }
}

$branding = get_app_branding();

echo json_encode([
    'status'         => 'success',
    'app'            => $branding['short_name'],
    'app_full_name'  => $branding['full_name'],
    'instansi'       => $branding['instansi'],
    'branding'       => $branding,
    'timestamp'      => time(),
    'server_time'    => date('Y-m-d H:i:s'),
    'web_host'       => siaap_current_host(),
    'app_path'       => siaap_app_path(),
    'base_url'       => siaap_base_url(),
    'access_channel' => siaap_access_channel(),
    'server_ip'      => $server_ip,
    'local_override' => (bool)($siaap_config['_META']['has_local_override'] ?? false),
    'db'             => [
        'online' => $db_online,
        'host'   => $active_host,
        'port'   => (int)$db_port,
        'name'   => $db_name,
        'error'  => $db_error_msg,
    ],
    'system_load'    => $load,
], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
