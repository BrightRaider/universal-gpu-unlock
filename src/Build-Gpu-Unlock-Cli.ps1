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
    throw 'cargo.exe not found. Install Rust MSVC toolchain (rustup) to build the Windows programs.'
}

$srcWin = Join-Path $PSScriptRoot 'win'
$repoRoot = Split-Path -Parent $PSScriptRoot
$cargo = Find-CargoExe
$cargoArgsBase = @('--locked')
if ($Offline) { $cargoArgsBase += '--offline' }

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$prevEncodedFlags = $env:CARGO_ENCODED_RUSTFLAGS
$remapFlags = @(
    "--remap-path-prefix=$repoRoot=/gu-repo",
    "--remap-path-prefix=$cargoHome=/cargo"
)
if ($env:USERPROFILE) {
    $remapFlags += "--remap-path-prefix=$($env:USERPROFILE)=/user"
}
$remapFlags += @('-C', 'link-arg=/PDBALTPATH:%_PDB%')
$env:CARGO_ENCODED_RUSTFLAGS = ($remapFlags -join [char]0x1f)

Push-Location -LiteralPath $srcWin
try {
    if (-not $SkipTests) {
        Write-Output 'Running Rust unit tests (src\win)...'
        & $cargo test @cargoArgsBase
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit code $LASTEXITCODE" }
    }

    Write-Output 'Building gpu-unlock.exe and Universal-GPU-Unlock.exe...'
    & $cargo build --release @cargoArgsBase
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed with exit code $LASTEXITCODE" }

    # The program with the window is in the main folder, the one for the command line in bin.
    foreach ($place in 'bin\gpu-unlock.exe', 'Universal-GPU-Unlock.exe') {
        $name = Split-Path -Leaf $place
        $builtExe = Join-Path $srcWin "target\release\$name"
        if (-not (Test-Path -LiteralPath $builtExe -PathType Leaf)) { throw "Expected release binary missing: $builtExe" }

        $rawAscii = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($builtExe))
        if ($env:USERNAME -and $env:USERNAME.Length -ge 3 -and $rawAscii -match [regex]::Escape("Users\$($env:USERNAME)")) {
            throw "Privacy check failed: local username path leaked into $builtExe"
        }
        if ($name -eq 'gpu-unlock.exe') {
            $version = & $builtExe --version
            if ($LASTEXITCODE -ne 0) { throw 'Built binary failed --version smoke check.' }
        } else {
            $version = (Get-Item -LiteralPath $builtExe).VersionInfo.ProductVersion
        }
        Write-Output "Built: $builtExe ($version)"

        if (-not $NoCopyToBin) {
            $target = Join-Path $repoRoot $place
            $null = New-Item -ItemType Directory -Path (Split-Path -Parent $target) -Force
            Copy-Item -LiteralPath $builtExe -Destination $target -Force
            $hash = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash
            Write-Output "Staged: $target ($((Get-Item -LiteralPath $target).Length) bytes, SHA256=$hash)"
        }
    }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $prevEncodedFlags
    Pop-Location
}
