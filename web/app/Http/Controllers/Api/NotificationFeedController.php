<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;

class NotificationFeedController extends Controller
{
    public function feed(Request $request): JsonResponse
    {
        $afterId = (int) $request->query('after_id', 0);
        $limit   = min(max((int) $request->query('limit', 20), 1), 50);

        $items = DB::table('notifikasi_aktivitas')
            ->when($afterId > 0, fn ($q) => $q->where('id', '>', $afterId))
            ->orderByDesc('id')
            ->limit($limit)
            ->get();

        $latestId = (int) (DB::table('notifikasi_aktivitas')->max('id') ?? 0);

        return response()->json([
            'status'      => 'success',
            'latest_id'   => $latestId,
            'server_time' => now()->format('Y-m-d H:i:s'),
            'items'       => $items,
        ]);
    }
}
