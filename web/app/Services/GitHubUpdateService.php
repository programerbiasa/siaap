<?php

namespace App\Services;

use App\Models\Pengaturan;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Http;
use RuntimeException;
use Throwable;
use ZipArchive;

class GitHubUpdateService
{
    private const CACHE_KEY = 'siaap.github_updates.last';

    public function getInstalledWebVersion(): array
    {
        $path = config('siaap.version_file', base_path('version.json'));
        $fallback = [
            'version'  => '1.0.0',
            'channel'  => 'stable',
            'built_at' => null,
        ];

        if (!File::isFile($path)) {
            return $fallback;
        }

        $decoded = json_decode((string) File::get($path), true);
        if (!is_array($decoded)) {
            return $fallback;
        }

        return [
            'version'  => $this->normalizeVersion((string) ($decoded['version'] ?? '1.0.0')),
            'channel'  => (string) ($decoded['channel'] ?? 'stable'),
            'built_at' => $decoded['built_at'] ?? null,
        ];
    }

    public function getConfig(): array
    {
        try {
            $rows = Pengaturan::query()
                ->whereIn('kunci', [
                    'github_repo',
                    'github_web_prefix',
                    'github_desktop_prefix',
                    'github_token_enc',
                ])
                ->pluck('nilai', 'kunci')
                ->all();
        } catch (Throwable) {
            $rows = [];
        }

        $repo = trim((string) ($rows['github_repo'] ?? config('siaap.default_github_repo', '')));
        $webPrefix = trim((string) ($rows['github_web_prefix'] ?? config('siaap.default_web_tag_prefix', 'web-v')));
        $desktopPrefix = trim((string) ($rows['github_desktop_prefix'] ?? config('siaap.default_desktop_tag_prefix', 'desktop-v')));
        $hasToken = !empty($rows['github_token_enc']);

        return [
            'github_repo'           => $repo,
            'github_web_prefix'     => $webPrefix ?: 'web-v',
            'github_desktop_prefix' => $desktopPrefix ?: 'desktop-v',
            'has_token'             => $hasToken,
        ];
    }

    public function saveConfig(array $data): array
    {
        $repo = trim((string) ($data['github_repo'] ?? ''));
        $webPrefix = trim((string) ($data['github_web_prefix'] ?? 'web-v')) ?: 'web-v';
        $desktopPrefix = trim((string) ($data['github_desktop_prefix'] ?? 'desktop-v')) ?: 'desktop-v';

        Pengaturan::query()->updateOrCreate(
            ['kunci' => 'github_repo'],
            ['nilai' => $repo, 'keterangan' => 'Repositori GitHub sumber rilis SIAAP (owner/repo)']
        );
        Pengaturan::query()->updateOrCreate(
            ['kunci' => 'github_web_prefix'],
            ['nilai' => $webPrefix, 'keterangan' => 'Prefix tag rilis Web Laravel pada GitHub Releases']
        );
        Pengaturan::query()->updateOrCreate(
            ['kunci' => 'github_desktop_prefix'],
            ['nilai' => $desktopPrefix, 'keterangan' => 'Prefix tag rilis Desktop Xojo (.exe) pada GitHub Releases']
        );

        if (!empty($data['clear_token'])) {
            Pengaturan::query()->where('kunci', 'github_token_enc')->delete();
        } elseif (!empty($data['github_token'])) {
            Pengaturan::query()->updateOrCreate(
                ['kunci' => 'github_token_enc'],
                [
                    'nilai'      => Crypt::encryptString(trim((string) $data['github_token'])),
                    'keterangan' => 'Token GitHub terenkripsi untuk repositori privat',
                ]
            );
        }

        Cache::forget(self::CACHE_KEY);

        return $this->getConfig();
    }

    public function getLocalDesktopManifest(): array
    {
        $default = [
            'available'     => false,
            'version'       => null,
            'tag'           => null,
            'filename'      => null,
            'size_bytes'    => 0,
            'sha256'        => null,
            'downloaded_at' => null,
            'release_notes' => null,
            'file_path'     => null,
        ];

        try {
            $raw = Pengaturan::query()->where('kunci', 'desktop_local_manifest')->value('nilai');
        } catch (Throwable) {
            return $default;
        }

        if (empty($raw)) {
            return $default;
        }

        $manifest = json_decode((string) $raw, true);
        if (!is_array($manifest) || empty($manifest['filename'])) {
            return $default;
        }

        $safeFilename = $this->sanitizeExeFilename((string) $manifest['filename']);
        $fullPath = $this->desktopStorageDir() . DIRECTORY_SEPARATOR . $safeFilename;

        if (!File::isFile($fullPath)) {
            return $default;
        }

        return [
            'available'     => true,
            'version'       => $this->normalizeVersion((string) ($manifest['version'] ?? '0.0.0')),
            'tag'           => $manifest['tag'] ?? null,
            'filename'      => $safeFilename,
            'size_bytes'    => (int) ($manifest['size_bytes'] ?? File::size($fullPath)),
            'sha256'        => $manifest['sha256'] ?? null,
            'downloaded_at' => $manifest['downloaded_at'] ?? null,
            'release_notes' => $manifest['release_notes'] ?? null,
            'file_path'     => $fullPath,
        ];
    }

