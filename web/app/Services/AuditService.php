<?php

namespace App\Services;

use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Throwable;

class AuditService
{
    public static function record(
        string $aksi,
        string $entityType,
        ?string $entityUuid = null,
        ?array $before = null,
        ?array $after = null,
        ?string $keterangan = null,
        string $channel = 'WEB',
        ?string $deviceCode = null,
        ?int $userId = null,
        ?string $operatorName = null
    ): void {
        try {
            $authUser = auth()->user();
            DB::table('audit_logs')->insert([
                'uuid'          => (string) Str::uuid(),
                'user_id'       => $userId ?? $authUser?->id,
                'operator_name' => $operatorName ?? $authUser?->nama_lengkap ?? 'Sistem',
                'channel'       => $channel,
                'device_code'   => $deviceCode,
                'aksi'          => $aksi,
                'entity_type'   => $entityType,
                'entity_uuid'   => $entityUuid,
                'data_sebelum'  => $before !== null ? json_encode($before, JSON_UNESCAPED_UNICODE) : null,
                'data_sesudah'  => $after !== null ? json_encode($after, JSON_UNESCAPED_UNICODE) : null,
                'keterangan'    => $keterangan,
                'ip_address'    => request()?->ip(),
                'created_at'    => now(),
            ]);
        } catch (Throwable) {
            // Jangan gagalkan alur utama hanya karena pencatatan audit opsional
        }
    }
}
