<?php

use App\Http\Controllers\Api\DesktopUpdateController;
use App\Http\Controllers\Api\NotificationFeedController;
use App\Http\Controllers\Api\ServerStatusController;
use App\Http\Controllers\Api\SyncController;
use App\Http\Controllers\Api\XojoAuthController;
use Illuminate\Support\Facades\Route;

// Endpoint Cek Host untuk Xojo Desktop & monitoring kesehatan server (termasuk info installer lokal)
Route::get('/server-status', [ServerStatusController::class, 'show'])->name('api.server-status');

Route::prefix('v1')->group(function (): void {
    Route::get('/server-status', [ServerStatusController::class, 'show']);

    // Autentikasi & Quick Switch Operator untuk Client Desktop Xojo
    Route::post('/auth/login', [XojoAuthController::class, 'login']);
    Route::post('/auth/quick-switch', [XojoAuthController::class, 'quickSwitch']);

    // Sinkronisasi SQLite Xojo <-> MariaDB siaap_db
    Route::get('/sync/pull', [SyncController::class, 'pull']);
    Route::post('/sync/push', [SyncController::class, 'push']);

    // Update Installer Desktop Xojo (100% dari cache lokal Raspberry Pi / Web Server, tanpa akses internet)
    Route::get('/desktop/latest', [DesktopUpdateController::class, 'latest']);
    Route::get('/desktop/download', [DesktopUpdateController::class, 'download']);

    // Feed Notifikasi Transaksi untuk halaman Kepala Sekolah & Ketua Yayasan (polling ringan)
    Route::get('/notifications/feed', [NotificationFeedController::class, 'feed']);
});
