@extends('layouts.app')

@section('title', 'Master Jenis Transaksi')
@section('header', 'Master Jenis Transaksi Dinamis (Zero Hardcode)')

@section('content')
<div x-data="{ openAdd: false }">
    <div class="flex flex-wrap items-center justify-between gap-3 mb-4">
        <p class="text-sm text-slate-600">
            Seluruh jenis pemasukan siswa (SPP, PPDB, Infaq Pembangunan, Kegiatan, Ekskul), pemasukan umum, pengeluaran, maupun mutasi dikelola 100% dinamis di sini.
        </p>
        <button type="button" @click="openAdd = true" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-sm font-semibold cursor-pointer">
            + Tambah Jenis Transaksi
        </button>
    </div>

    <div class="bg-white rounded-2xl border border-slate-200 shadow-xs overflow-x-auto">
        <table class="min-w-full text-sm">
            <thead class="bg-slate-50 border-b border-slate-200 text-slate-600 text-left">
                <tr>
                    <th class="px-4 py-3 font-semibold">Kode</th>
                    <th class="px-4 py-3 font-semibold">Nama Jenis Transaksi</th>
                    <th class="px-4 py-3 font-semibold">Kategori Arah</th>
                    <th class="px-4 py-3 font-semibold">Sifat &amp; Trigger</th>
                    <th class="px-4 py-3 font-semibold text-right">Nominal Default</th>
                    <th class="px-4 py-3 font-semibold text-right">Aksi</th>
                </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
                @forelse($items as $item)
                    <tr class="hover:bg-slate-50">
                        <td class="px-4 py-3 font-mono text-xs font-semibold">{{ $item->kode }}</td>
                        <td class="px-4 py-3 font-semibold text-slate-900">{{ $item->nama }}</td>
                        <td class="px-4 py-3">
                            <span class="px-2.5 py-0.5 rounded-full text-xs font-semibold bg-emerald-50 text-emerald-700">
                                {{ $arahOptions[$item->arah] ?? $item->arah }}
                            </span>
                        </td>
                        <td class="px-4 py-3 text-xs text-slate-600">
                            {{ $sifatOptions[$item->sifat_penagihan] ?? $item->sifat_penagihan }}
                            · {{ $triggerOptions[$item->trigger_otomatis] ?? $item->trigger_otomatis }}
                        </td>
                        <td class="px-4 py-3 text-right font-semibold">@rupiah($item->nominal_default)</td>
                        <td class="px-4 py-3 text-right">
                            <form method="POST" action="{{ route('master.jenis-transaksi.destroy', $item->id) }}" class="inline" onsubmit="return confirm('Arsipkan jenis transaksi {{ $item->nama }}?')">
                                @csrf
                                @method('DELETE')
                                <button type="submit" class="text-xs font-semibold text-rose-600 hover:underline cursor-pointer">Arsipkan</button>
                            </form>
                        </td>
                    </tr>
                @empty
                    <tr>
                        <td colspan="6" class="px-4 py-8 text-center text-slate-500">
                            Belum ada jenis transaksi. Klik <strong>+ Tambah Jenis Transaksi</strong> untuk menambahkan.
                        </td>
                    </tr>
                @endforelse
            </tbody>
        </table>
    </div>

    <div x-show="openAdd" x-cloak class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50">
        <div @click.away="openAdd = false" class="bg-white rounded-2xl shadow-xl max-w-lg w-full p-6">
            <div class="flex items-center justify-between mb-4">
                <h2 class="text-base font-bold text-slate-900">Tambah Jenis Transaksi Baru</h2>
                <button type="button" @click="openAdd = false" class="text-slate-400 hover:text-slate-700 cursor-pointer">✕</button>
            </div>
            <form method="POST" action="{{ route('master.jenis-transaksi.store') }}" class="space-y-3.5 text-sm">
                @csrf
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Kode *</label>
                        <input type="text" name="kode" required placeholder="Mis. SPP-BULANAN" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Kategori Arah *</label>
                        <select name="arah" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            @foreach($arahOptions as $val => $label)
                                <option value="{{ $val }}">{{ $label }}</option>
                            @endforeach
                        </select>
                    </div>
                </div>
                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Nama Jenis Transaksi *</label>
                    <input type="text" name="nama" required placeholder="Mis. Infaq Bulanan (SPP)" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Sifat Penagihan *</label>
                        <select name="sifat_penagihan" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            @foreach($sifatOptions as $val => $label)
                                <option value="{{ $val }}">{{ $label }}</option>
                            @endforeach
                        </select>
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Trigger Otomatis *</label>
                        <select name="trigger_otomatis" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                            @foreach($triggerOptions as $val => $label)
                                <option value="{{ $val }}">{{ $label }}</option>
                            @endforeach
                        </select>
                    </div>
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Nominal Default (Rp) *</label>
                        <input type="number" name="nominal_default" min="0" step="1" value="0" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Maks. Termin</label>
                        <input type="number" name="max_termin_angsuran" min="1" max="24" value="1" required class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-xs font-medium text-slate-700 mb-1">Jatuh Tempo (Tgl)</label>
                        <input type="number" name="jatuh_tempo_hari" min="1" max="31" placeholder="Mis. 10" class="w-full rounded-xl border border-slate-300 px-3 py-2">
                    </div>
                </div>
                <div class="flex justify-end gap-2 pt-3 border-t border-slate-100">
                    <button type="button" @click="openAdd = false" class="px-4 py-2 rounded-xl border border-slate-300 text-slate-700 text-xs font-semibold cursor-pointer">Batal</button>
                    <button type="submit" class="px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold cursor-pointer">Simpan Jenis</button>
                </div>
            </form>
        </div>
    </div>
</div>
@endsection