    public function getLastCheckResult(): ?array
    {
        $cached = Cache::get(self::CACHE_KEY);
        return is_array($cached) ? $cached : null;
    }

    public function checkGitHubUpdates(): array
    {
        $cfg = $this->getConfig();
        if (empty($cfg['github_repo'])) {
            throw new RuntimeException('Repositori GitHub belum diatur. Isi kolom owner/repo terlebih dahulu.');
        }

        $url = "https://api.github.com/repos/{$cfg['github_repo']}/releases?per_page=15";

        $response = Http::withHeaders($this->githubHeaders())
            ->connectTimeout(4)
            ->timeout(12)
            ->get($url);

        if ($response->failed()) {
            $msg = $response->json('message') ?: ('HTTP ' . $response->status());
            throw new RuntimeException("Gagal memeriksa GitHub Releases: {$msg}");
        }

        $releases = $response->json();
        if (!is_array($releases)) {
            throw new RuntimeException('Respons GitHub Releases tidak valid.');
        }

        $installedWeb = $this->getInstalledWebVersion();
        $localDesktop = $this->getLocalDesktopManifest();

        $latestWeb = $this->findLatestWebRelease($releases, $cfg['github_web_prefix']);
        $latestDesktop = $this->findLatestDesktopRelease($releases, $cfg['github_desktop_prefix']);

        $webHasUpdate = $latestWeb !== null
            && version_compare($latestWeb['version'], $installedWeb['version'], '>');

        $desktopHasUpdate = $latestDesktop !== null
            && (!$localDesktop['available'] || version_compare($latestDesktop['version'], (string) $localDesktop['version'], '>'));

        $result = [
            'checked_at'         => now()->format('Y-m-d H:i:s'),
            'repo'               => $cfg['github_repo'],
            'installed_web'      => $installedWeb,
            'local_desktop'      => $localDesktop,
            'remote_web'         => $latestWeb,
            'remote_desktop'     => $latestDesktop,
            'web_has_update'     => $webHasUpdate,
            'desktop_has_update' => $desktopHasUpdate,
        ];

        Cache::put(self::CACHE_KEY, $result, now()->addMinutes(30));

        return $result;
    }

    public function syncFromGitHub(bool $updateWeb = true, bool $mirrorDesktop = true): array
    {
        $check = $this->checkGitHubUpdates();
        $actions = [];

        if ($mirrorDesktop && $check['desktop_has_update'] && !empty($check['remote_desktop'])) {
            $mirrored = $this->mirrorDesktopInstaller($check['remote_desktop']);
            $actions['desktop'] = "Installer Desktop v{$mirrored['version']} ({$mirrored['filename']}) berhasil disimpan ke server lokal.";
        }

        if ($updateWeb && $check['web_has_update'] && !empty($check['remote_web'])) {
            $applied = $this->applyWebUpdate($check['remote_web']);
            $actions['web'] = "Aplikasi Web berhasil diperbarui ke versi {$applied['version']}.";
        }

        return [
            'check'   => $this->refreshSummaryWithLocalState($check),
            'actions' => $actions,
        ];
    }

