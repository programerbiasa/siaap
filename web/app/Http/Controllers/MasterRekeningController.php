<?php

namespace App\Http\Controllers;

use App\Services\AuditService;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Illuminate\Validation\Rule;
use Illuminate\View\View;

class MasterRekeningController extends Controller
{
    public function index(): View
    {
        $rekenings = DB::table('rekening_kas_bank')
            ->whereNull('deleted_at')
            ->orderBy('jenis')
            ->orderBy('kode')
            ->get();

        return view('master.rekening', [
            'rekenings' => $rekenings,
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $validated = $request->validate([
            'kode'               => ['required', 'string', 'max:30', Rule::unique('rekening_kas_bank', 'kode')],
            'nama_akun'          => ['required', 'string', 'max:120'],
            'jenis'              => ['required', Rule::in(['TUNAI', 'BANK', 'DOMPET_DIGITAL'])],
            'nama_bank'          => ['nullable', 'string', 'max:80'],
            'nomor_rekening'     => ['nullable', 'string', 'max:60'],
            'atas_nama'          => ['nullable', 'string', 'max:120'],
            'saldo_awal'         => ['required', 'numeric', 'min:0'],
            'tanggal_saldo_awal' => ['nullable', 'date'],
        ]);

        $uuid = (string) Str::uuid();

        DB::table('rekening_kas_bank')->insert([
            'uuid'               => $uuid,
            'kode'               => strtoupper(trim($validated['kode'])),
            'nama_akun'          => trim($validated['nama_akun']),
            'jenis'              => $validated['jenis'],
            'nama_bank'          => $validated['nama_bank'] ?? null,
            'nomor_rekening'     => $validated['nomor_rekening'] ?? null,
            'atas_nama'          => $validated['atas_nama'] ?? null,
            'saldo_awal'         => number_format((float) $validated['saldo_awal'], 2, '.', ''),
            'tanggal_saldo_awal' => $validated['tanggal_saldo_awal'] ?? now()->toDateString(),
            'is_active'          => 1,
            'created_at'         => now(),
            'updated_at'         => now(),
        ]);

        AuditService::record(
            aksi: 'CREATE_REKENING',
            entityType: 'rekening_kas_bank',
            entityUuid: $uuid,
            after: $validated,
            keterangan: "Menambah rekening {$validated['nama_akun']}"
        );

        return redirect()->route('master.rekening.index')->with('success', "Rekening {$validated['nama_akun']} berhasil ditambahkan.");
    }

    public function destroy(int $id): RedirectResponse
    {
        $row = DB::table('rekening_kas_bank')->where('id', $id)->whereNull('deleted_at')->first();
        if (!$row) {
            return redirect()->route('master.rekening.index')->with('error', 'Rekening tidak ditemukan.');
        }

        DB::table('rekening_kas_bank')->where('id', $id)->update([
            'is_active'  => 0,
            'deleted_at' => now(),
            'updated_at' => now(),
        ]);

        AuditService::record(
            aksi: 'ARCHIVE_REKENING',
            entityType: 'rekening_kas_bank',
            entityUuid: $row->uuid,
            before: (array) $row,
            keterangan: "Mengarsipkan rekening {$row->nama_akun}"
        );

        return redirect()->route('master.rekening.index')->with('success', "Rekening {$row->nama_akun} berhasil diarsipkan.");
    }
}
