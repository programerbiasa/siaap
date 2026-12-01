<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

class Pengaturan extends Model
{
    protected $table = 'pengaturan';
    protected $primaryKey = 'kunci';
    public $incrementing = false;
    protected $keyType = 'string';

    public const CREATED_AT = null;

    protected $fillable = [
        'kunci',
        'nilai',
        'keterangan',
    ];
}
