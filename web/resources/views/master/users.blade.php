@extends('layouts.app')

@section('title', 'Master User & Pejabat')
@section('header', 'Master User & Pejabat Penanda Tangan Laporan')

@section('content')
@php
    $reopenAdd  = $errors->any() && old('_form_mode') === 'add';
    $reopenEdit = $errors->any() && old('_form_mode') === 'edit';
@endphp
<div
    x-data="{
        openAdd: {{ $reopenAdd ? 'true' : 'false' }},
        openEdit: {{ $reopenEdit ? 'true' : 'false' }},
        addForm: {
            username: @js($reopenAdd ? old('username', '') : ''),
            role: @js($reopenAdd ? old('role', 'admin_tu') : 'admin_tu'),
            nama_lengkap: @js($reopenAdd ? old('nama_lengkap', '') : ''),
            jabatan: @js($reopenAdd ? old('jabatan', '') : ''),
            nip_niy: @js($reopenAdd ? old('nip_niy', '') : ''),
            is_default_signatory: {{ $reopenAdd && old('is_default_signatory') ? 'true' : 'false' }},
            is_active: {{ $reopenAdd ? (old('is_active') ? 'true' : 'false') : 'true' }}
        },
        editForm: {
            id: @js($reopenEdit ? old('_edit_id', '') : ''),
            username: @js($reopenEdit ? old('username', '') : ''),
            role: @js($reopenEdit ? old('role', 'admin_tu') : 'admin_tu'),
            nama_lengkap: @js($reopenEdit ? old('nama_lengkap', '') : ''),
            jabatan: @js($reopenEdit ? old('jabatan', '') : ''),
            nip_niy: @js($reopenEdit ? old('nip_niy', '') : ''),
            is_default_signatory: {{ $reopenEdit && old('is_default_signatory') ? 'true' : 'false' }},
            is_active: {{ $reopenEdit ? (old('is_active') ? 'true' : 'false') : 'true' }}
        },
        openAddModal() {
            this.addForm = {
                username: '',
                role: 'admin_tu',
                nama_lengkap: '',
                jabatan: '',
                nip_niy: '',
                is_default_signatory: false,
                is_active: true
            };
            this.openAdd = true;
            this.$nextTick(() => {
                if (this.$refs.addPassword) this.$refs.addPassword.value = '';
                if (this.$refs.addPin) this.$refs.addPin.value = '';
            });
        },
        openEditModal(user) {
            this.editForm = {
                id: user.id,
                username: user.username,
                role: user.role,
                nama_lengkap: user.nama_lengkap,
                jabatan: user.jabatan || '',
                nip_niy: user.nip_niy || '',
                is_default_signatory: Boolean(user.is_default_signatory),
                is_active: Boolean(user.is_active)
            };
            this.openEdit = true;
            this.$nextTick(() => {
                if (this.$refs.editPassword) this.$refs.editPassword.value = '';
                if (this.$refs.editPin) this.$refs.editPin.value = '';
            });
        }
    }"
