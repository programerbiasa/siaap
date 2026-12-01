<?php

use App\Http\Controllers\AuthController;
use App\Http\Controllers\BrandingController;
use App\Http\Controllers\DashboardController;
use App\Http\Controllers\MasterJenisTransaksiController;
use App\Http\Controllers\MasterRekeningController;
use App\Http\Controllers\UpdateController;
use App\Http\Controllers\UserController;
use Illuminate\Support\Facades\Route;

Route::get('/', fn () => auth()->check() ? redirect()->route('dashboard') : redirect()->route('login'));

Route::middleware('guest')->group(function (): void {
    Route::get('/login', [AuthController::class, 'showLogin'])->name('login');
    Route::post('/login', [AuthController::class, 'login'])->name('login.attempt');
});

Route::middleware('auth')->group(function (): void {
    Route::post('/logout', [AuthController::class, 'logout'])->name('logout');
    Route::get('/dashboard', [DashboardController::class, 'index'])->name('dashboard');

    Route::prefix('master')->name('master.')->middleware('role:superadmin,admin_tu')->group(function (): void {
        Route::get('/branding', [BrandingController::class, 'edit'])->name('branding.edit');
        Route::post('/branding', [BrandingController::class, 'update'])->name('branding.update');

        Route::get('/users', [UserController::class, 'index'])->name('users.index');
        Route::post('/users', [UserController::class, 'store'])->name('users.store');
        Route::put('/users/{user}', [UserController::class, 'update'])->name('users.update');
        Route::delete('/users/{user}', [UserController::class, 'destroy'])->name('users.destroy');

        Route::get('/rekening', [MasterRekeningController::class, 'index'])->name('rekening.index');
        Route::post('/rekening', [MasterRekeningController::class, 'store'])->name('rekening.store');
        Route::delete('/rekening/{id}', [MasterRekeningController::class, 'destroy'])->name('rekening.destroy');

        Route::get('/jenis-transaksi', [MasterJenisTransaksiController::class, 'index'])->name('jenis-transaksi.index');
        Route::post('/jenis-transaksi', [MasterJenisTransaksiController::class, 'store'])->name('jenis-transaksi.store');
        Route::delete('/jenis-transaksi/{id}', [MasterJenisTransaksiController::class, 'destroy'])->name('jenis-transaksi.destroy');

        Route::get('/updates', [UpdateController::class, 'index'])->name('updates.index');
        Route::post('/updates/config', [UpdateController::class, 'saveConfig'])->name('updates.config');
        Route::post('/updates/check', [UpdateController::class, 'check'])->name('updates.check');
        Route::post('/updates/apply-web', [UpdateController::class, 'applyWeb'])->name('updates.apply-web');
        Route::post('/updates/mirror-desktop', [UpdateController::class, 'mirrorDesktop'])->name('updates.mirror-desktop');
    });
});
