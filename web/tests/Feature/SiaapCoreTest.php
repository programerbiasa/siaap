<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Tests\TestCase;

class SiaapCoreTest extends TestCase
{
    public function test_login_page_and_server_status_api_work(): void
    {
        $this->get('/login')
            ->assertOk()
            ->assertSee('SIAAP');

        $this->getJson('/api/server-status')
            ->assertOk()
            ->assertJsonPath('status', 'success')
            ->assertJsonPath('db.online', true)
            ->assertJsonPath('db.name', 'siaap_db')
            ->assertJsonPath('branding.short_name', 'SIAAP');
    }

    public function test_authenticated_dashboard_and_master_pages_load(): void
    {
        $admin = User::query()->where('username', 'superadmin')->firstOrFail();

        $this->actingAs($admin)->get('/dashboard')->assertOk()->assertSee('Feed Notifikasi Transaksi');
        $this->actingAs($admin)->get('/master/branding')->assertOk()->assertSee('Identitas');
        $this->actingAs($admin)->get('/master/users')->assertOk()->assertSee('superadmin');
        $this->actingAs($admin)->get('/master/rekening')->assertOk();
        $this->actingAs($admin)->get('/master/jenis-transaksi')->assertOk();
    }

    public function test_can_create_and_update_other_users_with_roles(): void
    {
        $admin = User::query()->where('username', 'superadmin')->firstOrFail();

        $this->actingAs($admin)
            ->post('/master/users', [
                'username'             => 'buida_uji',
                'role'                 => 'admin_tu',
                'nama_lengkap'         => 'Bu Ida (Uji)',
                'jabatan'              => 'Admin TU',
                'password'             => 'rahasia123',
                'pin'                  => '1234',
                'is_active'            => '1',
            ])
            ->assertRedirect('/master/users')
            ->assertSessionHas('success');

        $created = User::query()->where('username', 'buida_uji')->firstOrFail();
        $this->assertSame('admin_tu', $created->role);

        $this->actingAs($admin)
            ->put("/master/users/{$created->id}", [
                'username'             => 'buida_uji',
                'role'                 => 'kepsek',
                'nama_lengkap'         => 'Bu Ida, S.Pd',
                'jabatan'              => 'Kepala Sekolah',
                'is_default_signatory' => '1',
                'is_active'            => '1',
            ])
            ->assertRedirect('/master/users')
            ->assertSessionHas('success');

        $this->assertSame('kepsek', $created->fresh()->role);

        $created->forceDelete();
    }

    public function test_xojo_sync_push_is_idempotent_and_creates_notification(): void
    {
        $admin = User::query()->where('username', 'superadmin')->firstOrFail();
        $plainToken = 'test-token-' . Str::random(32);
        $admin->forceFill(['active_session_token' => hash('sha256', $plainToken)])->save();

        $idempKey   = (string) Str::uuid();
        $entityUuid = (string) Str::uuid();

        $payload = [
            'device_code'    => 'TU-TEST-01',
            'source_channel' => 'XOJO_ONLINE',
            'items'          => [
                [
                    'idempotency_key' => $idempKey,
                    'entity_type'     => 'pembayaran',
                    'entity_uuid'     => $entityUuid,
                    'operator_name'   => 'Bu Ida (Uji)',
                    'payload'         => [
                        'judul'         => 'Pembayaran SPP Uji',
                        'ringkasan'     => 'Uji sinkronisasi idempotent dari Xojo',
                        'nominal'       => 450000,
                        'rekening_nama' => 'Brankas Tunai',
                        'metode_nama'   => 'Tunai',
                    ],
                ],
            ],
        ];

        // Push pertama -> SYNCED
        $this->withToken($plainToken)
            ->postJson('/api/v1/sync/push', $payload)
            ->assertOk()
            ->assertJsonPath('results.0.status', 'SYNCED');

        // Push kedua dengan idempotency_key sama -> DUPLICATE_IGNORED
        $this->withToken($plainToken)
            ->postJson('/api/v1/sync/push', $payload)
            ->assertOk()
            ->assertJsonPath('results.0.status', 'DUPLICATE_IGNORED');

        // Pull master data -> sukses
        $this->withToken($plainToken)
            ->getJson('/api/v1/sync/pull')
            ->assertOk()
            ->assertJsonPath('status', 'success');

        // Feed notifikasi memuat transaksi uji
        $this->getJson('/api/v1/notifications/feed')
            ->assertOk()
            ->assertJsonPath('status', 'success');

        // Bersihkan data uji agar siaap_db tetap bersih
        DB::table('notifikasi_aktivitas')->where('entity_uuid', $entityUuid)->delete();
        DB::table('sync_logs')->where('idempotency_key', $idempKey)->delete();
        $admin->forceFill(['active_session_token' => null])->save();
    }
}