>
    <div class="flex flex-wrap items-center justify-between gap-3 mb-4">
        <p class="text-sm text-slate-600">
            Kelola akun <strong>Admin TU</strong> (mis. Bu Ida / Bu Nia), <strong>Kepsek</strong>, <strong>Ketua Yayasan</strong>, dan <strong>SuperAdmin</strong>.
            Pejabat bertanda penanda tangan aktif otomatis tampil di laporan PDF &amp; Excel.
        </p>
        <button type="button" @click="openAddModal()" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-sm font-semibold cursor-pointer">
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
                        <td class="px-4 py-3 text-right space-x-3 whitespace-nowrap">
                            @php
                                $userPayload = json_encode([
                                    'id'                   => $u->id,
                                    'username'             => $u->username,
                                    'role'                 => $u->role,
                                    'nama_lengkap'         => $u->nama_lengkap,
                                    'jabatan'              => $u->jabatan,
                                    'nip_niy'              => $u->nip_niy,
                                    'is_default_signatory' => $u->is_default_signatory,
                                    'is_active'            => $u->is_active,
                                ], JSON_UNESCAPED_UNICODE);
                            @endphp
                            <button
                                type="button"
                                data-user="{{ $userPayload }}"
                                @click="openEditModal(JSON.parse($el.dataset.user))"
                                class="text-xs font-semibold text-sky-700 hover:underline cursor-pointer"
                            >
                                Edit
                            </button>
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
            <form method="POST" action="{{ route('master.users.store') }}" autocomplete="off" class="space-y-3.5 text-sm">
                @csrf
                <input type="hidden" name="_form_mode" value="add">
                {{-- Umpan tersembunyi agar browser Password Manager tidak menimpa form Tambah User dengan akun login --}}
                <input type="text" tabindex="-1" aria-hidden="true" autocomplete="username" class="sr-only">
                <input type="password" tabindex="-1" aria-hidden="true" autocomplete="current-password" class="sr-only">

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Username *</label>
                        <input
                            type="text"
                            name="username"
                            x-model="addForm.username"
                            autocomplete="off"
                            readonly
                            @focus="$el.removeAttribute('readonly')"
                            placeholder="Mis. buida / bunia / kepsek"
                            required
                            class="w-full rounded-xl border border-slate-300 px-3 py-2"
                        >
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Role *</label>
                        <select name="role" x-model="addForm.role" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            @foreach($roleLabels as $val => $label)
                                <option value="{{ $val }}">{{ $label }}</option>
                            @endforeach
                        </select>
                    </div>
                </div>

                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Nama Lengkap (termasuk gelar bila perlu) *</label>
                    <input type="text" name="nama_lengkap" x-model="addForm.nama_lengkap" autocomplete="off" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Jabatan Cetak</label>
                        <input type="text" name="jabatan" x-model="addForm.jabatan" placeholder="Mis. Kepala Sekolah / Admin TU" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">NIP / NIY</label>
                        <input type="text" name="nip_niy" x-model="addForm.nip_niy" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Kata Sandi *</label>
                        <input
                            type="password"
                            name="password"
                            x-ref="addPassword"
                            autocomplete="new-password"
                            readonly
                            @focus="$el.removeAttribute('readonly')"
                            required
                            minlength="6"
                            placeholder="Minimal 6 karakter"
                            class="w-full rounded-xl border border-slate-300 px-3 py-2"
                        >
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">PIN Ganti Petugas Cepat (4–8 digit)</label>
                        <input
                            type="password"
                            name="pin"
                            x-ref="addPin"
                            autocomplete="new-password"
                            readonly
                            @focus="$el.removeAttribute('readonly')"
                            inputmode="numeric"
                            placeholder="Opsional"
                            class="w-full rounded-xl border border-slate-300 px-3 py-2"
                        >
                    </div>
                </div>

                <div class="flex flex-wrap gap-4 pt-1">
                    <label class="inline-flex items-center gap-2 text-xs text-slate-700">
                        <input type="checkbox" name="is_default_signatory" value="1" x-model="addForm.is_default_signatory" class="rounded border-slate-300 text-emerald-600">
                        <span>Jadikan Penanda Tangan Utama Laporan</span>
                    </label>
                    <label class="inline-flex items-center gap-2 text-xs text-slate-700">
                        <input type="checkbox" name="is_active" value="1" x-model="addForm.is_active" class="rounded border-slate-300 text-emerald-600">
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

    {{-- Modal Edit User --}}
    <div x-show="openEdit" x-cloak class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50">
        <div @click.away="openEdit = false" class="bg-white rounded-2xl shadow-xl max-w-lg w-full p-6">
            <div class="flex items-center justify-between mb-4">
                <h2 class="text-base font-bold text-slate-900">Ubah Data User / Pejabat</h2>
                <button type="button" @click="openEdit = false" class="text-slate-400 hover:text-slate-700 cursor-pointer">✕</button>
            </div>
            <form method="POST" :action="'{{ url('/master/users') }}/' + editForm.id" autocomplete="off" class="space-y-3.5 text-sm">
                @csrf
                @method('PUT')
                <input type="hidden" name="_form_mode" value="edit">
                <input type="hidden" name="_edit_id" :value="editForm.id">

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Username *</label>
                        <input type="text" name="username" x-model="editForm.username" autocomplete="off" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Role *</label>
                        <select name="role" x-model="editForm.role" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            @foreach($roleLabels as $val => $label)
                                <option value="{{ $val }}">{{ $label }}</option>
                            @endforeach
                        </select>
                    </div>
                </div>

                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Nama Lengkap *</label>
                    <input type="text" name="nama_lengkap" x-model="editForm.nama_lengkap" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Jabatan Cetak</label>
                        <input type="text" name="jabatan" x-model="editForm.jabatan" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">NIP / NIY</label>
                        <input type="text" name="nip_niy" x-model="editForm.nip_niy" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Kata Sandi Baru (kosongkan jika tetap)</label>
                        <input
                            type="password"
                            name="password"
                            x-ref="editPassword"
                            autocomplete="new-password"
                            readonly
                            @focus="$el.removeAttribute('readonly')"
                            minlength="6"
                            placeholder="Isi hanya jika ingin ganti"
                            class="w-full rounded-xl border border-slate-300 px-3 py-2"
                        >
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">PIN Baru (kosongkan jika tetap)</label>
                        <input
                            type="password"
                            name="pin"
                            x-ref="editPin"
                            autocomplete="new-password"
                            readonly
                            @focus="$el.removeAttribute('readonly')"
                            inputmode="numeric"
                            placeholder="4–8 digit"
                            class="w-full rounded-xl border border-slate-300 px-3 py-2"
                        >
                    </div>
                </div>

                <div class="flex flex-wrap gap-4 pt-1">
                    <label class="inline-flex items-center gap-2 text-xs text-slate-700">
                        <input type="checkbox" name="is_default_signatory" value="1" x-model="editForm.is_default_signatory" class="rounded border-slate-300 text-emerald-600">
                        <span>Jadikan Penanda Tangan Utama Laporan</span>
                    </label>
                    <label class="inline-flex items-center gap-2 text-xs text-slate-700">
                        <input type="checkbox" name="is_active" value="1" x-model="editForm.is_active" class="rounded border-slate-300 text-emerald-600">
                        <span>Akun Aktif</span>
                    </label>
                </div>

                <div class="flex justify-end gap-2 pt-3 border-t border-slate-100">
                    <button type="button" @click="openEdit = false" class="px-4 py-2 rounded-xl border border-slate-300 text-slate-700 text-xs font-semibold cursor-pointer">Batal</button>
                    <button type="submit" class="px-4 py-2 rounded-xl bg-sky-700 hover:bg-sky-800 text-white text-xs font-semibold cursor-pointer">Simpan Perubahan</button>
                </div>
            </form>
        </div>
    </div>
</div>
@endsection
