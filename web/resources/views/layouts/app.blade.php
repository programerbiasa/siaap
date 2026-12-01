<!DOCTYPE html>
<html lang="id" class="h-full bg-slate-50">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <meta name="csrf-token" content="{{ csrf_token() }}">
    <title>@yield('title', 'Dashboard') — {{ $branding['display_name'] }}</title>
    @if(!empty($branding['logo_url']))
        <link rel="icon" href="{{ $branding['logo_url'] }}">
    @endif
    @vite(['resources/css/app.css', 'resources/js/app.js'])
</head>
<body class="h-full text-slate-800 antialiased" x-data="{ sidebarOpen: false }">
<div class="min-h-full flex">
    {{-- Sidebar Desktop & Mobile --}}
    <aside
        class="fixed inset-y-0 left-0 z-40 w-64 bg-slate-900 text-slate-100 flex flex-col transition-transform duration-200 lg:static lg:translate-x-0"
        :class="sidebarOpen ? 'translate-x-0' : '-translate-x-full'"
    >
        <div class="flex items-center gap-3 px-5 py-4 border-b border-slate-800">
            @if(!empty($branding['logo_url']))
                <img src="{{ $branding['logo_url'] }}" alt="Logo" class="h-10 w-10 rounded-lg object-contain bg-white/10 p-1">
            @else
                <div class="h-10 w-10 rounded-lg bg-emerald-600 flex items-center justify-center font-bold text-white text-sm">
                    {{ strtoupper(substr($branding['short_name'], 0, 2)) }}
                </div>
            @endif
            <div class="min-w-0">
                <div class="font-bold text-base tracking-tight truncate">{{ $branding['short_name'] }}</div>
                <div class="text-xs text-slate-400 truncate">{{ $branding['instansi'] }}</div>
            </div>
        </div>

        <nav class="flex-1 px-3 py-4 space-y-1 overflow-y-auto text-sm">
            <a href="{{ route('dashboard') }}"
               class="flex items-center gap-3 px-3 py-2.5 rounded-lg font-medium transition {{ request()->routeIs('dashboard') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                <span>Dashboard &amp; Notifikasi</span>
            </a>

            @if(auth()->user()->isOperator())
                <div class="pt-4 pb-1 px-3 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    Master Data Dinamis
                </div>
                <a href="{{ route('master.branding.edit') }}"
                   class="flex items-center gap-3 px-3 py-2.5 rounded-lg font-medium transition {{ request()->routeIs('master.branding.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                    <span>Identitas &amp; Logo</span>
                </a>
                <a href="{{ route('master.users.index') }}"
                   class="flex items-center gap-3 px-3 py-2.5 rounded-lg font-medium transition {{ request()->routeIs('master.users.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                    <span>Master User &amp; Pejabat</span>
                </a>
                <a href="{{ route('master.rekening.index') }}"
                   class="flex items-center gap-3 px-3 py-2.5 rounded-lg font-medium transition {{ request()->routeIs('master.rekening.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                    <span>Rekening Kas &amp; Bank</span>
                </a>
                <a href="{{ route('master.jenis-transaksi.index') }}"
                   class="flex items-center gap-3 px-3 py-2.5 rounded-lg font-medium transition {{ request()->routeIs('master.jenis-transaksi.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                    <span>Master Jenis Transaksi</span>
                </a>
                <div class="pt-4 pb-1 px-3 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    Pemeliharaan Server
                </div>
                <a href="{{ route('master.updates.index') }}"
                   class="flex items-center gap-3 px-3 py-2.5 rounded-lg font-medium transition {{ request()->routeIs('master.updates.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                    <span>Cek Update Sistem</span>
                </a>
            @endif
        </nav>

        <div class="p-4 border-t border-slate-800 text-xs">
            <div class="font-semibold text-white truncate">{{ auth()->user()->nama_lengkap }}</div>
            <div class="text-slate-400 mb-3">{{ auth()->user()->roleLabel() }}</div>
            <form method="POST" action="{{ route('logout') }}">
                @csrf
                <button type="submit" class="w-full py-2 px-3 rounded-lg bg-slate-800 hover:bg-rose-600 text-slate-200 hover:text-white font-medium transition cursor-pointer">
                    Keluar
                </button>
            </form>
        </div>
    </aside>

    {{-- Backdrop Mobile --}}
    <div x-show="sidebarOpen" x-cloak @click="sidebarOpen = false" class="fixed inset-0 z-30 bg-black/50 lg:hidden"></div>

    {{-- Main Content --}}
    <div class="flex-1 flex flex-col min-w-0">
        <header class="bg-white border-b border-slate-200 px-4 sm:px-6 py-3.5 flex items-center justify-between gap-4">
            <div class="flex items-center gap-3">
                <button type="button" @click="sidebarOpen = !sidebarOpen" class="lg:hidden p-2 rounded-lg border border-slate-200 text-slate-600 hover:bg-slate-100">
                    ☰
                </button>
                <div>
                    <h1 class="text-lg font-bold text-slate-900">@yield('header', 'Dashboard')</h1>
                    <p class="text-xs text-slate-500 hidden sm:block">{{ $branding['full_name'] }}</p>
                </div>
            </div>
            <div class="flex items-center gap-2 text-xs">
                <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-emerald-50 text-emerald-700 border border-emerald-200 font-medium">
                    <span class="h-2 w-2 rounded-full bg-emerald-500"></span>
                    Lokal Aktif
                </span>
            </div>
        </header>

        <main class="flex-1 p-4 sm:p-6 max-w-7xl w-full mx-auto space-y-5">
            @if(session('success'))
                <div class="rounded-xl bg-emerald-50 border border-emerald-200 text-emerald-800 px-4 py-3 text-sm font-medium">
                    {{ session('success') }}
                </div>
            @endif

            @if(session('error'))
                <div class="rounded-xl bg-rose-50 border border-rose-200 text-rose-800 px-4 py-3 text-sm font-medium">
                    {{ session('error') }}
                </div>
            @endif

            @if($errors->any())
                <div class="rounded-xl bg-rose-50 border border-rose-200 text-rose-800 px-4 py-3 text-sm">
                    <div class="font-semibold mb-1">Periksa kembali isian formulir:</div>
                    <ul class="list-disc pl-5 space-y-0.5">
                        @foreach($errors->all() as $err)
                            <li>{{ $err }}</li>
                        @endforeach
                    </ul>
                </div>
            @endif

            @yield('content')
        </main>
    </div>
</div>
</body>
</html>
