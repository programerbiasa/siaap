<?php

return [
    /*
    |--------------------------------------------------------------------------
    | Versi Aplikasi Web & Konfigurasi Pembaruan GitHub
    |--------------------------------------------------------------------------
    | Aplikasi Web Admin mengecek GitHub Releases dan bertindak sebagai proxy
    | mirror lokal bagi aplikasi Xojo Desktop (Xojo Desktop dilarang online).
    */
    'version_file' => base_path('version.json'),

    'default_github_repo'        => env('SIAAP_GITHUB_REPO', 'programerbiasa/siaap'),
    'default_web_tag_prefix'     => env('SIAAP_WEB_TAG_PREFIX', 'web-v'),
    'default_desktop_tag_prefix' => env('SIAAP_DESKTOP_TAG_PREFIX', 'desktop-v'),

    'desktop_storage_dir' => storage_path('app/desktop-updates'),
    'web_staging_dir'     => storage_path('app/web-updates'),

    // Folder/berkas produksi yang tidak boleh pernah tertimpa saat Web auto-update
    'web_update_protected_paths' => [
        '.env',
        '.env.backup',
        'config.local.ini',
        'storage',
        'bootstrap/cache',
        'public/uploads',
    ],
];
