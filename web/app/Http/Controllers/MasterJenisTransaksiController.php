<?php

namespace App\Http\Controllers;

use App\Services\AuditService;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Illuminate\Validation\Rule;
use Illuminate\View\View;

class MasterJenisTransaksiController extends Controller
{
    public const ARAH_OPTIONS = [
        'PEMASUKAN_SISWA' => 'Pemasukan Siswa',
        'PEMASUKAN_UMUM'  => 'Pemasukan Umum',
        'PENGELUARAN'     => 'Pengeluaran',
        'MUTASI_INTERNAL' => 'Mutasi Internal',
        'HUTANG_PIUTANG'  => 'Hutang / Piutang',
    ];

    public const SIFAT_OPTIONS = [
        'SEKALI'     => 'Sekali',
        'BULANAN'    => 'Bulanan',
        'TAHUNAN'    => 'Tahunan',
        'ANGSURAN'   => 'Angsuran / Cicilan',
        'INSIDENTAL' => 'Insidental',
    ];

    public const TRIGGER_OPTIONS = [
        'MANUAL'            => 'Manual',
        'PPDB_AMBIL_FORM'   => 'PPDB Ambil Formulir',
        'PPDB_KEMBALI_FORM' => 'PPDB Kembali Formulir',
        'AWAL_BULAN'        => 'Otomatis Awal Bulan',
        'AWAL_TAHUN_AJARAN' => 'Otomatis Awal Tahun Ajaran',
    ];

    public function index(): View
    {
        $items = DB::table('jenis_transaksi')
            ->whereNull('deleted_at')
            ->orderBy('arah')
            ->orderBy('urutan')
            ->orderBy('nama')
            ->get();

        return view('master.jenis_transaksi', [
            'items'          => $items,
            'arahOptions'    => self::ARAH_OPTIONS,
            'sifatOptions'   => self::SIFAT_OPTIONS,
            'triggerOptions' => self::TRIGGER_OPTIONS,
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $validated = $request->validate([
            'kode'                => ['required', 'string', 'max:40', Rule::unique('jenis_transaksi', 'kode')],
            'nama'                => ['required', 'string', 'max:150'],
            'arah'                => ['required', Rule::in(array_keys(self::ARAH_OPTIONS))],
            'sifat_penagihan'     => ['required', Rule::in(array_keys(self::SIFAT_OPTIONS))],
            'trigger_otomatis'    => ['required', Rule::in(array_keys(self::TRIGGER_OPTIONS))],
            'nominal_default'     => ['required', 'numeric', 'min:0'],
            'max_termin_angsuran' => ['required', 'integer', 'min:1', 'max:24'],
            'jatuh_tempo_hari'    => ['nullable', 'integer', 'min:1', 'max:31'],
        ]);

        $uuid = (string) Str::uuid();

        DB::table('jenis_transaksi')->insert([
            'uuid'                => $uuid,
            'kode'                => strtoupper(trim($validated['kode'])),
            'nama'                => trim($validated['nama']),
            'arah'                => $validated['arah'],
            'sifat_penagihan'     => $validated['sifat_penagihan'],
            'trigger_otomatis'    => $validated['trigger_otomatis'],
            'nominal_default'     => number_format((float) $validated['nominal_default'], 2, '.', ''),
            'max_termin_angsuran' => (int) $validated['max_termin_angsuran'],
            'jatuh_tempo_hari'    => $validated['jatuh_tempo_hari'] ?? null,
            'urutan'              => 0,
            'is_active'           => 1,
            'created_at'          => now(),
            'updated_at'          => now(),
        ]);

        AuditService::record(
            aksi: 'CREATE_JENIS_TRANSAKSI',
            entityType: 'jenis_transaksi',
            entityUuid: $uuid,
            after: $validated,
            keterangan: "Menambah jenis transaksi {$validated['nama']}"
        );

        return redirect()->route('master.jenis-transaksi.index')->with('success', "Jenis transaksi {$validated['nama']} berhasil ditambahkan.");
    }

    public function destroy(int $id): RedirectResponse
    {
        $row = DB::table('jenis_transaksi')->where('id', $id)->whereNull('deleted_at')->first();
        if (!$row) {
            return redirect()->route('master.jenis-transaksi.index')->with('error', 'Jenis transaksi tidak ditemukan.');
        }

        DB::table('jenis_transaksi')->where('id', $id)->update([
            'is_active'  => 0,
            'deleted_at' => now(),
            'updated_at' => now(),
        ]);

        AuditService::record(
            aksi: 'ARCHIVE_JENIS_TRANSAKSI',
            entityType: 'jenis_transaksi',
            entityUuid: $row->uuid,
            before: (array) $row,
            keterangan: "Mengarsipkan jenis transaksi {$row->nama}"
        );

        return redirect()->route('master.jenis-transaksi.index')->with('success', "Jenis transaksi {$row->nama} berhasil diarsipkan.");
    }
}
