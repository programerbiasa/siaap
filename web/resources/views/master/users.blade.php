@extends('layouts.app')

@section('title', 'Master User & Pejabat')
@section('header', 'Master User & Pejabat Penanda Tangan Laporan')

@section('content')
<div x-data="{ openAdd: false }">
    <div class="flex flex-wrap items-center justify-between gap-3 mb-4">
        <p class="text-sm text-slate-600">
            Kelola akun <strong>Admin TU</strong> (mis. Bu Ida / Bu Nia), <strong>Kepsek</strong>, <strong>Ketua Yayasan</strong>, dan <strong>SuperAdmin</strong>.
            Pejabat bertanda penanda tangan aktif otomatis tampil di laporan PDF &amp; Excel.
        </p>
        <button type="button" @click="openAdd = true" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-sm font-semibold cursor-pointer">
            + Tambah User
        </button>
    </div>

    <div class="bg-white rounded-2xl border border-slate-200 shadow-xs overflow-x-auto">
        <table class="min-w-full text-sm">
            <thead class="bg-slate-50 border-b border-slate-200 text-slate-600 text-left">
                <tr>
                    <th class="px-4 py-3 font-semibold">Nama Lengkap &amp; Jabatan</th>
                    <th class="px-4 py-3 font-semibold">Username</th>
                    <th class="px-4 py-3 font-semibold">Role</th>
                    <th class="px-4 py-3 font-semibold">Penanda Tangan</th>
                    <th class="px-4 py-3 font-semibold">Status</th>
                    <th class="px-4 py-3 font-semibold text-right">Aksi</th>
                </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
                @foreach($users as $u)
                    <tr class="hover:bg-slate-50">
                        <td class="px-4 py-3">
                            <div class="font-semibold text-slate-900">{{ $u->nama_lengkap }}</div>
                            <div class="text-xs text-slate-500">{{ $u->jabatan ?: '-' }} {{ $u->nip_niy ? '· ' . $u->nip_niy : '' }}</div>
                        </td>
                        <td class="px-4 py-3 font-mono text-xs">{{ $u->username }}</td>
                        <td class="px-4 py-3">
                            <span class="px-2.5 py-0.5 rounded-full text-xs font-semibold bg-slate-100 text-slate-700">
                                {{ $u->roleLabel() }}
                            </span>
                        </td>
                        <td class="px-4 py-3">
                            @if($u->is_default_signatory)
                                <span class="px-2 py-0.5 rounded-full text-xs font-semibold bg-emerald-100 text-emerald-800">Aktif TTD</span>
                            @else
                                <span class="text-xs text-slate-400">-</span>
                            @endif
                        </td>
                        <td class="px-4 py-3">
                            <span class="px-2 py-0.5 rounded-full text-xs font-semibold {{ $u->is_active ? 'bg-emerald-50 text-emerald-700' : 'bg-rose-50 text-rose-700' }}">
                                {{ $u->is_active ? 'Aktif' : 'Nonaktif' }}
                            </span>
                        </td>
                        <td class="px-4 py-3 text-right">
                            @if(auth()->id() !== $u->id)
                                <form method="POST" action="{{ route('master.users.destroy', $u) }}" class="inline" onsubmit="return confirm('Arsipkan user {{ $u->nama_lengkap }}?')">
                                    @csrf
                                    @method('DELETE')
                                    <button type="submit" class="text-xs font-semibold text-rose-600 hover:underline cursor-pointer">Arsipkan</button>
                                </form>
                            @else
                                <span class="text-xs text-slate-400">Akun aktif</span>
                            @endif
                        </td>
                    </tr>
                @endforeach
            </tbody>
        </table>
    </div>

    {{-- Modal Tambah User --}}
    <div x-show="openAdd" x-cloak class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50">
        <div @click.away="openAdd = false" class="bg-white rounded-2xl shadow-xl max-w-lg w-full p-6">
            <div class="flex items-center justify-between mb-4">
                <h2 class="text-base font-bold text-slate-900">Tambah User / Pejabat Baru</h2>
                <button type="button" @click="openAdd = false" class="text-slate-400 hover:text-slate-700 cursor-pointer">✕</button>
            </div>
            <form method="POST" action="{{ route('master.users.store') }}" class="space-y-3.5 text-sm">
                @csrf
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Username *</label>
                        <input type="text" name="username" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Role *</label>
                        <select name="role" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            @foreach($roleLabels as $val => $label)
                                <option value="{{ $val }}">{{ $label }}</option>
                            @endforeach
                        </select>
                    </div>
                </div>

                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Nama Lengkap (termasuk gelar bila perlu) *</label>
                    <input type="text" name="nama_lengkap" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Jabatan Cetak</label>
                        <input type="text" name="jabatan" placeholder="Mis. Kepala Sekolah / Admin TU" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">NIP / NIY</label>
                        <input type="text" name="nip_niy" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Kata Sandi *</label>
                        <input type="password" name="password" required minlength="6" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">PIN Quick-Switch Xojo (4–8 digit)</label>
                        <input type="password" name="pin" inputmode="numeric" placeholder="Opsional" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>

                <div class="flex flex-wrap gap-4 pt-1">
                    <label class="inline-flex items-center gap-2 text-xs text-slate-700">
                        <input type="checkbox" name="is_default_signatory" value="1" class="rounded border-slate-300 text-emerald-600">
                        <span>Jadikan Penanda Tangan Utama Laporan</span>
                    </label>
                    <label class="inline-flex items-center gap-2 text-xs text-slate-700">
                        <input type="checkbox" name="is_active" value="1" checked class="rounded border-slate-300 text-emerald-600">
                        <span>Akun Aktif</span>
                    </label>
                </div>

                <div class="flex justify-end gap-2 pt-3 border-t border-slate-100">
                    <button type="button" @click="openAdd = false" class="px-4 py-2 rounded-xl border border-slate-300 text-slate-700 text-xs font-semibold cursor-pointer">Batal</button>
                    <button type="submit" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold cursor-pointer">Simpan User</button>
                </div>
            </form>
        </div>
    </div>
</div>
@endsection
