@extends('layouts.app')

@section('title', 'Cek Update Sistem')
@section('header', 'Cek Update GitHub & Mirror Installer Xojo')

@section('content')
<div class="rounded-2xl bg-sky-50 border border-sky-200 px-5 py-4 text-sm text-sky-900">
    <div class="font-bold">Arsitektur Pembaruan Terpusat (Xojo Desktop 100% Offline-LAN)</div>
    <p class="text-xs text-sky-800 mt-1">
        Hanya <strong>Web Admin</strong> yang menghubungi GitHub saat tombol Cek Update dijalankan. Jika ada pembaruan Web, server langsung menerapkan paket rilis Web; dan jika ditemukan installer <code>.exe</code> Xojo Desktop (<strong>Inno Setup</strong>), server mengunduh dan menyimpannya secara lokal agar laptop kasir TU cukup mengunduh installer dari server LAN tanpa perlu koneksi internet.
    </p>
</div>

<div class="grid grid-cols-1 lg:grid-cols-3 gap-5">
    {{-- Konfigurasi Repo GitHub --}}
    <div class="bg-white rounded-2xl border border-slate-200 shadow-xs p-5 space-y-4">
        <div>
            <h2 class="font-bold text-slate-900">Sumber Rilis GitHub</h2>
            <p class="text-xs text-slate-500 mt-0.5">Atur repositori GitHub Releases untuk paket Web (.zip) &amp; Installer Xojo (.exe).</p>
        </div>

        <form method="POST" action="{{ route('master.updates.config') }}" class="space-y-3 text-sm">
            @csrf
            <div>
                <label class="block text-xs font-medium text-slate-700 mb-1">Repositori GitHub (owner/repo) *</label>
                <input
                    type="text"
                    name="github_repo"
                    value="{{ old('github_repo', $config['github_repo']) }}"
                    placeholder="mis. sdcendekia/siaap"
                    required
                    class="w-full rounded-xl border border-slate-300 px-3 py-2 font-mono text-xs"
                >
            </div>

            <div class="grid grid-cols-2 gap-2.5">
                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Prefix Tag Web</label>
                    <input type="text" name="github_web_prefix" value="{{ old('github_web_prefix', $config['github_web_prefix']) }}" required class="w-full rounded-xl border border-slate-300 px-3 py-2 font-mono text-xs">
                </div>
                <div>
                    <label class="block text-xs font-medium text-slate-700 mb-1">Prefix Tag Desktop</label>
                    <input type="text" name="github_desktop_prefix" value="{{ old('github_desktop_prefix', $config['github_desktop_prefix']) }}" required class="w-full rounded-xl border border-slate-300 px-3 py-2 font-mono text-xs">
                </div>
            </div>

            <div>
                <label class="block text-xs font-medium text-slate-700 mb-1">
                    Token GitHub (Opsional — untuk Repo Private)
                </label>
                <input
                    type="password"
                    name="github_token"
                    placeholder="{{ $config['has_token'] ? '•••••••••••••••• (sudah tersimpan terenkripsi)' : 'github_pat_... (kosongkan jika repo public)' }}"
                    class="w-full rounded-xl border border-slate-300 px-3 py-2 font-mono text-xs"
                >
                @if($config['has_token'])
                    <label class="inline-flex items-center gap-1.5 text-xs text-rose-700 mt-1.5 cursor-pointer">
                        <input type="checkbox" name="clear_token" value="1" class="rounded border-slate-300">
                        <span>Hapus token tersimpan</span>
                    </label>
                @endif
            </div>

            <button type="submit" class="w-full py-2 px-4 rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-semibold cursor-pointer">
                Simpan Konfigurasi GitHub
            </button>
        </form>

        <div class="pt-3 border-t border-slate-200 space-y-2">
            <form method="POST" action="{{ route('master.updates.check') }}">
                @csrf
                <button type="submit" class="w-full py-2.5 px-4 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold shadow-xs cursor-pointer">
                    Cek Update GitHub Sekarang
                </button>
            </form>

            <form method="POST" action="{{ route('master.updates.check') }}" onsubmit="return confirm('Cek GitHub lalu langsung perbarui Web (jika ada) dan simpan installer .exe Xojo ke server lokal?')">
                @csrf
                <input type="hidden" name="auto_sync" value="1">
                <button type="submit" class="w-full py-2.5 px-4 rounded-xl border border-emerald-600 text-emerald-700 hover:bg-emerald-50 text-xs font-semibold cursor-pointer">
                    Cek &amp; Unduh / Terapkan Otomatis
                </button>
            </form>
        </div>
    </div>

    {{-- Status Web + Mirror Desktop --}}
    <div class="lg:col-span-2 space-y-5">
        {{-- Kartu 1: Aplikasi Web Admin --}}
        <div class="bg-white rounded-2xl border border-slate-200 shadow-xs p-5">
            <div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-slate-100">
                <div>
                    <h2 class="font-bold text-slate-900">1. Pembaruan Web Admin (Laravel)</h2>
                    <p class="text-xs text-slate-500">Versi terpasang saat ini: <strong class="font-mono text-slate-800">v{{ $installedWeb['version'] }}</strong></p>
                </div>
                @if($lastCheck && $lastCheck['web_has_update'])
                    <span class="px-2.5 py-1 rounded-full text-xs font-semibold bg-amber-100 text-amber-800">
                        Update Tersedia: v{{ $lastCheck['remote_web']['version'] }}
                    </span>
                @elseif($lastCheck && !empty($lastCheck['remote_web']))
                    <span class="px-2.5 py-1 rounded-full text-xs font-semibold bg-emerald-100 text-emerald-800">
                        Sudah Terbaru
                    </span>
                @else
                    <span class="px-2.5 py-1 rounded-full text-xs font-semibold bg-slate-100 text-slate-600">
                        Belum Dicek
                    </span>
                @endif
            </div>

            @if($lastCheck && !empty($lastCheck['remote_web']))
                <div class="mt-4 space-y-3 text-xs">
                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 bg-slate-50 p-3 rounded-xl border border-slate-200">
                        <div>
                            <div class="text-slate-500">Tag Rilis GitHub</div>
                            <div class="font-mono font-semibold text-slate-900">{{ $lastCheck['remote_web']['tag'] }}</div>
                        </div>
                        <div>
                            <div class="text-slate-500">Paket Rilis Web</div>
                            <div class="font-mono font-semibold text-slate-900 truncate">{{ $lastCheck['remote_web']['asset_name'] }}</div>
                        </div>
                        <div>
                            <div class="text-slate-500">Ukuran</div>
                            <div class="font-semibold text-slate-900">{{ number_format($lastCheck['remote_web']['asset_size'] / 1048576, 2) }} MB</div>
                        </div>
                    </div>

                    @if(!empty($lastCheck['remote_web']['notes']))
                        <div class="p-3 rounded-xl bg-slate-50 border border-slate-200 whitespace-pre-line text-slate-700">{{ $lastCheck['remote_web']['notes'] }}</div>
                    @endif

                    @if($lastCheck['web_has_update'])
                        <form method="POST" action="{{ route('master.updates.apply-web') }}" onsubmit="return confirm('Terapkan update Web ke v{{ $lastCheck['remote_web']['version'] }}? File .env, storage, uploads, dan database siaap_db tetap aman.')">
                            @csrf
                            <button type="submit" class="px-4 py-2 rounded-xl bg-amber-600 hover:bg-amber-700 text-white font-semibold cursor-pointer">
                                Perbarui Web ke v{{ $lastCheck['remote_web']['version'] }} Sekarang
                            </button>
                        </form>
                    @endif
                </div>
            @else
                <p class="mt-4 text-xs text-slate-500">
                    Klik <strong>Cek Update GitHub Sekarang</strong> untuk memeriksa apakah ada paket build Web (<code>siaap-web-*.zip</code>) baru di GitHub Releases.
                </p>
            @endif
        </div>

        {{-- Kartu 2: Mirror Installer Desktop Xojo (.exe Inno Setup) --}}
        <div class="bg-white rounded-2xl border border-slate-200 shadow-xs p-5">
            <div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-slate-100">
                <div>
                    <h2 class="font-bold text-slate-900">2. Installer Xojo Desktop (<code>.exe</code> Inno Setup — Mirror Server Lokal)</h2>
                    <p class="text-xs text-slate-500">
                        Xojo Desktop di PC TU hanya memeriksa &amp; mengunduh dari server lokal ini, tidak pernah online ke GitHub.
                    </p>
                </div>
                @if($localDesktop['available'])
                    <span class="px-2.5 py-1 rounded-full text-xs font-semibold bg-emerald-100 text-emerald-800">
                        Tersedia Lokal: v{{ $localDesktop['version'] }}
                    </span>
                @else
                    <span class="px-2.5 py-1 rounded-full text-xs font-semibold bg-slate-100 text-slate-600">
                        Belum Ada File Lokal
                    </span>
                @endif
            </div>

            {{-- Status Installer Tersimpan di Server Lokal --}}
            <div class="mt-4 p-4 rounded-xl bg-slate-50 border border-slate-200 text-xs space-y-2">
                <div class="font-semibold text-slate-800">Installer Tersimpan Saat Ini di Server Lokal:</div>
                @if($localDesktop['available'])
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                        <div>Nama Berkas: <span class="font-mono font-semibold text-slate-900">{{ $localDesktop['filename'] }}</span></div>
                        <div>Versi: <span class="font-mono font-semibold text-slate-900">v{{ $localDesktop['version'] }}</span></div>
                        <div>Ukuran: <span class="font-semibold text-slate-900">{{ number_format($localDesktop['size_bytes'] / 1048576, 2) }} MB</span></div>
                        <div>Diunduh ke Server: <span class="text-slate-700">{{ $localDesktop['downloaded_at'] }}</span></div>
                    </div>
                    <div class="text-[11px] text-slate-500 break-all">
                        SHA-256: <code>{{ $localDesktop['sha256'] }}</code>
                    </div>
                    <div class="pt-1 flex flex-wrap items-center gap-3">
                        <a href="{{ url('/api/v1/desktop/download') }}" class="inline-block px-3.5 py-1.5 rounded-lg bg-slate-900 text-white font-semibold hover:bg-slate-800">
                            Unduh Installer Lokal (.exe)
                        </a>
                        <span class="text-[11px] text-slate-500">
                            Endpoint Cek Xojo: <code>{{ url('/api/v1/desktop/latest') }}</code>
                        </span>
                    </div>
                @else
                    <div class="text-slate-500">
                        Belum ada file installer <code>.exe</code> di server lokal. Setelah cek GitHub menemukan aset <code>.exe</code>, unduh ke sini agar laptop Admin TU bisa memperbarui Xojo via LAN.
                    </div>
                @endif
            </div>

            {{-- Info Rilis Desktop Terbaru di GitHub --}}
            @if($lastCheck && !empty($lastCheck['remote_desktop']))
                <div class="mt-4 space-y-3 text-xs">
                    <div class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-xl border {{ $lastCheck['desktop_has_update'] ? 'bg-amber-50 border-amber-200' : 'bg-slate-50 border-slate-200' }}">
                        <div>
                            <div class="font-semibold text-slate-900">
                                GitHub Release Desktop: <span class="font-mono">{{ $lastCheck['remote_desktop']['asset_name'] }}</span> (v{{ $lastCheck['remote_desktop']['version'] }})
                            </div>
                            <div class="text-slate-600 mt-0.5">
                                Tag: <code>{{ $lastCheck['remote_desktop']['tag'] }}</code> · Ukuran: {{ number_format($lastCheck['remote_desktop']['asset_size'] / 1048576, 2) }} MB
                            </div>
                        </div>

                        <form method="POST" action="{{ route('master.updates.mirror-desktop') }}">
                            @csrf
                            <button type="submit" class="px-4 py-2 rounded-xl {{ $lastCheck['desktop_has_update'] ? 'bg-emerald-600 hover:bg-emerald-700 text-white' : 'bg-slate-800 hover:bg-slate-900 text-white' }} font-semibold cursor-pointer">
                                {{ $lastCheck['desktop_has_update'] ? 'Unduh .exe ke Server Lokal' : 'Unduh Ulang .exe ke Server' }}
                            </button>
                        </form>
                    </div>

                    @if(!empty($lastCheck['remote_desktop']['notes']))
                        <div class="p-3 rounded-xl bg-slate-50 border border-slate-200 whitespace-pre-line text-slate-700">{{ $lastCheck['remote_desktop']['notes'] }}</div>
                    @endif
                </div>
            @elseif($lastCheck)
                <p class="mt-4 text-xs text-slate-500">
                    Hasil cek GitHub terakhir ({{ $lastCheck['checked_at'] }}): belum ditemukan aset installer <code>.exe</code> pada GitHub Releases.
                </p>
            @endif
        </div>
    </div>
</div>
@endsection