    public function mirrorDesktopInstaller(array $remoteDesktop): array
    {
        $filename = $this->sanitizeExeFilename((string) ($remoteDesktop['asset_name'] ?? ''));
        $downloadUrl = $this->resolveAssetDownloadUrl($remoteDesktop);

        $dir = $this->desktopStorageDir();
        if (!File::isDirectory($dir)) {
            File::makeDirectory($dir, 0755, true);
        }

        $tempPath = $dir . DIRECTORY_SEPARATOR . $filename . '.part';
        $finalPath = $dir . DIRECTORY_SEPARATOR . $filename;

        $this->streamDownloadToFile($downloadUrl, $tempPath, !empty($remoteDesktop['asset_api_url']) && $this->hasToken());

        if (!File::isFile($tempPath) || File::size($tempPath) === 0) {
            @unlink($tempPath);
            throw new RuntimeException('File installer .exe yang diunduh kosong.');
        }

        // Hapus installer lama agar penyimpanan SSD Raspberry Pi tetap hemat
        foreach (File::glob($dir . DIRECTORY_SEPARATOR . '*.exe') ?: [] as $oldExe) {
            if (realpath($oldExe) !== realpath($finalPath)) {
                @unlink($oldExe);
            }
        }

        if (File::isFile($finalPath)) {
            @unlink($finalPath);
        }
        if (!@rename($tempPath, $finalPath)) {
            File::move($tempPath, $finalPath);
        }

        $manifest = [
            'version'       => $this->normalizeVersion((string) ($remoteDesktop['version'] ?? '1.0.0')),
            'tag'           => (string) ($remoteDesktop['tag'] ?? ''),
            'filename'      => $filename,
            'size_bytes'    => File::size($finalPath),
            'sha256'        => hash_file('sha256', $finalPath),
            'downloaded_at' => now()->format('Y-m-d H:i:s'),
            'release_notes' => (string) ($remoteDesktop['notes'] ?? ''),
        ];

        Pengaturan::query()->updateOrCreate(
            ['kunci' => 'desktop_local_manifest'],
            [
                'nilai'      => json_encode($manifest, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES),
                'keterangan' => 'Metadata installer Inno Setup (.exe) Xojo Desktop yang tersimpan lokal di server',
            ]
        );

        AuditService::record(
            aksi: 'MIRROR_DESKTOP_INSTALLER',
            entityType: 'desktop_updates',
            after: $manifest,
            keterangan: "Mengunduh installer Xojo Desktop {$filename} (v{$manifest['version']}) ke server lokal"
        );

        Cache::forget(self::CACHE_KEY);

        return $this->getLocalDesktopManifest();
    }

    public function applyWebUpdate(array $remoteWeb): array
    {
        if (!class_exists(ZipArchive::class)) {
            throw new RuntimeException('Ekstensi PHP ZipArchive tidak tersedia pada server ini.');
        }

        $downloadUrl = $this->resolveAssetDownloadUrl($remoteWeb);
        $stagingBase = config('siaap.web_staging_dir', storage_path('app/web-updates'));
        if (!File::isDirectory($stagingBase)) {
            File::makeDirectory($stagingBase, 0755, true);
        }

        $zipPath = $stagingBase . DIRECTORY_SEPARATOR . 'web-update-' . date('YmdHis') . '.zip';
        $extractDir = $stagingBase . DIRECTORY_SEPARATOR . 'extract-' . date('YmdHis');

        try {
            $this->streamDownloadToFile($downloadUrl, $zipPath, !empty($remoteWeb['asset_api_url']) && $this->hasToken());

            $zip = new ZipArchive();
            if ($zip->open($zipPath) !== true) {
                throw new RuntimeException('Gagal membuka berkas ZIP pembaruan Web.');
            }

            File::makeDirectory($extractDir, 0755, true);
            $zip->extractTo($extractDir);
            $zip->close();

            $sourceRoot = $this->detectLaravelRoot($extractDir);
            $this->copyDirectorySafely($sourceRoot, base_path(), config('siaap.web_update_protected_paths', []));

            // Pastikan version.json mencerminkan versi yang baru dipasang bila belum ikut di paket
            $targetVersion = $this->normalizeVersion((string) ($remoteWeb['version'] ?? '1.0.0'));
            File::put(
                config('siaap.version_file', base_path('version.json')),
                json_encode([
                    'version'  => $targetVersion,
                    'channel'  => 'stable',
                    'built_at' => now()->toIso8601String(),
                ], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES)
            );

            Artisan::call('migrate', ['--force' => true]);
            Artisan::call('optimize:clear');
            app(BrandingService::class)->clearCache();
            Cache::forget(self::CACHE_KEY);

            AuditService::record(
                aksi: 'APPLY_WEB_UPDATE',
                entityType: 'system_update',
                after: [
                    'version' => $targetVersion,
                    'tag'     => $remoteWeb['tag'] ?? null,
                ],
                keterangan: "Memperbarui aplikasi Web SIAAP ke versi {$targetVersion}"
            );

            return [
                'version' => $targetVersion,
                'tag'     => $remoteWeb['tag'] ?? null,
            ];
        } finally {
            if (File::isFile($zipPath)) {
                @unlink($zipPath);
            }
            if (File::isDirectory($extractDir)) {
                File::deleteDirectory($extractDir);
            }
        }
    }

