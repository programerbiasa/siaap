<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Services\BrandingService;
use App\Services\GitHubUpdateService;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Throwable;

class ServerStatusController extends Controller
{
    public function show(
        Request $request,
        BrandingService $brandingService,
        GitHubUpdateService $updateService
    ): JsonResponse {
        $dbOnline = false;
        $dbError = null;

        try {
            DB::select('SELECT 1');
            $dbOnline = true;
        } catch (Throwable $e) {
            $dbError = $e->getMessage();
        }

        $load = null;
        if (function_exists('sys_getloadavg')) {
            $la = @sys_getloadavg();
            if (is_array($la) && isset($la[0])) {
                $load = round((float) $la[0], 2);
            }
        }

        $branding       = $brandingService->get();
        $webVersion     = $updateService->getInstalledWebVersion();
        $desktopLocal   = $updateService->getLocalDesktopManifest();

        return response()->json([
            'status'         => $dbOnline ? 'success' : 'degraded',
            'app'            => $branding['short_name'],
            'app_full_name'  => $branding['full_name'],
            'instansi'       => $branding['instansi'],
            'web_version'    => $webVersion['version'],
            'branding'       => $branding,
            'desktop_update' => [
                'available'    => $desktopLocal['available'],
                'version'      => $desktopLocal['version'],
                'filename'     => $desktopLocal['filename'],
                'size_bytes'   => $desktopLocal['size_bytes'],
                'sha256'       => $desktopLocal['sha256'],
                'download_url' => $desktopLocal['available'] ? url('/api/v1/desktop/download') : null,
            ],
            'timestamp'      => time(),
            'server_time'    => now()->format('Y-m-d H:i:s'),
            'web_host'       => $request->getHttpHost(),
            'base_url'       => $request->getSchemeAndHttpHost() . $request->getBasePath(),
            'db'             => [
                'online' => $dbOnline,
                'driver' => config('database.default'),
                'name'   => config('database.connections.' . config('database.default') . '.database'),
                'error'  => $dbError,
            ],
            'system_load'    => $load,
        ]);
    }
}
