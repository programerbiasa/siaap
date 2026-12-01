<?php

namespace App\Http\Controllers;

use App\Models\User;
use App\Services\AuditService;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Hash;
use Illuminate\Validation\Rule;
use Illuminate\View\View;

class UserController extends Controller
{
    public function index(): View
    {
        $users = User::query()
            ->orderByRaw("FIELD(role, 'superadmin', 'ketua_yayasan', 'kepsek', 'admin_tu')")
            ->orderBy('nama_lengkap')
            ->get();

        return view('master.users', [
            'users'      => $users,
            'roleLabels' => User::ROLE_LABELS,
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $validated = $request->validate([
            'username'             => ['required', 'string', 'max:50', 'alpha_dash', Rule::unique('users', 'username')],
            'password'             => ['required', 'string', 'min:6'],
            'pin'                  => ['nullable', 'digits_between:4,8'],
            'nama_lengkap'         => ['required', 'string', 'max:120'],
            'nip_niy'              => ['nullable', 'string', 'max:50'],
            'jabatan'              => ['nullable', 'string', 'max:100'],
            'role'                 => ['required', Rule::in(array_keys(User::ROLE_LABELS))],
            'is_default_signatory' => ['nullable', 'boolean'],
            'is_active'            => ['nullable', 'boolean'],
        ], [
            'username.unique'     => 'Username sudah digunakan oleh akun lain. Gunakan username yang berbeda.',
            'username.alpha_dash' => 'Username hanya boleh berisi huruf, angka, tanda hubung (-), atau garis bawah (_).',
            'password.min'        => 'Kata sandi minimal 6 karakter.',
            'pin.digits_between'  => 'PIN Quick-Switch harus berupa 4 sampai 8 digit angka.',
        ]);

        $isSignatory = $request->boolean('is_default_signatory');

        // Jika ditandai sebagai penanda tangan utama untuk role Kepsek / Ketua Yayasan, reset yang lama di role yang sama
        if ($isSignatory && in_array($validated['role'], ['kepsek', 'ketua_yayasan'], true)) {
            User::query()->where('role', $validated['role'])->update(['is_default_signatory' => false]);
        }

        $user = User::query()->create([
            'username'             => strtolower(trim($validated['username'])),
            'password'             => $validated['password'],
            'pin_hash'             => !empty($validated['pin']) ? Hash::make($validated['pin']) : null,
            'nama_lengkap'         => trim($validated['nama_lengkap']),
            'nip_niy'              => $validated['nip_niy'] ?? null,
            'jabatan'              => $validated['jabatan'] ?? null,
            'role'                 => $validated['role'],
            'is_default_signatory' => $isSignatory,
            'is_active'            => $request->boolean('is_active', true),
        ]);

        AuditService::record(
            aksi: 'CREATE_USER',
            entityType: 'users',
            entityUuid: $user->uuid,
            after: $user->toArray(),
            keterangan: "Menambah pengguna {$user->username} ({$user->roleLabel()})"
        );

        return redirect()->route('master.users.index')->with('success', "Pengguna {$user->nama_lengkap} berhasil ditambahkan.");
    }

    public function update(Request $request, User $user): RedirectResponse
    {
        $validated = $request->validate([
            'username'             => ['required', 'string', 'max:50', 'alpha_dash', Rule::unique('users', 'username')->ignore($user->id)],
            'password'             => ['nullable', 'string', 'min:6'],
            'pin'                  => ['nullable', 'digits_between:4,8'],
            'nama_lengkap'         => ['required', 'string', 'max:120'],
            'nip_niy'              => ['nullable', 'string', 'max:50'],
            'jabatan'              => ['nullable', 'string', 'max:100'],
            'role'                 => ['required', Rule::in(array_keys(User::ROLE_LABELS))],
            'is_default_signatory' => ['nullable', 'boolean'],
            'is_active'            => ['nullable', 'boolean'],
        ], [
            'username.unique'     => 'Username sudah digunakan oleh akun lain.',
            'username.alpha_dash' => 'Username hanya boleh berisi huruf, angka, tanda hubung (-), atau garis bawah (_).',
            'password.min'        => 'Kata sandi minimal 6 karakter.',
            'pin.digits_between'  => 'PIN Quick-Switch harus berupa 4 sampai 8 digit angka.',
        ]);

        $before = $user->toArray();
        $isSignatory = $request->boolean('is_default_signatory');

        if ($isSignatory && in_array($validated['role'], ['kepsek', 'ketua_yayasan'], true)) {
            User::query()
                ->where('role', $validated['role'])
                ->where('id', '!=', $user->id)
                ->update(['is_default_signatory' => false]);
        }

        $payload = [
            'username'             => strtolower(trim($validated['username'])),
            'nama_lengkap'         => trim($validated['nama_lengkap']),
            'nip_niy'              => $validated['nip_niy'] ?? null,
            'jabatan'              => $validated['jabatan'] ?? null,
            'role'                 => $validated['role'],
            'is_default_signatory' => $isSignatory,
            'is_active'            => $request->boolean('is_active'),
        ];

        if (!empty($validated['password'])) {
            $payload['password'] = $validated['password'];
        }
        if (!empty($validated['pin'])) {
            $payload['pin_hash'] = Hash::make($validated['pin']);
        }

        $user->update($payload);

        AuditService::record(
            aksi: 'UPDATE_USER',
            entityType: 'users',
            entityUuid: $user->uuid,
            before: $before,
            after: $user->fresh()->toArray(),
            keterangan: "Memperbarui pengguna {$user->username}"
        );

        return redirect()->route('master.users.index')->with('success', "Data pengguna {$user->nama_lengkap} berhasil diperbarui.");
    }

    public function destroy(Request $request, User $user): RedirectResponse
    {
        if ($request->user()->id === $user->id) {
            return redirect()->route('master.users.index')->with('error', 'Anda tidak dapat menghapus akun sendiri.');
        }

        $before = $user->toArray();
        $user->update(['is_active' => false]);
        $user->delete();

        AuditService::record(
            aksi: 'ARCHIVE_USER',
            entityType: 'users',
            entityUuid: $user->uuid,
            before: $before,
            keterangan: "Mengarsipkan pengguna {$user->username}"
        );

        return redirect()->route('master.users.index')->with('success', "Pengguna {$user->nama_lengkap} telah diarsipkan.");
    }
}
