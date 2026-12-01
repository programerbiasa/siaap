<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\User;
use App\Services\BrandingService;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Throwable;

class SyncController extends Controller
{
    private function authenticateBearer(Request $request): ?User
    {
        $token = $request->bearerToken();
        if (empty($token)) {
            return null;
        }

        return User::query()
            ->where('active_session_token', hash('sha256', $token))
            ->where('is_active', true)
            ->first();
    }

    public function pull(Request $request, BrandingService $brandingService): JsonResponse
    {
        $operator = $this->authenticateBearer($request);
        if (!$operator) {
            return response()->json(['status' => 'error', 'message' => 'Token sesi Xojo tidak valid.'], 401);
        }

        $since = $request->query('since');

        $fetchTable = function (string $table, array $columns = ['*']) use ($since) {
            $q = DB::table($table)->select($columns);
            if (!empty($since)) {
                $q->where('updated_at', '>=', $since);
            }
            return $q->get();
        };

        return response()->json([
            'status'      => 'success',
            'server_time' => now()->format('Y-m-d H:i:s'),
            'branding'    => $brandingService->get(),
            'data'        => [
                'pengaturan'           => $fetchTable('pengaturan'),
                'users'                => DB::table('users')
                    ->select(['id', 'uuid', 'username', 'nama_lengkap', 'nip_niy', 'jabatan', 'role', 'is_default_signatory', 'is_active', 'updated_at', 'deleted_at'])
                    ->when($since, fn ($q) => $q->where('updated_at', '>=', $since))
                    ->get(),
                'tahun_ajaran'         => $fetchTable('tahun_ajaran'),
                'periode_akuntansi'    => $fetchTable('periode_akuntansi'),
                'format_nomor_dokumen' => $fetchTable('format_nomor_dokumen'),
                'coa_accounts'         => $fetchTable('coa_accounts'),
                'rkas_anggaran'        => $fetchTable('rkas_anggaran'),
                'jenis_transaksi'      => $fetchTable('jenis_transaksi'),
                'rekening_kas_bank'    => $fetchTable('rekening_kas_bank'),
                'metode_pembayaran'    => $fetchTable('metode_pembayaran'),
                'kelas'                => $fetchTable('kelas'),
                'kategori_siswa'       => $fetchTable('kategori_siswa'),
                'asal_sekolah'         => $fetchTable('asal_sekolah'),
                'printer_profiles'     => $fetchTable('printer_profiles'),
                'receipt_templates'    => $fetchTable('receipt_templates'),
            ],
        ]);
    }

    public function push(Request $request): JsonResponse
    {
        $operator = $this->authenticateBearer($request);
        if (!$operator) {
            return response()->json(['status' => 'error', 'message' => 'Token sesi Xojo tidak valid.'], 401);
        }

        $validated = $request->validate([
            'device_code'                      => ['required', 'string', 'max:40'],
            'source_channel'                   => ['nullable', 'in:XOJO_ONLINE,XOJO_OFFLINE_SYNC'],
            'items'                            => ['required', 'array', 'min:1', 'max:100'],
            'items.*.idempotency_key'          => ['required', 'uuid'],
            'items.*.entity_type'              => ['required', 'string', 'max:60'],
            'items.*.entity_uuid'              => ['required', 'uuid'],
            'items.*.operator_name'            => ['nullable', 'string', 'max:120'],
            'items.*.client_created_at'        => ['nullable', 'date'],
            'items.*.payload'                  => ['required', 'array'],
        ]);

        $deviceCode    = $validated['device_code'];
        $sourceChannel = $validated['source_channel'] ?? 'XOJO_ONLINE';
        $results       = [];

        foreach ($validated['items'] as $item) {
            $key = $item['idempotency_key'];

            try {
                $status = DB::transaction(function () use ($item, $key, $deviceCode, $sourceChannel, $operator): string {
                    $existing = DB::table('sync_logs')
                        ->where('idempotency_key', $key)
                        ->lockForUpdate()
                        ->first();

                    if ($existing) {
                        return 'DUPLICATE_IGNORED';
                    }

                    $opName  = $item['operator_name'] ?? $operator->nama_lengkap;
                    $payload = $item['payload'];

                    DB::table('sync_logs')->insert([
                        'idempotency_key'   => $key,
                        'device_code'       => $deviceCode,
                        'entity_type'       => $item['entity_type'],
                        'entity_uuid'       => $item['entity_uuid'],
                        'operator_user_id'  => $operator->id,
                        'operator_name'     => $opName,
                        'status'            => 'SYNCED',
                        'pesan'             => 'Diterima server SIAAP',
                        'client_created_at' => $item['client_created_at'] ?? now(),
                        'synced_at'         => now(),
                    ]);

                    // Buat entri notifikasi real-time untuk halaman Kepala Sekolah & Ketua Yayasan
                    DB::table('notifikasi_aktivitas')->insert([
                        'uuid'             => (string) Str::uuid(),
                        'tipe_aktivitas'   => strtoupper($item['entity_type']),
                        'judul'            => (string) ($payload['judul'] ?? ('Transaksi ' . $item['entity_type'])),
                        'ringkasan'        => (string) ($payload['ringkasan'] ?? "Dicatat oleh {$opName} via {$deviceCode}"),
                        'nominal'          => (float) ($payload['nominal'] ?? 0),
                        'rekening_nama'    => $payload['rekening_nama'] ?? null,
                        'metode_nama'      => $payload['metode_nama'] ?? null,
                        'operator_user_id' => $operator->id,
                        'operator_name'    => $opName,
                        'source_channel'   => $sourceChannel,
                        'entity_type'      => $item['entity_type'],
                        'entity_uuid'      => $item['entity_uuid'],
                        'occurred_at'      => $item['client_created_at'] ?? now(),
                        'created_at'       => now(),
                    ]);

                    return 'SYNCED';
                });

                $results[] = [
                    'idempotency_key' => $key,
                    'status'          => $status,
                ];
            } catch (Throwable $e) {
                $results[] = [
                    'idempotency_key' => $key,
                    'status'          => 'FAILED',
                    'message'         => $e->getMessage(),
                ];
            }
        }

        return response()->json([
            'status'      => 'success',
            'server_time' => now()->format('Y-m-d H:i:s'),
            'results'     => $results,
        ]);
    }
}
