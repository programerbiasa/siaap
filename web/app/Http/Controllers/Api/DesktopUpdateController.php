<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Services\GitHubUpdateService;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\File;
use Symfony\Component\HttpFoundation\BinaryFileResponse;

class DesktopUpdateController extends Controller
{
    /**
     * Endpoint 100% lokal (offline-LAN) untuk Xojo Desktop.
     * Xojo Desktop DILARANG mengakses GitHub/internet langsung; ia hanya membaca
     * installer .exe yang sudah diunduh Web Admin ke server Raspberry Pi.
     */
    public function latest(Request $request, GitHubUpdateService $updater): JsonResponse
    {
        $currentVersion = trim((string) $request->query('current_version', ''));
        $manifest = $updater->getLocalDesktopManifest();

        if (!$manifest['available']) {
            return response()->json([
                'status'          => 'success',
                'available'       => false,
                'update_required' => false,
                'offline_mirror'  => true,
                'message'         => 'Belum ada installer Xojo (.exe) yang tersimpan di server lokal.',
            ]);
        }

        $updateRequired = $currentVersion !== ''
            ? version_compare((string) $manifest['version'], $currentVersion, '>')
            : true;

        return response()->json([
            'status'          => 'success',
            'available'       => true,
            'update_required' => $updateRequired,
            'offline_mirror'  => true,
            'version'         => $manifest['version'],
            'tag'             => $manifest['tag'],
            'filename'        => $manifest['filename'],
            'size_bytes'      => $manifest['size_bytes'],
            'sha256'          => $manifest['sha256'],
            'downloaded_at'   => $manifest['downloaded_at'],
            'release_notes'   => $manifest['release_notes'],
            'download_url'    => url('/api/v1/desktop/download'),
        ]);
    }

    public function download(GitHubUpdateService $updater): BinaryFileResponse|JsonResponse
    {
        $manifest = $updater->getLocalDesktopManifest();

        if (!$manifest['available'] || empty($manifest['file_path']) || !File::isFile($manifest['file_path'])) {
            return response()->json([
                'status'  => 'error',
                'message' => 'File installer Xojo belum tersedia di server lokal. Unduh terlebih dahulu melalui Web Admin.',
            ], 404);
        }

        return response()->download(
            $manifest['file_path'],
            (string) $manifest['filename'],
            [
                'Content-Type'        => 'application/vnd.microsoft.portable-executable',
                'X-SIAAP-Version'     => (string) $manifest['version'],
                'X-SIAAP-File-SHA256' => (string) $manifest['sha256'],
            ]
        );
    }
}