    private function findLatestWebRelease(array $releases, string $webPrefix): ?array
    {
        foreach ($releases as $rel) {
            if (!empty($rel['draft']) || !empty($rel['prerelease'])) {
                continue;
            }
            $tag = (string) ($rel['tag_name'] ?? '');
            $assets = is_array($rel['assets'] ?? null) ? $rel['assets'] : [];

            $zipAsset = null;
            foreach ($assets as $asset) {
                $name = (string) ($asset['name'] ?? '');
                if (str_ends_with(strtolower($name), '.zip') && !str_contains(strtolower($name), 'desktop')) {
                    $zipAsset = $asset;
                    break;
                }
            }

            $matchesPrefix = $webPrefix !== '' && str_starts_with($tag, $webPrefix);
            if ($zipAsset && ($matchesPrefix || str_contains(strtolower((string) $zipAsset['name']), 'web'))) {
                return [
                    'tag'                  => $tag,
                    'version'              => $this->normalizeVersion($tag, $webPrefix),
                    'name'                 => (string) ($rel['name'] ?? $tag),
                    'notes'                => (string) ($rel['body'] ?? ''),
                    'published_at'         => $rel['published_at'] ?? null,
                    'asset_name'           => (string) $zipAsset['name'],
                    'asset_size'           => (int) ($zipAsset['size'] ?? 0),
                    'browser_download_url' => (string) ($zipAsset['browser_download_url'] ?? ''),
                    'asset_api_url'        => (string) ($zipAsset['url'] ?? ''),
                ];
            }
        }

        return null;
    }

    private function findLatestDesktopRelease(array $releases, string $desktopPrefix): ?array
    {
        foreach ($releases as $rel) {
            if (!empty($rel['draft']) || !empty($rel['prerelease'])) {
                continue;
            }
            $tag = (string) ($rel['tag_name'] ?? '');
            $assets = is_array($rel['assets'] ?? null) ? $rel['assets'] : [];

            $exeAsset = null;
            foreach ($assets as $asset) {
                $name = (string) ($asset['name'] ?? '');
                if (str_ends_with(strtolower($name), '.exe')) {
                    $exeAsset = $asset;
                    break;
                }
            }

            $matchesPrefix = $desktopPrefix !== '' && str_starts_with($tag, $desktopPrefix);
            if ($exeAsset && ($matchesPrefix || str_ends_with(strtolower((string) $exeAsset['name']), '.exe'))) {
                return [
                    'tag'                  => $tag,
                    'version'              => $this->normalizeVersion($tag, $desktopPrefix),
                    'name'                 => (string) ($rel['name'] ?? $tag),
                    'notes'                => (string) ($rel['body'] ?? ''),
                    'published_at'         => $rel['published_at'] ?? null,
                    'asset_name'           => (string) $exeAsset['name'],
                    'asset_size'           => (int) ($exeAsset['size'] ?? 0),
                    'browser_download_url' => (string) ($exeAsset['browser_download_url'] ?? ''),
                    'asset_api_url'        => (string) ($exeAsset['url'] ?? ''),
                ];
            }
        }

        return null;
    }

    private function resolveAssetDownloadUrl(array $release): string
    {
        if ($this->hasToken() && !empty($release['asset_api_url'])) {
            return (string) $release['asset_api_url'];
        }

        $url = (string) ($release['browser_download_url'] ?: ($release['asset_api_url'] ?? ''));
        if ($url === '') {
            throw new RuntimeException('URL unduhan aset rilis GitHub tidak ditemukan.');
        }

        return $url;
    }

    private function streamDownloadToFile(string $url, string $destPath, bool $isGitHubAssetApi): void
    {
        $headers = $this->githubHeaders($isGitHubAssetApi ? 'application/octet-stream' : 'application/octet-stream');

        $response = Http::withHeaders($headers)
            ->connectTimeout(5)
            ->timeout(180)
            ->withOptions(['sink' => $destPath])
            ->get($url);

        if ($response->failed()) {
            @unlink($destPath);
            throw new RuntimeException('Gagal mengunduh file rilis (HTTP ' . $response->status() . ').');
        }
    }

    private function detectLaravelRoot(string $extractDir): string
    {
        if (File::isDirectory($extractDir . DIRECTORY_SEPARATOR . 'app') && File::isDirectory($extractDir . DIRECTORY_SEPARATOR . 'routes')) {
            return $extractDir;
        }

        $subDirs = File::directories($extractDir);
        foreach ($subDirs as $sub) {
            if (File::isDirectory($sub . DIRECTORY_SEPARATOR . 'app') && File::isDirectory($sub . DIRECTORY_SEPARATOR . 'routes')) {
                return $sub;
            }
        }

        throw new RuntimeException('Struktur paket ZIP pembaruan Web tidak valid (folder app/ dan routes/ tidak ditemukan).');
    }

