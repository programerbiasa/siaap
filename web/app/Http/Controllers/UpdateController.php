<?php

namespace App\Http\Controllers;

use App\Services\GitHubUpdateService;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\View\View;
use Throwable;

class UpdateController extends Controller
{
    public function index(GitHubUpdateService $updater): View
    {
        return view('master.updates', [
            'installedWeb' => $updater->getInstalledWebVersion(),
            'localDesktop' => $updater->getLocalDesktopManifest(),
            'config'       => $updater->getConfig(),
            'lastCheck'    => $updater->getLastCheckResult(),
        ]);
    }

    public function saveConfig(Request $request, GitHubUpdateService $updater): RedirectResponse
    {
        $validated = $request->validate([
            'github_repo'           => ['required', 'regex:/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/'],
            'github_web_prefix'     => ['required', 'string', 'max:30'],
            'github_desktop_prefix' => ['required', 'string', 'max:30'],
            'github_token'          => ['nullable', 'string', 'max:255'],
            'clear_token'           => ['nullable', 'boolean'],
        ], [
            'github_repo.regex' => 'Format repo harus pemilik/nama-repo (contoh: sdcendekia/siaap).',
        ]);

        $updater->saveConfig([
            'github_repo'           => $validated['github_repo'],
            'github_web_prefix'     => $validated['github_web_prefix'],
            'github_desktop_prefix' => $validated['github_desktop_prefix'],
            'github_token'          => $validated['github_token'] ?? null,
            'clear_token'           => $request->boolean('clear_token'),
        ]);

        return redirect()
            ->route('master.updates.index')
            ->with('success', 'Konfigurasi repositori GitHub berhasil disimpan.');
    }

    public function check(Request $request, GitHubUpdateService $updater): RedirectResponse
    {
        try {
            $autoSync = $request->boolean('auto_sync');

            if ($autoSync) {
                $res = $updater->syncFromGitHub(true, true);
                $actions = $res['actions'];

                if (empty($actions)) {
                    return redirect()
                        ->route('master.updates.index')
                        ->with('success', 'Pemeriksaan GitHub selesai: Web dan installer Desktop lokal sudah versi terbaru.');
                }

                return redirect()
                    ->route('master.updates.index')
                    ->with('success', implode(' ', array_values($actions)));
            }

            $check = $updater->checkGitHubUpdates();

            $msgs = [];
            if ($check['web_has_update'] && !empty($check['remote_web'])) {
                $msgs[] = "Update Web v{$check['remote_web']['version']} tersedia.";
            }
            if ($check['desktop_has_update'] && !empty($check['remote_desktop'])) {
                $msgs[] = "Installer Desktop {$check['remote_desktop']['asset_name']} (v{$check['remote_desktop']['version']}) tersedia.";
            }

            $summary = empty($msgs)
                ? 'Pemeriksaan selesai: semua komponen sudah versi terbaru.'
                : 'Ditemukan pembaruan di GitHub: ' . implode(' ', $msgs);

            return redirect()->route('master.updates.index')->with('success', $summary);
        } catch (Throwable $e) {
            return redirect()
                ->route('master.updates.index')
                ->with('error', $e->getMessage());
        }
    }

    public function applyWeb(GitHubUpdateService $updater): RedirectResponse
    {
        try {
            $check = $updater->checkGitHubUpdates();
            if (empty($check['remote_web']) || !$check['web_has_update']) {
                return redirect()
                    ->route('master.updates.index')
                    ->with('error', 'Tidak ada paket pembaruan Web (.zip) yang lebih baru di GitHub.');
            }

            $applied = $updater->applyWebUpdate($check['remote_web']);

            return redirect()
                ->route('master.updates.index')
                ->with('success', "Aplikasi Web berhasil diperbarui ke versi {$applied['version']}.");
        } catch (Throwable $e) {
            return redirect()
                ->route('master.updates.index')
                ->with('error', 'Pembaruan Web gagal: ' . $e->getMessage());
        }
    }

    public function mirrorDesktop(GitHubUpdateService $updater): RedirectResponse
    {
        try {
            $check = $updater->checkGitHubUpdates();
            if (empty($check['remote_desktop'])) {
                return redirect()
                    ->route('master.updates.index')
                    ->with('error', 'Tidak ditemukan aset installer .exe pada GitHub Releases.');
            }

            $mirrored = $updater->mirrorDesktopInstaller($check['remote_desktop']);

            return redirect()
                ->route('master.updates.index')
                ->with('success', "Installer Xojo {$mirrored['filename']} (v{$mirrored['version']}) berhasil diunduh & disimpan lokal di server untuk PC Admin TU.");
        } catch (Throwable $e) {
            return redirect()
                ->route('master.updates.index')
                ->with('error', 'Gagal mengunduh installer Xojo ke server lokal: ' . $e->getMessage());
        }
    }
}
