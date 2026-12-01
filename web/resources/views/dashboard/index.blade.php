@extends('layouts.app')

@section('title', 'Dashboard')
@section('header', 'Dashboard & Pemantauan Aktivitas')

@section('content')
<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
    <div class="bg-white rounded-2xl border border-slate-200 p-5 shadow-xs">
        <div class="text-xs font-medium text-slate-500">Saldo Awal Kas &amp; Bank</div>
        <div class="mt-2 text-2xl font-bold text-slate-900">@rupiah($stats['saldo_awal_sum'])</div>
        <div class="mt-1 text-xs text-emerald-600">{{ $stats['rekening_count'] }} rekening aktif</div>
    </div>
    <div class="bg-white rounded-2xl border border-slate-200 p-5 shadow-xs">
        <div class="text-xs font-medium text-slate-500">Master Jenis Transaksi</div>
        <div class="mt-2 text-2xl font-bold text-slate-900">{{ $stats['jenis_count'] }}</div>
        <div class="mt-1 text-xs text-slate-500">{{ $stats['coa_count'] }} akun COA aktif</div>
    </div>
    <div class="bg-white rounded-2xl border border-slate-200 p-5 shadow-xs">
        <div class="text-xs font-medium text-slate-500">Pengguna &amp; Pejabat Aktif</div>
        <div class="mt-2 text-2xl font-bold text-slate-900">{{ $stats['users_active'] }}</div>
        <div class="mt-1 text-xs text-slate-500">{{ $stats['siswa_count'] }} siswa aktif tercatat</div>
    </div>
    <div class="bg-white rounded-2xl border border-slate-200 p-5 shadow-xs">
        <div class="text-xs font-medium text-slate-500">Riwayat Sinkronisasi Xojo</div>
        <div class="mt-2 text-2xl font-bold text-slate-900">{{ $stats['sync_count'] }}</div>
        <div class="mt-1 text-xs text-sky-600">API /api/v1/sync siap menerima data</div>
    </div>
</div>

<div class="grid grid-cols-1 lg:grid-cols-3 gap-5">
    {{-- Feed Notifikasi Transaksi Real-Time (Polling Ringan 12 detik untuk Pimpinan) --}}
    <div
        class="lg:col-span-2 bg-white rounded-2xl border border-slate-200 shadow-xs overflow-hidden"
        x-data="{
            items: @js($notifications),
            latestId: {{ $latestNotifId }},
            lastChecked: 'Baru saja',
            formatRupiah(val) {
                return 'Rp ' + Number(val || 0).toLocaleString('id-ID');
            },
            async poll() {
                try {
                    const res = await fetch('{{ url('/api/v1/notifications/feed') }}?after_id=' + this.latestId);
                    if (!res.ok) return;
                    const data = await res.json();
                    if (data.items && data.items.length > 0) {
                        this.items = [...data.items, ...this.items].slice(0, 30);
                        this.latestId = data.latest_id;
                    }
                    this.lastChecked = new Date().toLocaleTimeString('id-ID');
                } catch (e) {}
            },
            init() {
                setInterval(() => this.poll(), 12000);
            }
        }"
    >
        <div class="px-5 py-4 border-b border-slate-200 flex items-center justify-between gap-2">
            <div>
                <h2 class="font-bold text-slate-900">Feed Notifikasi Transaksi (Monitoring Pimpinan)</h2>
                <p class="text-xs text-slate-500">Memantau otomatis transaksi dari Xojo Desktop &amp; Web setiap 12 detik</p>
            </div>
            <span class="text-[11px] px-2.5 py-1 rounded-full bg-slate-100 text-slate-600" x-text="'Cek: ' + lastChecked"></span>
        </div>

        <div class="divide-y divide-slate-100 max-h-96 overflow-y-auto">
            <template x-if="items.length === 0">
                <div class="p-8 text-center text-sm text-slate-500">
                    Belum ada aktivitas transaksi tersinkronisasi. Transaksi yang disimpan di Xojo Desktop akan langsung tampil di sini beserta nama petugas TU pencatatnya.
                </div>
            </template>

            <template x-for="item in items" :key="item.id">
                <div class="px-5 py-3.5 hover:bg-slate-50 flex items-start justify-between gap-4">
                    <div class="min-w-0">
                        <div class="flex items-center gap-2">
                            <span class="px-2 py-0.5 rounded text-[10px] font-semibold bg-emerald-100 text-emerald-800" x-text="item.tipe_aktivitas"></span>
                            <span class="font-semibold text-sm text-slate-900 truncate" x-text="item.judul"></span>
                        </div>
                        <p class="text-xs text-slate-600 mt-1" x-text="item.ringkasan"></p>
                        <div class="text-[11px] text-slate-400 mt-1">
                            Dicatat oleh <strong class="text-slate-600" x-text="item.operator_name"></strong>
                            · <span x-text="item.occurred_at"></span>
                            · <span x-text="item.source_channel"></span>
                        </div>
                    </div>
                    <div class="text-right shrink-0">
                        <div class="text-sm font-bold text-slate-900" x-text="formatRupiah(item.nominal)"></div>
                        <div class="text-[11px] text-slate-500" x-text="item.rekening_nama || '-'"></div>
                    </div>
                </div>
            </template>
        </div>
    </div>

    {{-- Pejabat Penanda Tangan Aktif & Informasi API Xojo --}}
    <div class="space-y-5">
        <div class="bg-white rounded-2xl border border-slate-200 p-5 shadow-xs">
            <h2 class="font-bold text-slate-900 mb-3">Penanda Tangan Laporan Aktif</h2>
            <div class="space-y-3 text-sm">
                @foreach(['kepsek' => 'Kepala Sekolah', 'ketua_yayasan' => 'Ketua Yayasan'] as $roleKey => $label)
                    @php $pejabat = $signatories->get($roleKey)?->first(); @endphp
                    <div class="p-3 rounded-xl bg-slate-50 border border-slate-200">
                        <div class="text-xs text-slate-500">{{ $label }}</div>
                        @if($pejabat)
                            <div class="font-semibold text-slate-900 mt-0.5">{{ $pejabat->nama_lengkap }}</div>
                            <div class="text-xs text-slate-500">{{ $pejabat->jabatan ?: $label }} {{ $pejabat->nip_niy ? '· ' . $pejabat->nip_niy : '' }}</div>
                        @else
                            <div class="text-xs text-amber-700 mt-1">Belum diatur di Master User.</div>
                        @endif
                    </div>
                @endforeach
            </div>
            @if(auth()->user()->isOperator())
                <a href="{{ route('master.users.index') }}" class="mt-3 inline-block text-xs font-semibold text-emerald-700 hover:underline">
                    Kelola di Master User &rarr;
                </a>
            @endif
        </div>

        <div class="bg-slate-900 text-slate-100 rounded-2xl p-5 shadow-xs text-xs space-y-2">
            <div class="font-bold text-sm text-white">Endpoint Koneksi Xojo Desktop</div>
            <p class="text-slate-400">Masukkan alamat server lokal ini pada menu <strong>Pengaturan Server (Cek Host)</strong> di aplikasi Xojo:</p>
            <div class="p-2.5 rounded-lg bg-slate-950 border border-slate-800 font-mono text-emerald-400 break-all">
                {{ url('/') }}
            </div>
            <div class="text-slate-400">Cek Host: <code class="text-sky-400">{{ url('/api/server-status') }}</code></div>
        </div>
    </div>
</div>
@endsection
