# SPDX-License-Identifier: GPL-2.0-only
# Packages a clean Universal GPU Unlock release archive directly from git HEAD,
# honoring .gitattributes (export-ignore) and guaranteeing gitignored local/dev
# files (REDDIT_POST.md, scratch/, *.obj, build dirs) are excluded.
param(
    [string]$OutPath,
    [string]$Prefix = '',
    [switch]$AllowDirty,
    [switch]$WorkingTree,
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

# v3.0.4 reads the first raw "#define GU_VERSION_TAG " line as the Windows
# release tag. Keep the archived C definitions and both on-disk files intact.
function Test-WindowsPackageVersion($Archive, [string]$Root, [string]$Tag, [string]$FirmwareTag) {
    $entry = $Archive.GetEntry($Root + 'src/version.h')
    $raw = $Archive.GetEntry($Root + 'bin/version.h')
    if (-not $entry -or -not $raw) { throw 'Both headers must be present in the ZIP.' }
    $encoding = [Text.UTF8Encoding]::new($false, $true)
    $read = {
        param($item)
        $reader = [IO.StreamReader]::new($item.Open(), $encoding)
        try { $reader.ReadToEnd() } finally { $reader.Dispose() }
    }
    $original = & $read $raw
    $source = & $read $entry
    if ($source -cne $original) { throw 'The two archived firmware headers differ.' }
    if ($Tag -cne $FirmwareTag) { throw 'Windows and firmware release versions must match.' }
    $written = & $read $entry
    $first = [regex]::Match($written, '(?m)^#define GU_VERSION_TAG +"([^"]+)"\r?$')
    if ($first.Groups[1].Value -cne $Tag) { throw 'Package version is unreadable for the v3.0.4 updater.' }
    if ($written -cne $original) { throw 'Firmware header mismatch.' }
}

$firmwareVer = if ((Get-Content -LiteralPath (Join-Path $repoRoot 'bin\version.h') -Raw) -match 'GU_VERSION_TAG\s+"([^"]+)"') { $matches[1] } else { throw 'Missing firmware version' }
$ver = if ((Get-Content -LiteralPath (Join-Path $repoRoot 'src\win\Cargo.toml') -Raw) -match '(?m)^version\s*=\s*"([^"]+)"') { 'v' + $matches[1] } else { throw 'Missing Windows version' }

if ($ver -notmatch '^v[0-9]{1,6}\.[0-9]{1,6}\.[0-9]{1,6}$') { throw 'Expected a stable Windows package version.' }
if ($ver -cne $firmwareVer) { throw 'Windows and firmware release versions must match.' }
if (-not $OutPath) {
    $OutPath = Join-Path $repoRoot ("Universal_GPU_Unlock_${ver}.zip")
}

if ($Prefix -and [IO.Path]::GetFileName($OutPath) -eq "Universal_GPU_Unlock_$ver.zip") {
    throw 'The Windows updater requires a release ZIP without a folder prefix.'
}

Push-Location -LiteralPath $repoRoot
try {
    if ($AllowDirty -and -not ($WorkingTree -or $DryRun)) {
        throw 'Use -WorkingTree for a local build with uncommitted changes.'
    }
    if (-not ($AllowDirty -or $WorkingTree)) {
        $dirty = git status -s --untracked-files=no
        if ($LASTEXITCODE -ne 0) { throw "git status failed" }
        if ($dirty) {
            throw "Working tree has uncommitted tracked changes. Commit first or pass -AllowDirty.`n$dirty"
        }
    }

    # Verify bin/ binaries and co-located docs match root before archiving
    foreach ($binFile in @('bin\BOOTX64.EFI', 'bin\AdaUnlockDxe.efi', 'bin\gpu-unlock.exe', 'Universal-GPU-Unlock.exe')) {
        if (-not (Test-Path -LiteralPath $binFile)) { throw "Missing binary: $binFile" }
        $expected = if ($binFile -like '*.efi') { $firmwareVer } else { $ver }
        $hit = Select-String -Path $binFile -Pattern ([regex]::Escape($expected)) -Quiet
        if (-not $hit) { throw "$binFile does not contain version string '$expected'" }
    }
    $vh1 = (Get-FileHash -LiteralPath 'src\version.h' -Algorithm SHA256).Hash
    $vh2 = (Get-FileHash -LiteralPath 'bin\version.h' -Algorithm SHA256).Hash
    if ($vh1 -ne $vh2) { throw "Co-located copy out of sync: src\version.h != bin\version.h" }

    $plainVer = $ver.TrimStart('v')
    $pagesVer = if ((Get-Content -LiteralPath 'docs\index.html' -Raw) -match 'var VERSION="([^"]+)"') { $matches[1] } else { '' }
    if ($pagesVer -ne $plainVer) { throw "docs\index.html VERSION '$pagesVer' does not match Cargo.toml '$plainVer'" }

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
    if ((Test-Path -LiteralPath $OutPath) -or (Test-Path -LiteralPath "$OutPath.sha256")) {
        throw "The output already exists. Choose a new -OutPath."
    }
    # Refresh the ignored local copies only on actual builds. A dry run is read-only.
    $documents = @('README.md', 'DOCUMENTATION.md', 'CHANGELOG.md')
    foreach ($docName in $documents) {
        $src = Join-Path $repoRoot $docName
        $dst = Join-Path $repoRoot "bin\$docName"
        if (Test-Path -LiteralPath $dst) {
            $item = Get-Item -LiteralPath $dst
            if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw "Unexpected documentation target: $dst"
            }
        }
        Copy-Item -LiteralPath $src -Destination $dst -Force
        if ((Get-FileHash -LiteralPath $src).Hash -ne (Get-FileHash -LiteralPath $dst).Hash) {
            throw "Local documentation mismatch: $docName"
        }
    }
    if ($WorkingTree) {
        # Only tracked files and the named additions for this version. Never include a local log or config.
        $tracked = @(git -c core.quotepath=false ls-files)
        if ($LASTEXITCODE -ne 0) { throw 'git ls-files failed' }
        $new = 'src/win/src/app/history.rs','docs/hardware.json','docs/HARDWARE.md','docs/WINDOWS_3.1.md','tests/check_legacy_update.py'
        $files = @($tracked + $new | Sort-Object -Unique | Where-Object { $_ -notmatch $forbiddenEntries })
        Add-Type -AssemblyName System.IO.Compression
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $local = [System.IO.Compression.ZipFile]::Open($OutPath, [System.IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($name in $files) {
                $entry = if ($Prefix) { $Prefix.TrimEnd('/') + '/' + $name } else { $name }
                [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($local, (Join-Path $repoRoot $name), $entry, [System.IO.Compression.CompressionLevel]::Optimal)
            }
        } finally { $local.Dispose() }
    } else {
        $archiveArgs = @('archive', '--format=zip', '--worktree-attributes')
        if ($Prefix) {
            $normPrefix = $Prefix.TrimEnd('/') + '/'
            $archiveArgs += "--prefix=$normPrefix"
        }
        $archiveArgs += @('-o', $OutPath, 'HEAD')
        & git @archiveArgs
        if ($LASTEXITCODE -ne 0) { throw "git archive failed with exit code $LASTEXITCODE" }
    }

    # Windows PowerShell 5.1 needs both: ZipArchiveMode lives in the first one.
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::Open($OutPath, [System.IO.Compression.ZipArchiveMode]::Update)
    try {
        $zipPrefix = if ($Prefix) { $Prefix.TrimEnd('/') + '/' } else { '' }
        Test-WindowsPackageVersion $zip $zipPrefix $ver $firmwareVer
        # Clone each archived root entry byte-for-byte, including its line endings.
        foreach ($docName in $documents) {
            $original = $zip.GetEntry($zipPrefix + $docName)
            if (-not $original) { throw "Missing document in ZIP: $docName" }
            $name = $zipPrefix + 'bin/' + $docName
            $duplicate = $zip.GetEntry($name)
            if ($duplicate) { $duplicate.Delete() }
            $copy = $zip.CreateEntry($name, [System.IO.Compression.CompressionLevel]::Optimal)
            $inputStream = $original.Open()
            try {
                $outputStream = $copy.Open()
                try { $inputStream.CopyTo($outputStream) } finally { $outputStream.Dispose() }
            } finally { $inputStream.Dispose() }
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

    # Verify the finished ZIP on disk, before publishing a checksum for it.
    $check = [System.IO.Compression.ZipFile]::OpenRead($OutPath)
    try {
        foreach ($docName in $documents) {
            $hashes = foreach ($part in @($docName, ('bin/' + $docName))) {
                $stream = $check.GetEntry($zipPrefix + $part).Open()
                try { (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash } finally { $stream.Dispose() }
            }
            if ($hashes.Count -ne 2 -or $hashes[0] -ne $hashes[1]) { throw "ZIP documentation mismatch: $docName" }
        }
    } finally { $check.Dispose() }
    Write-Output 'DOCUMENT_COPIES=OK'
    $hash = (Get-FileHash -LiteralPath $OutPath -Algorithm SHA256).Hash
    [IO.File]::WriteAllText("$OutPath.sha256", ($hash.ToLowerInvariant() + '  ' + [IO.Path]::GetFileName($OutPath) + [Environment]::NewLine), [Text.Encoding]::ASCII)
    $sizeMb = [math]::Round(((Get-Item -LiteralPath $OutPath).Length / 1MB), 2)
    Write-Output "RELEASE_ZIP=$OutPath"
    Write-Output "VERSION=$ver ENTRIES=$($entries.Count) SIZE_MB=$sizeMb SHA256=$hash"
} finally {
    Pop-Location
}
