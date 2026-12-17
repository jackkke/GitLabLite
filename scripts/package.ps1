param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $SkipBuild) {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed"
    }
}

$portableDir = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $portableDir | Out-Null
$exe = Join-Path $root "target\release\gitlab-lite.exe"
if (-not (Test-Path $exe)) {
    throw "Release executable not found at $exe"
}
$portableArchive = Join-Path $portableDir "gitlab-lite-windows-portable.zip"
Compress-Archive -Path $exe -DestinationPath $portableArchive -Force
Write-Host "Portable archive: $portableArchive"

cargo packager --release --formats nsis,msi
if ($LASTEXITCODE -ne 0) {
    throw "cargo packager failed"
}

Write-Host "Installers are under $(Join-Path $root 'bundle')"