    private function copyDirectorySafely(string $src, string $dst, array $protectedPaths): void
    {
        $src = rtrim($src, DIRECTORY_SEPARATOR);
        $dst = rtrim($dst, DIRECTORY_SEPARATOR);

        $iterator = new \RecursiveIteratorIterator(
            new \RecursiveDirectoryIterator($src, \FilesystemIterator::SKIP_DOTS),
            \RecursiveIteratorIterator::SELF_FIRST
        );

        foreach ($iterator as $item) {
            $relPath = ltrim(str_replace($src, '', $item->getPathname()), DIRECTORY_SEPARATOR);
            $relUnix = str_replace('\\', '/', $relPath);

            if ($this->isProtectedRelativePath($relUnix, $protectedPaths)) {
                continue;
            }

            $targetPath = $dst . DIRECTORY_SEPARATOR . $relPath;
            if ($item->isDir()) {
                if (!File::isDirectory($targetPath)) {
                    File::makeDirectory($targetPath, 0755, true);
                }
            } else {
                $parent = dirname($targetPath);
                if (!File::isDirectory($parent)) {
                    File::makeDirectory($parent, 0755, true);
                }
                File::copy($item->getPathname(), $targetPath);
            }
        }
    }

    private function isProtectedRelativePath(string $relUnix, array $protectedPaths): bool
    {
        if (str_starts_with($relUnix, '.git/') || $relUnix === '.git' || str_starts_with($relUnix, '.env')) {
            return true;
        }

        if (str_ends_with($relUnix, '.sqlite')) {
            return true;
        }

        foreach ($protectedPaths as $protected) {
            $p = trim(str_replace('\\', '/', (string) $protected), '/');
            if ($p !== '' && ($relUnix === $p || str_starts_with($relUnix, $p . '/'))) {
                return true;
            }
        }

        return false;
    }

    private function refreshSummaryWithLocalState(array $check): array
    {
        $installedWeb = $this->getInstalledWebVersion();
        $localDesktop = $this->getLocalDesktopManifest();

        $check['installed_web'] = $installedWeb;
        $check['local_desktop'] = $localDesktop;
        $check['web_has_update'] = !empty($check['remote_web'])
            && version_compare($check['remote_web']['version'], $installedWeb['version'], '>');
        $check['desktop_has_update'] = !empty($check['remote_desktop'])
            && (!$localDesktop['available'] || version_compare($check['remote_desktop']['version'], (string) $localDesktop['version'], '>'));

        return $check;
    }

    private function githubHeaders(string $accept = 'application/vnd.github+json'): array
    {
        $headers = [
            'Accept'               => $accept,
            'User-Agent'           => 'SIAAP-Cendekia-Updater/1.0',
            'X-GitHub-Api-Version' => '2022-11-28',
        ];

        $token = $this->decryptToken();
        if ($token !== null && $token !== '') {
            $headers['Authorization'] = 'Bearer ' . $token;
        }

        return $headers;
    }

    private function hasToken(): bool
    {
        $token = $this->decryptToken();
        return $token !== null && $token !== '';
    }

    private function decryptToken(): ?string
    {
        try {
            $enc = Pengaturan::query()->where('kunci', 'github_token_enc')->value('nilai');
            if (empty($enc)) {
                return null;
            }
            return Crypt::decryptString((string) $enc);
        } catch (Throwable) {
            return null;
        }
    }

    private function desktopStorageDir(): string
    {
        return config('siaap.desktop_storage_dir', storage_path('app/desktop-updates'));
    }

    private function sanitizeExeFilename(string $name): string
    {
        $base = basename(trim($name));
        $clean = preg_replace('/[^A-Za-z0-9._-]/', '-', $base) ?: 'SIAAP-Desktop-Setup.exe';
        if (!str_ends_with(strtolower($clean), '.exe')) {
            throw new RuntimeException('Aset installer desktop harus berekstensi .exe (Inno Setup).');
        }
        return $clean;
    }

    private function normalizeVersion(string $raw, string $prefix = ''): string
    {
        $v = trim($raw);
        if ($prefix !== '' && str_starts_with($v, $prefix)) {
            $v = substr($v, strlen($prefix));
        }
        $v = ltrim($v, 'vV.-_');
        if (preg_match('/\d+(?:\.\d+){1,3}/', $v, $m)) {
            return $m[0];
        }
        return '0.0.0';
    }
}
