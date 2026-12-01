<?php

namespace Tests\Feature;

use App\Models\Pengaturan;
use App\Models\User;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Http;
use Tests\TestCase;

class UpdateSystemTest extends TestCase
{
    protected function tearDown(): void
    {
        File::deleteDirectory(storage_path('app/desktop-updates'));
        File::deleteDirectory(storage_path('app/web-updates'));
        File::put(base_path('version.json'), json_encode([
            'version'  => '1.0.0',
            'channel'  => 'stable',
            'built_at' => '2026-12-01T19:55:00+08:00',
        ], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES) . PHP_EOL);
        Pengaturan::query()->whereIn('kunci', [
            'github_repo',
            'github_web_prefix',
            'github_desktop_prefix',
            'github_token_enc',
            'desktop_local_manifest',
        ])->delete();
        Cache::forget('siaap.github_updates.last');
        parent::tearDown();
    }

    public function test_admin_can_check_github_and_mirror_desktop_installer_locally_for_offline_xojo(): void
    {
        $admin = User::query()->where('username', 'superadmin')->firstOrFail();

        // 1. Simpan konfigurasi repo GitHub lewat halaman Admin
        $this->actingAs($admin)
            ->post('/master/updates/config', [
                'github_repo'           => 'cendekia/siaap-test',
                'github_web_prefix'     => 'web-v',
                'github_desktop_prefix' => 'desktop-v',
            ])
            ->assertRedirect('/master/updates');

        $fakeExeBinary = "MZ_FAKE_INNO_SETUP_INSTALLER_PAYLOAD_SIAAP_V1.1.0";

        Http::fake([
            'https://api.github.com/repos/cendekia/siaap-test/releases*' => Http::response([
                [
                    'tag_name'     => 'desktop-v1.1.0',
                    'name'         => 'Xojo Desktop v1.1.0',
                    'body'         => 'Perbaikan struk termal Bluetooth.',
                    'draft'        => false,
                    'prerelease'   => false,
                    'published_at' => '2026-12-01T12:00:00Z',
                    'assets'       => [
                        [
                            'name'                 => 'SIAAP-Desktop-Setup-v1.1.0.exe',
                            'size'                 => strlen($fakeExeBinary),
                            'url'                  => 'https://api.github.com/repos/cendekia/siaap-test/releases/assets/991',
                            'browser_download_url' => 'https://github.com/cendekia/siaap-test/releases/download/desktop-v1.1.0/SIAAP-Desktop-Setup-v1.1.0.exe',
                        ],
                    ],
                ],
                [
                    'tag_name'     => 'web-v1.2.0',
                    'name'         => 'Web Admin v1.2.0',
                    'body'         => 'Tambah laporan RKAS.',
                    'draft'        => false,
                    'prerelease'   => false,
                    'published_at' => '2026-12-01T11:00:00Z',
                    'assets'       => [
                        [
                            'name'                 => 'siaap-web-v1.2.0.zip',
                            'size'                 => 102400,
                            'url'                  => 'https://api.github.com/repos/cendekia/siaap-test/releases/assets/992',
                            'browser_download_url' => 'https://github.com/cendekia/siaap-test/releases/download/web-v1.2.0/siaap-web-v1.2.0.zip',
                        ],
                    ],
                ],
            ], 200),
            'https://github.com/cendekia/siaap-test/releases/download/desktop-v1.1.0/SIAAP-Desktop-Setup-v1.1.0.exe' => Http::response($fakeExeBinary, 200),
        ]);

        // 2. Halaman Admin cek update -> mendeteksi Web 1.2.0 dan Desktop .exe 1.1.0
        $this->actingAs($admin)
            ->post('/master/updates/check')
            ->assertRedirect('/master/updates')
            ->assertSessionHas('success');

        // 3. Halaman Admin mengunduh installer .exe dari GitHub ke server lokal
        $this->actingAs($admin)
            ->post('/master/updates/mirror-desktop')
            ->assertRedirect('/master/updates')
            ->assertSessionHas('success');

        // 4. Xojo Desktop mengecek endpoint LOKAL (tidak pernah hubungi GitHub!)
        $this->getJson('/api/v1/desktop/latest?current_version=1.0.0')
            ->assertOk()
            ->assertJsonPath('available', true)
            ->assertJsonPath('update_required', true)
            ->assertJsonPath('offline_mirror', true)
            ->assertJsonPath('version', '1.1.0')
            ->assertJsonPath('filename', 'SIAAP-Desktop-Setup-v1.1.0.exe');

        // 5. Xojo Desktop sudah versi 1.1.0 -> update_required = false
        $this->getJson('/api/v1/desktop/latest?current_version=1.1.0')
            ->assertOk()
            ->assertJsonPath('available', true)
            ->assertJsonPath('update_required', false);

        // 6. Xojo Desktop mengunduh .exe langsung dari Raspberry Pi / Server Lokal
        $download = $this->get('/api/v1/desktop/download');
        $download->assertOk();
        $download->assertHeader('X-SIAAP-Version', '1.1.0');
        $this->assertSame($fakeExeBinary, file_get_contents($download->getFile()->getPathname()));
    }

    public function test_admin_can_apply_web_update_from_zip_without_overwriting_env(): void
    {
        $admin = User::query()->where('username', 'superadmin')->firstOrFail();
        $envBefore = File::get(base_path('.env'));

        $tmpZip = storage_path('app/test-web-release.zip');
        $zip = new \ZipArchive();
        $this->assertTrue($zip->open($tmpZip, \ZipArchive::CREATE | \ZipArchive::OVERWRITE) === true);
        $zip->addEmptyDir('app');
        $zip->addEmptyDir('routes');
        $zip->addFromString('.env', 'APP_KEY=SHOULD_NOT_OVERWRITE');
        $zip->addFromString('version.json', json_encode(['version' => '1.2.0', 'channel' => 'stable']));
        $zip->close();

        $zipBinary = File::get($tmpZip);
        @unlink($tmpZip);

        Pengaturan::query()->updateOrCreate(['kunci' => 'github_repo'], ['nilai' => 'cendekia/siaap-test']);

        Http::fake([
            'https://api.github.com/repos/cendekia/siaap-test/releases*' => Http::response([
                [
                    'tag_name'   => 'web-v1.2.0',
                    'name'       => 'Web v1.2.0',
                    'body'       => 'Rilis uji Web.',
                    'draft'      => false,
                    'prerelease' => false,
                    'assets'     => [
                        [
                            'name'                 => 'siaap-web-v1.2.0.zip',
                            'size'                 => strlen($zipBinary),
                            'url'                  => 'https://api.github.com/repos/cendekia/siaap-test/releases/assets/993',
                            'browser_download_url' => 'https://github.com/cendekia/siaap-test/releases/download/web-v1.2.0/siaap-web-v1.2.0.zip',
                        ],
                    ],
                ],
            ], 200),
            'https://github.com/cendekia/siaap-test/releases/download/web-v1.2.0/siaap-web-v1.2.0.zip' => Http::response($zipBinary, 200),
        ]);

        $this->actingAs($admin)
            ->post('/master/updates/apply-web')
            ->assertRedirect('/master/updates')
            ->assertSessionHas('success');

        $versionAfter = json_decode(File::get(base_path('version.json')), true);
        $this->assertSame('1.2.0', $versionAfter['version']);
        $this->assertSame($envBefore, File::get(base_path('.env')));
    }
}
