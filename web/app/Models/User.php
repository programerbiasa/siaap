<?php

namespace App\Models;

use Illuminate\Database\Eloquent\SoftDeletes;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Str;

class User extends Authenticatable
{
    use Notifiable, SoftDeletes;

    protected $table = 'users';

    public const ROLE_LABELS = [
        'superadmin'    => 'SuperAdmin',
        'admin_tu'      => 'Admin TU',
        'kepsek'        => 'Kepsek',
        'ketua_yayasan' => 'Ketua Yayasan',
    ];

    protected $fillable = [
        'uuid',
        'username',
        'password',
        'pin_hash',
        'nama_lengkap',
        'nip_niy',
        'jabatan',
        'role',
        'is_default_signatory',
        'is_active',
        'active_session_token',
        'active_device_name',
        'last_active_at',
    ];

    protected $hidden = [
        'password',
        'pin_hash',
        'active_session_token',
    ];

    protected function casts(): array
    {
        return [
            'password'             => 'hashed',
            'is_default_signatory' => 'boolean',
            'is_active'            => 'boolean',
            'last_active_at'       => 'datetime',
        ];
    }

    protected static function booted(): void
    {
        static::creating(function (self $user): void {
            if (empty($user->uuid)) {
                $user->uuid = (string) Str::uuid();
            }
        });
    }

    public function roleLabel(): string
    {
        return self::ROLE_LABELS[$this->role] ?? $this->role;
    }

    public function hasAnyRole(array $roles): bool
    {
        return in_array($this->role, $roles, true);
    }

    public function isOperator(): bool
    {
        return $this->hasAnyRole(['superadmin', 'admin_tu']);
    }

    public function isPimpinan(): bool
    {
        return $this->hasAnyRole(['kepsek', 'ketua_yayasan', 'superadmin']);
    }
}
