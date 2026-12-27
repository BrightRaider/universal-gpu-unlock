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

# The first path in a program that names a user folder of the PC it was built on, or nothing.
# Rust writes its texts as UTF-8, Windows wants UTF-16, and that can start at an even or an odd byte.
# Run-WindowsHostTests.ps1 loads this function from here.
function Find-UserFolder([byte[]]$Bytes) {
    if (-not $Bytes) { return }
    $unicode = [Text.Encoding]::Unicode
    foreach ($text in [Text.Encoding]::UTF8.GetString($Bytes), $unicode.GetString($Bytes), $unicode.GetString($Bytes, 1, $Bytes.Length - 1)) {
        # A name can have dots, hyphens and spaces, but not at its start.
        if ($text -match '(?i)[\\/]Users[\\/]+(?!(Public|Default|All Users)[\\/])[\p{L}\p{N}_][\p{L}\p{N}_ .\-]{0,63}[\\/]') { return $matches[0] }
    }
}

# What must never be in the archive.
$forbiddenEntries = '(^|/)(REDDIT_POST\.md|HANDOFF\.md|docs/v[^/]*_launch_drafts\.md|\.gitignore|\.gitattributes|scratch/|Boot-Logs/|__pycache__/|src/win/target/|\.github/|.*\.obj$|.*\.o$|.*\.tmp$|.*\.pyc$|.*\.zip$)'

$ver = if ((Get-Content -LiteralPath (Join-Path $repoRoot 'src\version.h') -Raw) -match 'GU_VERSION_TAG\s+"([^"]+)"') { $matches[1] } else { throw 'Could not resolve version from src\version.h' }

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
    foreach ($binFile in @('bin\BOOTX64.EFI', 'bin\AdaUnlockDxe.efi', 'bin\gpu-unlock.exe', 'Universal-GPU-Unlock.exe')) {
        if (-not (Test-Path -LiteralPath $binFile)) { throw "Missing binary: $binFile" }
        $hit = Select-String -Path $binFile -Pattern ([regex]::Escape($ver)) -Quiet
        if (-not $hit) { throw "$binFile does not contain version string '$ver'" }
    }
    foreach ($docName in @('README.md', 'DOCUMENTATION.md', 'CHANGELOG.md')) {
        Copy-Item -LiteralPath $docName -Destination (Join-Path 'bin' $docName) -Force
    }
    $vh1 = (Get-FileHash -LiteralPath 'src\version.h' -Algorithm SHA256).Hash
    $vh2 = (Get-FileHash -LiteralPath 'bin\version.h' -Algorithm SHA256).Hash
    if ($vh1 -ne $vh2) { throw "Co-located copy out of sync: src\version.h != bin\version.h" }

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

    # Both programs come from Build-Gpu-Unlock-Cli.ps1. A plain "cargo build" writes the folders of this PC into them.
    foreach ($program in 'Universal-GPU-Unlock.exe', 'bin\gpu-unlock.exe') {
        $folder = Find-UserFolder ([IO.File]::ReadAllBytes((Join-Path $repoRoot $program)))
        if ($folder) { throw "$program contains the folder of a user ('$folder'). Build it with src\Build-Gpu-Unlock-Cli.ps1." }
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

    # Windows PowerShell 5.1 needs both: ZipArchiveMode lives in the first one.
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::Open($OutPath, [System.IO.Compression.ZipArchiveMode]::Update)
    try {
        $zipPrefix = if ($Prefix) { $Prefix.TrimEnd('/') + '/' } else { '' }
        foreach ($docName in @('README.md', 'DOCUMENTATION.md', 'CHANGELOG.md')) {
            $entryName = "${zipPrefix}bin/$docName"
            if (-not $zip.GetEntry($entryName)) {
                [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, (Join-Path $repoRoot $docName), $entryName, [System.IO.Compression.CompressionLevel]::Optimal)
            }
        }
        $entries = @($zip.Entries | ForEach-Object { $_.FullName })
    } finally {
        $zip.Dispose()
    }

    $forbidden = @($entries | Where-Object { $_ -match $forbiddenEntries })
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
