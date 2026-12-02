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
<body class="min-h-full flex flex-col text-slate-800 antialiased" x-data="{ mobileMenuOpen: false }">
    {{-- Top Navigation Bar Utama --}}
    <header class="sticky top-0 z-40 bg-slate-900 text-slate-100 shadow-sm border-b border-slate-800">
        <div class="max-w-7xl mx-auto px-4 sm:px-6">
            <div class="flex items-center justify-between h-16 gap-4">
                {{-- Brand Kiri --}}
                <a href="{{ route('dashboard') }}" class="flex items-center gap-3 shrink-0">
                    @if(!empty($branding['logo_url']))
                        <img src="{{ $branding['logo_url'] }}" alt="Logo" class="h-9 w-9 rounded-lg object-contain bg-white/10 p-1">
                    @else
                        <div class="h-9 w-9 rounded-lg bg-emerald-600 flex items-center justify-center font-bold text-white text-sm">
                            {{ strtoupper(substr($branding['short_name'], 0, 2)) }}
                        </div>
                    @endif
                    <div class="leading-tight">
                        <div class="font-bold text-base tracking-tight text-white">{{ $branding['short_name'] }}</div>
                        <div class="text-[11px] text-slate-400 hidden sm:block">{{ $branding['instansi'] }}</div>
                    </div>
                </a>

                {{-- Menu Utama Horizontal (Desktop) --}}
                <nav class="hidden lg:flex items-center gap-1 text-sm">
                    <a href="{{ route('dashboard') }}"
                       class="px-3.5 py-2 rounded-lg font-medium transition {{ request()->routeIs('dashboard') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                        Dashboard
                    </a>

                    @if(auth()->user()->isOperator())
                        @php
                            $isMasterActive = request()->routeIs('master.branding.*')
                                || request()->routeIs('master.users.*')
                                || request()->routeIs('master.rekening.*')
                                || request()->routeIs('master.jenis-transaksi.*');
                        @endphp
                        <div class="relative" x-data="{ openMaster: false }" @click.away="openMaster = false">
                            <button
                                type="button"
                                @click="openMaster = !openMaster"
                                class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg font-medium transition cursor-pointer {{ $isMasterActive ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}"
                            >
                                <span>Master Data</span>
                                <span class="text-[10px]">▾</span>
                            </button>

                            <div
                                x-show="openMaster"
                                x-cloak
                                class="absolute left-0 mt-2 w-60 rounded-xl bg-white text-slate-800 shadow-xl border border-slate-200 py-1.5 z-50"
                            >
                                <a href="{{ route('master.branding.edit') }}"
                                   class="block px-4 py-2 text-sm hover:bg-slate-50 {{ request()->routeIs('master.branding.*') ? 'font-semibold text-emerald-700 bg-emerald-50/70' : 'text-slate-700' }}">
                                    Identitas &amp; Logo
                                </a>
                                <a href="{{ route('master.users.index') }}"
                                   class="block px-4 py-2 text-sm hover:bg-slate-50 {{ request()->routeIs('master.users.*') ? 'font-semibold text-emerald-700 bg-emerald-50/70' : 'text-slate-700' }}">
                                    Master User &amp; Pejabat
                                </a>
                                <a href="{{ route('master.rekening.index') }}"
                                   class="block px-4 py-2 text-sm hover:bg-slate-50 {{ request()->routeIs('master.rekening.*') ? 'font-semibold text-emerald-700 bg-emerald-50/70' : 'text-slate-700' }}">
                                    Rekening Kas &amp; Bank
                                </a>
                                <a href="{{ route('master.jenis-transaksi.index') }}"
                                   class="block px-4 py-2 text-sm hover:bg-slate-50 {{ request()->routeIs('master.jenis-transaksi.*') ? 'font-semibold text-emerald-700 bg-emerald-50/70' : 'text-slate-700' }}">
                                    Master Jenis Transaksi
                                </a>
                            </div>
                        </div>

                        <a href="{{ route('master.updates.index') }}"
                           class="px-3.5 py-2 rounded-lg font-medium transition {{ request()->routeIs('master.updates.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800 hover:text-white' }}">
                            Cek Update
                        </a>
                    @endif
                </nav>

                {{-- Info User & Logout Kanan --}}
                <div class="hidden lg:flex items-center gap-3">
                    <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-emerald-500/15 text-emerald-300 border border-emerald-500/30 text-xs font-medium">
                        <span class="h-1.5 w-1.5 rounded-full bg-emerald-400"></span>
                        Lokal Aktif
                    </span>
                    <div class="text-right leading-tight">
                        <div class="text-xs font-semibold text-white">{{ auth()->user()->nama_lengkap }}</div>
                        <div class="text-[11px] text-slate-400">{{ auth()->user()->roleLabel() }}</div>
                    </div>
                    <form method="POST" action="{{ route('logout') }}">
                        @csrf
                        <button type="submit" class="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-rose-600 text-slate-200 hover:text-white text-xs font-semibold transition cursor-pointer">
                            Keluar
                        </button>
                    </form>
                </div>

                {{-- Tombol Menu Mobile --}}
                <button
                    type="button"
                    @click="mobileMenuOpen = !mobileMenuOpen"
                    class="lg:hidden p-2 rounded-lg bg-slate-800 text-slate-200 hover:bg-slate-700 cursor-pointer"
                    aria-label="Buka menu"
                >
                    <span x-show="!mobileMenuOpen">☰</span>
                    <span x-show="mobileMenuOpen" x-cloak>✕</span>
                </button>
            </div>
        </div>

        {{-- Menu Mobile Dropdown --}}
        <div x-show="mobileMenuOpen" x-cloak class="lg:hidden border-t border-slate-800 bg-slate-900 px-4 py-3 space-y-1 text-sm">
            <a href="{{ route('dashboard') }}" class="block px-3 py-2 rounded-lg {{ request()->routeIs('dashboard') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800' }}">
                Dashboard
            </a>
            @if(auth()->user()->isOperator())
                <div class="pt-2 pb-1 px-3 text-[11px] font-semibold uppercase tracking-wider text-slate-500">Master Data</div>
                <a href="{{ route('master.branding.edit') }}" class="block px-3 py-2 rounded-lg {{ request()->routeIs('master.branding.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800' }}">
                    Identitas &amp; Logo
                </a>
                <a href="{{ route('master.users.index') }}" class="block px-3 py-2 rounded-lg {{ request()->routeIs('master.users.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800' }}">
                    Master User &amp; Pejabat
                </a>
                <a href="{{ route('master.rekening.index') }}" class="block px-3 py-2 rounded-lg {{ request()->routeIs('master.rekening.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800' }}">
                    Rekening Kas &amp; Bank
                </a>
                <a href="{{ route('master.jenis-transaksi.index') }}" class="block px-3 py-2 rounded-lg {{ request()->routeIs('master.jenis-transaksi.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800' }}">
                    Master Jenis Transaksi
                </a>
                <a href="{{ route('master.updates.index') }}" class="block px-3 py-2 rounded-lg {{ request()->routeIs('master.updates.*') ? 'bg-emerald-600 text-white' : 'text-slate-300 hover:bg-slate-800' }}">
                    Cek Update
                </a>
            @endif
            <div class="pt-3 mt-2 border-t border-slate-800 flex items-center justify-between">
                <div class="text-xs">
                    <div class="font-semibold text-white">{{ auth()->user()->nama_lengkap }}</div>
                    <div class="text-slate-400">{{ auth()->user()->roleLabel() }}</div>
                </div>
                <form method="POST" action="{{ route('logout') }}">
                    @csrf
                    <button type="submit" class="px-3 py-1.5 rounded-lg bg-rose-600 text-white text-xs font-semibold cursor-pointer">
                        Keluar
                    </button>
                </form>
            </div>
        </div>
    </header>

    {{-- Sub-header Judul Halaman --}}
    <div class="bg-white border-b border-slate-200">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 py-4 flex flex-wrap items-center justify-between gap-2">
            <div>
                <h1 class="text-lg font-bold text-slate-900">@yield('header', 'Dashboard')</h1>
                <p class="text-xs text-slate-500">{{ $branding['full_name'] }}</p>
            </div>
        </div>
    </div>

    {{-- Konten Utama (Lebar Penuh) --}}
    <main class="flex-1 max-w-7xl w-full mx-auto px-4 sm:px-6 py-5 space-y-5">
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
</body>
</html>
