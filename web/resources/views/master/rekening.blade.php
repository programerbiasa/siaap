@extends('layouts.app')

@section('title', 'Rekening Kas & Bank')
@section('header', 'Master Rekening Kas & Bank')

@section('content')
<div x-data="{ openAdd: false }">
    <div class="flex flex-wrap items-center justify-between gap-3 mb-4">
        <p class="text-sm text-slate-600">
            Kelola akun kas tunai (Brankas, Kas Bendahara) dan rekening bank (BSI, BPD, Paykaltimtara, dll.) secara dinamis.
        </p>
        <button type="button" @click="openAdd = true" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-sm font-semibold cursor-pointer">
            + Tambah Rekening
        </button>
    </div>

    <div class="bg-white rounded-2xl border border-slate-200 shadow-xs overflow-x-auto">
        <table class="min-w-full text-sm">
            <thead class="bg-slate-50 border-b border-slate-200 text-slate-600 text-left">
                <tr>
                    <th class="px-4 py-3 font-semibold">Kode</th>
                    <th class="px-4 py-3 font-semibold">Nama Akun</th>
                    <th class="px-4 py-3 font-semibold">Jenis</th>
                    <th class="px-4 py-3 font-semibold">Bank / No. Rekening</th>
                    <th class="px-4 py-3 font-semibold text-right">Saldo Awal</th>
                    <th class="px-4 py-3 font-semibold text-right">Aksi</th>
                </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
                @forelse($rekenings as $r)
                    <tr class="hover:bg-slate-50">
                        <td class="px-4 py-3 font-mono text-xs font-semibold">{{ $r->kode }}</td>
                        <td class="px-4 py-3 font-semibold text-slate-900">{{ $r->nama_akun }}</td>
                        <td class="px-4 py-3">
                            <span class="px-2.5 py-0.5 rounded-full text-xs font-semibold bg-sky-50 text-sky-700">{{ $r->jenis }}</span>
                        </td>
                        <td class="px-4 py-3 text-xs text-slate-600">
                            {{ $r->nama_bank ?: '-' }} {{ $r->nomor_rekening ? '· ' . $r->nomor_rekening : '' }}
                        </td>
                        <td class="px-4 py-3 text-right font-semibold">@rupiah($r->saldo_awal)</td>
                        <td class="px-4 py-3 text-right">
                            <form method="POST" action="{{ route('master.rekening.destroy', $r->id) }}" class="inline" onsubmit="return confirm('Arsipkan rekening {{ $r->nama_akun }}?')">
                                @csrf
                                @method('DELETE')
                                <button type="submit" class="text-xs font-semibold text-rose-600 hover:underline cursor-pointer">Arsipkan</button>
                            </form>
                        </td>
                    </tr>
                @empty
                    <tr>
                        <td colspan="6" class="px-4 py-8 text-center text-slate-500">
                            Belum ada rekening kas/bank. Klik <strong>+ Tambah Rekening</strong> untuk menambahkan.
                        </td>
                    </tr>
                @endforelse
            </tbody>
        </table>
    </div>

    <div x-show="openAdd" x-cloak class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50">
        <div @click.away="openAdd = false" class="bg-white rounded-2xl shadow-xl max-w-lg w-full p-6">
            <div class="flex items-center justify-between mb-4">
                <h2 class="text-base font-bold text-slate-900">Tambah Rekening Kas / Bank</h2>
                <button type="button" @click="openAdd = false" class="text-slate-400 hover:text-slate-700 cursor-pointer">✕</button>
            </div>
            <form method="POST" action="{{ route('master.rekening.store') }}" class="space-y-3.5 text-sm">
                @csrf
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Kode *</label>
                        <input type="text" name="kode" required placeholder="Mis. KAS-BRANKAS" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Jenis *</label>
                        <select name="jenis" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            <option value="TUNAI">TUNAI</option>
                            <option value="BANK">BANK</option>
                            <option value="DOMPET_DIGITAL">DOMPET_DIGITAL</option>
                        </select>
                    </div>
                </div>
                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Nama Akun *</label>
                    <input type="text" name="nama_akun" required placeholder="Mis. Brankas Tunai Sekolah" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Nama Bank</label>
                        <input type="text" name="nama_bank" placeholder="Mis. BSI / BPD" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Nomor Rekening</label>
                        <input type="text" name="nomor_rekening" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Atas Nama</label>
                        <input type="text" name="atas_nama" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Saldo Awal (Rp) *</label>
                        <input type="number" name="saldo_awal" min="0" step="1" value="0" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>
                <div class="flex justify-end gap-2 pt-3 border-t border-slate-100">
                    <button type="button" @click="openAdd = false" class="px-4 py-2 rounded-xl border border-slate-300 text-slate-700 text-xs font-semibold cursor-pointer">Batal</button>
                    <button type="submit" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold cursor-pointer">Simpan Rekening</button>
                </div>
            </form>
        </div>
    </div>
</div>
@endsection
