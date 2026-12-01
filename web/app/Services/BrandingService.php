<?php

namespace App\Services;

use App\Models\Pengaturan;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\File;
use Throwable;

class BrandingService
{
    private const CACHE_KEY = 'siaap.branding.v1';

    public function get(): array
    {
        return Cache::remember(self::CACHE_KEY, 300, function (): array {
            $defaults = [
                'short_name'       => 'SIAAP',
                'full_name'        => 'Sistem Informasi dan Aplikasi Administrasi Perbendaharaan',
                'tagline'          => 'Administrasi Keuangan & Perbendaharaan Sekolah',
                'instansi'         => 'SD Kreatif Cendekia',
                'yayasan'          => '',
                'alamat'           => '',
                'telepon'          => '',
                'email'            => '',
                'kota_cetak'       => '',
                'app_path'         => '/siaap/',
                'logo_path'        => 'assets/images/logo.png',
                'logo_version'     => '1',
            ];

            try {
                $rows = Pengaturan::query()->pluck('nilai', 'kunci')->all();
            } catch (Throwable) {
                $rows = [];
            }

            $shortName = trim((string) ($rows['singkatan_aplikasi'] ?? '')) ?: $defaults['short_name'];
            $fullName  = trim((string) ($rows['nama_aplikasi'] ?? '')) ?: $defaults['full_name'];
            $instansi  = trim((string) ($rows['nama_instansi'] ?? '')) ?: $defaults['instansi'];
            $logoPath  = trim((string) ($rows['logo_aplikasi'] ?? '')) ?: $defaults['logo_path'];
            $logoVer   = trim((string) ($rows['logo_version'] ?? '')) ?: $defaults['logo_version'];

            $logoExists = $logoPath !== '' && File::isFile(public_path($logoPath));
            $logoUrl = $logoExists
                ? asset($logoPath) . '?v=' . urlencode($logoVer)
                : null;

            return [
                'short_name'   => $shortName,
                'full_name'    => $fullName,
                'display_name' => $shortName . ' — ' . $instansi,
                'tagline'      => (string) ($rows['tagline_aplikasi'] ?? $defaults['tagline']),
                'instansi'     => $instansi,
                'yayasan'      => (string) ($rows['nama_yayasan'] ?? ''),
                'alamat'       => (string) ($rows['alamat_instansi'] ?? ''),
                'telepon'      => (string) ($rows['telepon_instansi'] ?? ''),
                'email'        => (string) ($rows['email_instansi'] ?? ''),
                'kota_cetak'   => (string) ($rows['kota_cetak'] ?? ''),
                'app_path'     => (string) ($rows['app_path'] ?? $defaults['app_path']),
                'logo_path'    => $logoExists ? $logoPath : null,
                'logo_url'     => $logoUrl,
                'logo_version' => $logoVer,
            ];
        });
    }

    public function update(array $data, ?UploadedFile $logoFile = null): array
    {
        $map = [
            'singkatan_aplikasi' => $data['singkatan_aplikasi'] ?? null,
            'nama_aplikasi'      => $data['nama_aplikasi'] ?? null,
            'tagline_aplikasi'   => $data['tagline_aplikasi'] ?? null,
            'nama_instansi'      => $data['nama_instansi'] ?? null,
            'nama_yayasan'       => $data['nama_yayasan'] ?? null,
            'alamat_instansi'    => $data['alamat_instansi'] ?? null,
            'telepon_instansi'   => $data['telepon_instansi'] ?? null,
            'email_instansi'     => $data['email_instansi'] ?? null,
            'kota_cetak'         => $data['kota_cetak'] ?? null,
        ];

        foreach ($map as $key => $value) {
            if ($value !== null) {
                Pengaturan::query()->updateOrCreate(
                    ['kunci' => $key],
                    ['nilai' => trim((string) $value)]
                );
            }
        }

        if ($logoFile instanceof UploadedFile) {
            $dir = public_path('uploads/branding');
            if (!File::isDirectory($dir)) {
                File::makeDirectory($dir, 0755, true);
            }
            $ext = strtolower($logoFile->getClientOriginalExtension() ?: 'png');
            $filename = 'logo-' . date('YmdHis') . '.' . $ext;
            $logoFile->move($dir, $filename);

            $relPath = 'uploads/branding/' . $filename;
            $nextVer = (string) (((int) (Pengaturan::query()->where('kunci', 'logo_version')->value('nilai') ?? 1)) + 1);

            Pengaturan::query()->updateOrCreate(['kunci' => 'logo_aplikasi'], ['nilai' => $relPath]);
            Pengaturan::query()->updateOrCreate(['kunci' => 'logo_version'], ['nilai' => $nextVer]);
        }

        $this->clearCache();

        return $this->get();
    }

    public function clearCache(): void
    {
        Cache::forget(self::CACHE_KEY);
    }
}
