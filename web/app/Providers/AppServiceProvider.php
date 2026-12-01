<?php

namespace App\Providers;

use App\Services\BrandingService;
use Illuminate\Support\Facades\Blade;
use Illuminate\Support\Facades\View;
use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->singleton(BrandingService::class);
    }

    public function boot(): void
    {
        View::composer('*', function ($view): void {
            $view->with('branding', app(BrandingService::class)->get());
        });

        Blade::directive('rupiah', function (string $expression): string {
            return "<?php echo 'Rp ' . number_format((float) ($expression), 0, ',', '.'); ?>";
        });
    }
}
