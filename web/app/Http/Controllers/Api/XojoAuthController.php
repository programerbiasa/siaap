<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\User;
use App\Services\AuditService;
use App\Services\BrandingService;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Str;

class XojoAuthController extends Controller
{
    public function login(Request $request, BrandingService $brandingService): JsonResponse
    {
        $validated = $request->validate([
            'username'    => ['required', 'string', 'max:50'],
            'password'    => ['required', 'string'],
            'device_name' => ['nullable', 'string', 'max:150'],
        ]);

        $user = User::query()
            ->where('username', strtolower(trim($validated['username'])))
            ->where('is_active', true)
            ->first();

        if (!$user || !Hash::check($validated['password'], $user->password)) {
            return response()->json([
                'status'  => 'error',
                'message' => 'Username atau kata sandi salah.',
            ], 401);
        }

        return $this->issueTokenResponse($user, $validated['device_name'] ?? 'Xojo-Desktop', 'XOJO_LOGIN', $brandingService);
    }

    public function quickSwitch(Request $request, BrandingService $brandingService): JsonResponse
    {
        $validated = $request->validate([
            'username'    => ['required', 'string', 'max:50'],
            'pin'         => ['required', 'string', 'max:16'],
            'device_name' => ['nullable', 'string', 'max:150'],
        ]);

        $user = User::query()
            ->where('username', strtolower(trim($validated['username'])))
            ->where('is_active', true)
            ->first();

        if (!$user || empty($user->pin_hash) || !Hash::check($validated['pin'], $user->pin_hash)) {
            return response()->json([
                'status'  => 'error',
                'message' => 'PIN petugas tidak valid atau belum diatur.',
            ], 401);
        }

        return $this->issueTokenResponse($user, $validated['device_name'] ?? 'Xojo-Desktop', 'XOJO_QUICK_SWITCH', $brandingService);
    }

    private function issueTokenResponse(
        User $user,
        string $deviceName,
        string $auditAction,
        BrandingService $brandingService
    ): JsonResponse {
        $plainToken = Str::random(64);

        $user->forceFill([
            'active_session_token' => hash('sha256', $plainToken),
            'active_device_name'   => $deviceName,
            'last_active_at'       => now(),
        ])->save();

        AuditService::record(
            aksi: $auditAction,
            entityType: 'users',
            entityUuid: $user->uuid,
            keterangan: "Sesi Xojo aktif di perangkat {$deviceName}",
            channel: 'XOJO',
            deviceCode: $deviceName,
            userId: $user->id,
            operatorName: $user->nama_lengkap
        );

        return response()->json([
            'status'   => 'success',
            'token'    => $plainToken,
            'user'     => [
                'id'           => $user->id,
                'uuid'         => $user->uuid,
                'username'     => $user->username,
                'nama_lengkap' => $user->nama_lengkap,
                'jabatan'      => $user->jabatan,
                'role'         => $user->role,
                'role_label'   => $user->roleLabel(),
            ],
            'branding' => $brandingService->get(),
        ]);
    }
}
