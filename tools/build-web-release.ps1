param(
    [Parameter(Mandatory = $true)]
    [string]$Version
)

$ErrorActionPreference = 'Stop'
$RootDir = Split-Path -Parent $PSScriptRoot
$WebDir  = Join-Path $RootDir 'web'
$DistDir = Join-Path $RootDir 'dist'
$StageDir = Join-Path $DistDir "_stage_web_$Version"
$ZipPath  = Join-Path $DistDir "siaap-web-v$Version.zip"

Write-Host "Mempersiapkan paket rilis Web SIAAP v$Version..." -ForegroundColor Cyan

Push-Location $WebDir
try {
    npm run build

    $versionPayload = @{
        version  = $Version
        channel  = 'stable'
        built_at = (Get-Date).ToString('o')
    } | ConvertTo-Json
    Set-Content -Path (Join-Path $WebDir 'version.json') -Value $versionPayload -Encoding UTF8
} finally {
    Pop-Location
}

if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
if (-not (Test-Path $DistDir)) { New-Item -ItemType Directory -Path $DistDir | Out-Null }
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }

New-Item -ItemType Directory -Path $StageDir | Out-Null

# Salin folder Laravel tanpa data rahasia/lokal/cache/node_modules
$excludeDirs = @(
    (Join-Path $WebDir 'node_modules'),
    (Join-Path $WebDir '.git'),
    (Join-Path $WebDir 'tests'),
    (Join-Path $WebDir 'storage'),
    (Join-Path $WebDir 'public\uploads')
)
$excludeFiles = @('.env', '.env.*', 'config.local.ini', '*.sqlite', '*.log')

robocopy $WebDir $StageDir /E /XD $excludeDirs /XF $excludeFiles /NFL /NDL /NJH /NJS | Out-Null
if ($LASTEXITCODE -ge 8) {
    throw "Robocopy gagal dengan kode $LASTEXITCODE"
}

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
Remove-Item $StageDir -Recurse -Force

Write-Host "Selesai! Paket rilis siap diunggah ke GitHub Release (tag web-v$Version):" -ForegroundColor Green
Write-Host $ZipPath
