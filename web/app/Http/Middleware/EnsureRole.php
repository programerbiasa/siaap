<?php

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

class EnsureRole
{
    public function handle(Request $request, Closure $next, string ...$roles): Response
    {
        $user = $request->user();

        if (!$user || !$user->is_active) {
            return redirect()->route('login')->with('error', 'Silakan masuk terlebih dahulu.');
        }

        if (!empty($roles) && !$user->hasAnyRole($roles)) {
            if ($request->expectsJson()) {
                return response()->json([
                    'status'  => 'error',
                    'message' => 'Akses ditolak untuk peran Anda.',
                ], 403);
            }

            return redirect()->route('dashboard')->with('error', 'Akses ditolak! Peran Anda tidak memiliki izin pada menu tersebut.');
        }

        return $next($request);
    }
}
