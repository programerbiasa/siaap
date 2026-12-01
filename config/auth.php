<?php
/**
 * Helper Otentikasi & Hak Akses SIAAP
 * Pilihan Role Master User: admin_tu (Admin TU), kepsek (Kepsek), ketua_yayasan (Ketua Yayasan), superadmin (SuperAdmin)
 */

require_once __DIR__ . '/database.php';

function siaap_role_labels(): array {
    return [
        'admin_tu'      => 'Admin TU',
        'kepsek'        => 'Kepsek',
        'ketua_yayasan' => 'Ketua Yayasan',
        'superadmin'    => 'SuperAdmin',
    ];
}

function siaap_allowed_roles(): array {
    return array_keys(siaap_role_labels());
}

function is_logged_in(): bool {
    return !empty($_SESSION['user_id']);
}

function current_user(): ?array {
    if (!is_logged_in()) {
        return null;
    }
    return [
        'id'           => $_SESSION['user_id'] ?? null,
        'username'     => $_SESSION['username'] ?? '',
        'nama_lengkap' => $_SESSION['nama_lengkap'] ?? 'Pengguna',
        'jabatan'      => $_SESSION['jabatan'] ?? '',
        'role'         => $_SESSION['role'] ?? 'admin_tu',
    ];
}

function has_role(array $allowed_roles): bool {
    if (!is_logged_in()) {
        return false;
    }
    return in_array($_SESSION['role'] ?? '', $allowed_roles, true);
}

function require_login(string $redirect_to = 'index.php'): void {
    if (!is_logged_in()) {
        $_SESSION['flash_error'] = 'Silakan masuk terlebih dahulu untuk mengakses SIAAP.';
        header('Location: ' . $redirect_to);
        exit;
    }
}

function require_role(array $allowed_roles, string $fallback_url = 'index.php'): void {
    require_login($fallback_url);
    if (!has_role($allowed_roles)) {
        $_SESSION['flash_error'] = 'Akses ditolak! Peran Anda tidak memiliki izin pada menu ini.';
        header('Location: ' . $fallback_url);
        exit;
    }
}

function csrf_token(): string {
    if (empty($_SESSION['csrf_token'])) {
        $_SESSION['csrf_token'] = bin2hex(random_bytes(32));
    }
    return $_SESSION['csrf_token'];
}

function verify_csrf_token(?string $token): bool {
    if (empty($_SESSION['csrf_token']) || $token === null) {
        return false;
    }
    return hash_equals($_SESSION['csrf_token'], $token);
}
