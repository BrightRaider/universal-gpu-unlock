# SPDX-License-Identifier: GPL-2.0-only
param(
    [switch]$Offline,
    [switch]$SkipTests,
    [switch]$NoCopyToBin
)
$ErrorActionPreference = 'Stop'

function Find-CargoExe {
    $cmd = Get-Command cargo.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $fallback = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path -LiteralPath $fallback -PathType Leaf) { return $fallback }
    throw 'cargo.exe not found. Install Rust MSVC toolchain (rustup) to build gpu-unlock.exe.'
}

$srcWin = Join-Path $PSScriptRoot 'win'
$repoRoot = Split-Path -Parent $PSScriptRoot
$cargo = Find-CargoExe
$cargoArgsBase = @('--locked')
if ($Offline) { $cargoArgsBase += '--offline' }

Push-Location -LiteralPath $srcWin
try {
    if (-not $SkipTests) {
        Write-Output 'Running Rust unit tests (src\win)...'
        & $cargo test @cargoArgsBase
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit code $LASTEXITCODE" }
    }

    Write-Output 'Building release binary gpu-unlock.exe...'
    & $cargo build --release @cargoArgsBase
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed with exit code $LASTEXITCODE" }

    $builtExe = Join-Path $srcWin 'target\release\gpu-unlock.exe'
    if (-not (Test-Path -LiteralPath $builtExe -PathType Leaf)) {
        throw "Expected release binary missing: $builtExe"
    }

    $verOut = & $builtExe --version
    if ($LASTEXITCODE -ne 0) { throw "Built binary failed --version smoke check." }
    Write-Output "Built: $builtExe ($verOut)"

    if (-not $NoCopyToBin) {
        $binDir = Join-Path $repoRoot 'bin'
        if (-not (Test-Path -LiteralPath $binDir -PathType Container)) {
            New-Item -ItemType Directory -Path $binDir -Force | Out-Null
        }
        $dstExe = Join-Path $binDir 'gpu-unlock.exe'
        Copy-Item -LiteralPath $builtExe -Destination $dstExe -Force
        $hash = (Get-FileHash -LiteralPath $dstExe -Algorithm SHA256).Hash
        $bytes = (Get-Item -LiteralPath $dstExe).Length
        Write-Output "Staged: $dstExe ($bytes bytes, SHA256=$hash)"
    }
} finally {
    Pop-Location
}
