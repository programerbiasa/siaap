@extends('layouts.app')

@section('title', 'Identitas & Logo Dinamis')
@section('header', 'Master Identitas Aplikasi, Lembaga, & Logo')

@section('content')
<div class="bg-white rounded-2xl border border-slate-200 shadow-xs p-6 max-w-3xl">
    <form method="POST" action="{{ route('master.branding.update') }}" enctype="multipart/form-data" class="space-y-5">
        @csrf

        <div class="flex flex-col sm:flex-row items-start sm:items-center gap-4 pb-5 border-b border-slate-200">
            @if(!empty($brandingData['logo_url']))
                <img src="{{ $brandingData['logo_url'] }}" alt="Logo Saat Ini" class="h-20 w-20 rounded-2xl object-contain border border-slate-200 bg-slate-50 p-2">
            @else
                <div class="h-20 w-20 rounded-2xl bg-emerald-600 text-white flex items-center justify-center text-2xl font-bold">
                    {{ strtoupper(substr($brandingData['short_name'], 0, 2)) }}
                </div>
            @endif
            <div class="flex-1">
                <label class="block text-sm font-semibold text-slate-800 mb-1">Unggah Logo Aplikasi &amp; Kop Laporan</label>
                <input type="file" name="logo" accept=".png,.jpg,.jpeg,.webp,.ico,.gif" class="block w-full text-xs text-slate-600 file:mr-3 file:py-2 file:px-3 file:rounded-lg file:border-0 file:bg-emerald-50 file:text-emerald-700 file:font-semibold hover:file:bg-emerald-100">
                <p class="text-xs text-slate-500 mt-1">Format PNG/JPG/WEBP/ICO/GIF maksimal 2 MB. Versi cache saat ini: v{{ $brandingData['logo_version'] }} (otomatis diperbarui di seluruh perangkat).</p>
            </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
                <label class="block text-sm font-medium text-slate-700 mb-1">Singkatan / Nama Pendek Aplikasi</label>
                <input type="text" name="singkatan_aplikasi" value="{{ old('singkatan_aplikasi', $brandingData['short_name']) }}" required class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
            </div>
            <div>
                <label class="block text-sm font-medium text-slate-700 mb-1">Nama Sekolah / Instansi</label>
                <input type="text" name="nama_instansi" value="{{ old('nama_instansi', $brandingData['instansi']) }}" required class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
            </div>
        </div>

        <div>
            <label class="block text-sm font-medium text-slate-700 mb-1">Nama Lengkap Aplikasi</label>
            <input type="text" name="nama_aplikasi" value="{{ old('nama_aplikasi', $brandingData['full_name']) }}" required class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
                <label class="block text-sm font-medium text-slate-700 mb-1">Nama Yayasan Pengelola</label>
                <input type="text" name="nama_yayasan" value="{{ old('nama_yayasan', $brandingData['yayasan']) }}" class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
            </div>
            <div>
                <label class="block text-sm font-medium text-slate-700 mb-1">Kota Cetak Tanda Tangan Laporan</label>
                <input type="text" name="kota_cetak" value="{{ old('kota_cetak', $brandingData['kota_cetak']) }}" class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
            </div>
        </div>

        <div>
            <label class="block text-sm font-medium text-slate-700 mb-1">Alamat Resmi Lembaga (Kop Laporan &amp; Struk)</label>
            <textarea name="alamat_instansi" rows="2" class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">{{ old('alamat_instansi', $brandingData['alamat']) }}</textarea>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
                <label class="block text-sm font-medium text-slate-700 mb-1">Telepon / WA Resmi</label>
                <input type="text" name="telepon_instansi" value="{{ old('telepon_instansi', $brandingData['telepon']) }}" class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
            </div>
            <div>
                <label class="block text-sm font-medium text-slate-700 mb-1">Email Resmi</label>
                <input type="email" name="email_instansi" value="{{ old('email_instansi', $brandingData['email']) }}" class="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm">
            </div>
        </div>

        <div class="pt-2">
            <button type="submit" class="px-5 py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white font-semibold text-sm shadow-xs cursor-pointer">
                Simpan Perubahan Identitas
            </button>
        </div>
    </form>
</div>
@endsection
