<?php

namespace App\Http\Controllers;

use App\Models\User;
use Illuminate\Support\Facades\DB;
use Illuminate\View\View;

class DashboardController extends Controller
{
    public function index(): View
    {
        $stats = [
            'users_active'    => User::query()->where('is_active', true)->count(),
            'rekening_count'  => DB::table('rekening_kas_bank')->whereNull('deleted_at')->where('is_active', 1)->count(),
            'saldo_awal_sum'  => (float) DB::table('rekening_kas_bank')->whereNull('deleted_at')->where('is_active', 1)->sum('saldo_awal'),
            'jenis_count'     => DB::table('jenis_transaksi')->whereNull('deleted_at')->where('is_active', 1)->count(),
            'coa_count'       => DB::table('coa_accounts')->whereNull('deleted_at')->where('is_active', 1)->count(),
            'siswa_count'     => DB::table('siswa')->whereNull('deleted_at')->where('status', 'AKTIF')->count(),
            'sync_count'      => DB::table('sync_logs')->count(),
        ];

        $signatories = User::query()
            ->whereIn('role', ['kepsek', 'ketua_yayasan'])
            ->where('is_active', true)
            ->orderByDesc('is_default_signatory')
            ->get()
            ->groupBy('role');

        $notifications = DB::table('notifikasi_aktivitas')
            ->orderByDesc('id')
            ->limit(15)
            ->get();

        $latestNotifId = (int) ($notifications->max('id') ?? 0);

        return view('dashboard.index', [
            'stats'         => $stats,
            'signatories'   => $signatories,
            'notifications' => $notifications,
            'latestNotifId' => $latestNotifId,
        ]);
    }
}
