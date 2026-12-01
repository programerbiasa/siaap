<!DOCTYPE html>
<html lang="id" class="h-full bg-slate-950">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Masuk — {{ $branding['display_name'] }}</title>
    @if(!empty($branding['logo_url']))
        <link rel="icon" href="{{ $branding['logo_url'] }}">
    @endif
    @vite(['resources/css/app.css', 'resources/js/app.js'])
</head>
<body class="min-h-full flex items-center justify-center p-4 bg-gradient-to-br from-slate-950 via-slate-900 to-emerald-950 text-slate-100">
<div class="w-full max-w-md bg-white text-slate-800 rounded-2xl shadow-2xl overflow-hidden border border-slate-200">
    <div class="bg-slate-900 text-white px-6 py-6 text-center">
        @if(!empty($branding['logo_url']))
            <img src="{{ $branding['logo_url'] }}" alt="Logo" class="h-16 w-16 mx-auto mb-3 rounded-xl object-contain bg-white/10 p-1.5">
        @else
            <div class="h-14 w-14 mx-auto mb-3 rounded-xl bg-emerald-600 flex items-center justify-center text-xl font-bold text-white shadow">
                {{ strtoupper(substr($branding['short_name'], 0, 2)) }}
            </div>
        @endif
        <h1 class="text-xl font-bold tracking-tight">{{ $branding['short_name'] }}</h1>
        <p class="text-xs text-slate-300 mt-1">{{ $branding['full_name'] }}</p>
        <span class="inline-block mt-2 px-3 py-0.5 rounded-full text-[11px] font-medium bg-emerald-500/20 text-emerald-300 border border-emerald-500/30">
            {{ $branding['instansi'] }}
        </span>
    </div>

    <div class="p-6">
        @if(session('success'))
            <div class="mb-4 rounded-lg bg-emerald-50 border border-emerald-200 text-emerald-800 px-3.5 py-2.5 text-sm">
                {{ session('success') }}
            </div>
        @endif

        @if(session('error'))
            <div class="mb-4 rounded-lg bg-rose-50 border border-rose-200 text-rose-800 px-3.5 py-2.5 text-sm">
                {{ session('error') }}
            </div>
        @endif

        @if($errors->any())
            <div class="mb-4 rounded-lg bg-rose-50 border border-rose-200 text-rose-800 px-3.5 py-2.5 text-sm">
                {{ $errors->first() }}
            </div>
        @endif

        <form method="POST" action="{{ route('login.attempt') }}" class="space-y-4">
            @csrf
            <div>
                <label for="username" class="block text-sm font-medium text-slate-700 mb-1">Username</label>
                <input
                    id="username"
                    name="username"
                    type="text"
                    value="{{ old('username') }}"
                    required
                    autofocus
                    placeholder="Masukkan username"
                    class="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm focus:border-emerald-500 focus:ring-2 focus:ring-emerald-200 outline-none"
                >
            </div>

            <div>
                <label for="password" class="block text-sm font-medium text-slate-700 mb-1">Kata Sandi</label>
                <input
                    id="password"
                    name="password"
                    type="password"
                    required
                    placeholder="Masukkan kata sandi"
                    class="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm focus:border-emerald-500 focus:ring-2 focus:ring-emerald-200 outline-none"
                >
            </div>

            <label class="inline-flex items-center gap-2 text-xs text-slate-600 cursor-pointer">
                <input type="checkbox" name="remember" class="rounded border-slate-300 text-emerald-600 focus:ring-emerald-500">
                <span>Ingat sesi saya di perangkat ini</span>
            </label>

            <button type="submit" class="w-full py-2.5 px-4 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white font-semibold text-sm shadow-sm transition cursor-pointer">
                Masuk ke {{ $branding['short_name'] }}
            </button>
        </form>
    </div>
</div>
</body>
</html>
