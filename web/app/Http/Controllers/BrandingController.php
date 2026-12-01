<?php

namespace App\Http\Controllers;

use App\Services\AuditService;
use App\Services\BrandingService;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\View\View;

class BrandingController extends Controller
{
    public function edit(BrandingService $brandingService): View
    {
        return view('master.branding', [
            'brandingData' => $brandingService->get(),
        ]);
    }

    public function update(Request $request, BrandingService $brandingService): RedirectResponse
    {
        $validated = $request->validate([
            'singkatan_aplikasi' => ['required', 'string', 'max:40'],
            'nama_aplikasi'      => ['required', 'string', 'max:180'],
            'tagline_aplikasi'   => ['nullable', 'string', 'max:180'],
            'nama_instansi'      => ['required', 'string', 'max:150'],
            'nama_yayasan'       => ['nullable', 'string', 'max:150'],
            'alamat_instansi'    => ['nullable', 'string', 'max:255'],
            'telepon_instansi'   => ['nullable', 'string', 'max:60'],
            'email_instansi'     => ['nullable', 'email', 'max:120'],
            'kota_cetak'         => ['nullable', 'string', 'max:80'],
            'logo'               => ['nullable', 'file', 'mimes:png,jpg,jpeg,webp,ico,gif', 'max:2048'],
        ]);

        $before = $brandingService->get();
        $after  = $brandingService->update($validated, $request->file('logo'));

        AuditService::record(
            aksi: 'UPDATE_BRANDING',
            entityType: 'pengaturan',
            before: $before,
            after: $after,
            keterangan: 'Pembaruan identitas aplikasi & logo dinamis'
        );

        return redirect()
            ->route('master.branding.edit')
            ->with('success', 'Identitas aplikasi dan logo berhasil diperbarui.');
    }
}
