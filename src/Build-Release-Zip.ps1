# SPDX-License-Identifier: GPL-2.0-only
# Packages a clean Universal GPU Unlock release archive directly from git HEAD,
# honoring .gitattributes (export-ignore) and guaranteeing gitignored local/dev
# files (REDDIT_POST.md, scratch/, *.obj, build dirs) are excluded.
param(
    [string]$OutPath,
    [string]$Prefix = '',
    [switch]$AllowDirty,
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
. (Join-Path $repoRoot 'tools\Deploy-UsbCommon.ps1')

$ver = Get-GuVersion -RepoRoot $repoRoot
if (-not $ver -or $ver -eq 'unknown') {
    throw "Could not resolve version from src\version.h"
}

if (-not $OutPath) {
    $OutPath = Join-Path $repoRoot ("Universal_GPU_Unlock_${ver}.zip")
}

Push-Location -LiteralPath $repoRoot
try {
    if (-not $AllowDirty) {
        $dirty = git status -s --untracked-files=no
        if ($LASTEXITCODE -ne 0) { throw "git status failed" }
        if ($dirty) {
            throw "Working tree has uncommitted tracked changes. Commit first or pass -AllowDirty.`n$dirty"
        }
    }

    # Verify bin/ binaries and co-located docs match root before archiving
    foreach ($binFile in @('bin\BOOTX64.EFI', 'bin\AdaUnlockDxe.efi', 'bin\gpu-unlock.exe', 'bin\gpu-unlock-start.exe')) {
        if (-not (Test-Path -LiteralPath $binFile)) { throw "Missing binary: $binFile" }
        $hit = Select-String -Path $binFile -Pattern ([regex]::Escape($ver)) -Quiet
        # The small starter prints nothing, so its version is only in the file properties.
        if (-not $hit) { $hit = ('v' + (Get-Item -LiteralPath $binFile).VersionInfo.ProductVersion) -eq $ver }
        if (-not $hit) { throw "$binFile does not contain version string '$ver'" }
    }
    foreach ($pair in @(
        @('README.md', 'bin\README.md'),
        @('DOCUMENTATION.md', 'bin\DOCUMENTATION.md'),
        @('CHANGELOG.md', 'bin\CHANGELOG.md'),
        @('src\version.h', 'bin\version.h')
    )) {
        $h1 = (Get-FileHash -LiteralPath $pair[0] -Algorithm SHA256).Hash
        $h2 = (Get-FileHash -LiteralPath $pair[1] -Algorithm SHA256).Hash
        if ($h1 -ne $h2) { throw "Co-located copy out of sync: $($pair[0]) != $($pair[1])" }
    }

    $plainVer = $ver.TrimStart('v')
    $cargoVer = if ((Get-Content -LiteralPath 'src\win\Cargo.toml' -Raw) -match '(?m)^version\s*=\s*"([^"]+)"') { $matches[1] } else { '' }
    if ($cargoVer -ne $plainVer) { throw "src\win\Cargo.toml version '$cargoVer' does not match src\version.h '$plainVer'" }
    $pagesVer = if ((Get-Content -LiteralPath 'docs\index.html' -Raw) -match 'var VERSION="([^"]+)"') { $matches[1] } else { '' }
    if ($pagesVer -ne $plainVer) { throw "docs\index.html VERSION '$pagesVer' does not match src\version.h '$plainVer'" }

    $pyCmd = Get-Command python -ErrorAction SilentlyContinue
    if ($pyCmd) {
        $null = & $pyCmd.Source -c "import sys" 2>$null
        if ($LASTEXITCODE -eq 0) {
            & $pyCmd.Source (Join-Path $repoRoot 'tests\check_device_id_sync.py')
            if ($LASTEXITCODE -ne 0) { throw "tests\check_device_id_sync.py failed (exit=$LASTEXITCODE)" }
            & $pyCmd.Source (Join-Path $repoRoot 'tests\check_docs.py')
            if ($LASTEXITCODE -ne 0) { throw "tests\check_docs.py failed (exit=$LASTEXITCODE)" }
        }
    }

    if ($DryRun) {
        Write-Output "DRY_RUN=OK VERSION=$ver TARGET=$OutPath"
        return
    }

    $outDir = Split-Path -Parent $OutPath
    if ($outDir) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
    if (Test-Path -LiteralPath $OutPath) { Remove-Item -LiteralPath $OutPath -Force }

    $archiveArgs = @('archive', '--format=zip', '--worktree-attributes')
    if ($Prefix) {
        $normPrefix = $Prefix.TrimEnd('/') + '/'
        $archiveArgs += "--prefix=$normPrefix"
    }
    $archiveArgs += @('-o', $OutPath, 'HEAD')

    & git @archiveArgs
    if ($LASTEXITCODE -ne 0) { throw "git archive failed with exit code $LASTEXITCODE" }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::OpenRead($OutPath)
    try {
        $entries = @($zip.Entries | ForEach-Object { $_.FullName })
    } finally {
        $zip.Dispose()
    }

    $forbidden = @($entries | Where-Object {
        $_ -match '(^|/)(REDDIT_POST\.md|HANDOFF\.md|\.gitignore|\.gitattributes|scratch/|Boot-Logs/|__pycache__/|src/win/target/|\.github/|.*\.obj$|.*\.o$|.*\.tmp$|.*\.pyc$|.*\.zip$)'
    })
    if ($forbidden.Count -gt 0) {
        Remove-Item -LiteralPath $OutPath -Force -ErrorAction SilentlyContinue
        throw ("Forbidden dev/meta entries found in release ZIP: " + ($forbidden -join ', '))
    }

    $hash = (Get-FileHash -LiteralPath $OutPath -Algorithm SHA256).Hash
    $sizeMb = [math]::Round(((Get-Item -LiteralPath $OutPath).Length / 1MB), 2)
    Write-Output "RELEASE_ZIP=$OutPath"
    Write-Output "VERSION=$ver ENTRIES=$($entries.Count) SIZE_MB=$sizeMb SHA256=$hash"
} finally {
    Pop-Location
}
