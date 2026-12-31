# SPDX-License-Identifier: GPL-2.0-only
# Packages a clean Universal GPU Unlock release archive directly from git HEAD,
# honoring .gitattributes (export-ignore) and guaranteeing gitignored local/dev
# files (REDDIT_POST.md, scratch/, *.obj, build dirs) are excluded.
param(
    [string]$OutPath,
    [string]$Prefix = '',
    [switch]$AllowDirty,
    [switch]$WorkingTree,
    [switch]$SkipPythonChecks,
    [switch]$RequireSigned,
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
    $first = [regex]::Match($source, '(?m)^#define GU_VERSION_TAG +"([^"]+)"\r?$')
    if ($first.Groups[1].Value -cne $Tag) { throw 'Package version is unreadable for the v3.0.4 updater.' }
}

$firmwareVer = if ((Get-Content -LiteralPath (Join-Path $repoRoot 'bin\version.h') -Raw) -match 'GU_VERSION_TAG\s+"([^"]+)"') { $matches[1] } else { throw 'Missing firmware version' }
$ver = if ((Get-Content -LiteralPath (Join-Path $repoRoot 'src\win\Cargo.toml') -Raw) -match '(?m)^version\s*=\s*"([^"]+)"') { 'v' + $matches[1] } else { throw 'Missing Windows version' }

if ($ver -notmatch '^v[0-9]{1,6}\.[0-9]{1,6}\.[0-9]{1,6}(-test\.[0-9]{1,3})?$') { throw 'Expected a stable Windows package version.' }
if ($ver -cne $firmwareVer) { throw 'Windows and firmware release versions must match.' }
if (-not $OutPath) {
    $OutPath = Join-Path $repoRoot ("Universal_GPU_Unlock_${ver}.zip")
}

if ($Prefix -and [IO.Path]::GetFileName($OutPath) -eq "Universal_GPU_Unlock_$ver.zip") {
    throw 'The Windows updater requires a release ZIP without a folder prefix.'
}

$stagingZip = $null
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

    if ($SkipPythonChecks) {
        Write-Warning 'Python documentation and hardware checks explicitly skipped.'
    } else {
        $pyCmd = Get-Command python -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if (!$pyCmd) { throw 'Python is required for release checks.' }
        $probe = & $pyCmd.Source -B -c "print('GU_PYTHON_OK')"
        if ($LASTEXITCODE -ne 0 -or $probe -ne 'GU_PYTHON_OK') { throw 'Python is unavailable for release checks.' }
        foreach ($test in 'check_device_id_sync.py','check_docs.py') {
            & $pyCmd.Source -B -X utf8 (Join-Path $repoRoot "tests\$test")
            if ($LASTEXITCODE -ne 0) { throw "$test failed (exit=$LASTEXITCODE)" }
        }
    }
    if ($RequireSigned) {
        # The app checks the pinned signer and signed bytes, including for self-signed EFI images.
        # PowerShell only waits for a window program if its output goes into a pipe.
        $validation = & (Join-Path $repoRoot 'Universal-GPU-Unlock.exe') --check-package | Out-String
        if ($LASTEXITCODE -ne 0 -or !($validation | ConvertFrom-Json).ok) { throw "Local package validation failed: $validation" }
        $cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new((Join-Path $repoRoot 'AdaUnlock_SecureBoot.cer'))
        foreach ($file in 'bin\BOOTX64.EFI','bin\AdaUnlockDxe.efi') {
            $sig = Get-AuthenticodeSignature -FilePath (Join-Path $repoRoot $file)
            if ($sig.SignerCertificate.Thumbprint -ne $cert.Thumbprint -or $sig.Status -notin 'Valid','NotTrusted','UnknownError') {
                throw "Unexpected EFI signature: $file ($($sig.Status))"
            }
            Write-Output "EFI_SIGNER=$file $($cert.Thumbprint) WINDOWS_TRUST=$($sig.Status)"
        }
    }

    # Both programs come from Build-Gpu-Unlock-Cli.ps1. A plain "cargo build" writes the folders of this PC into them.
    foreach ($program in 'Universal-GPU-Unlock.exe', 'bin\gpu-unlock.exe', 'bin\BOOTX64.EFI', 'bin\AdaUnlockDxe.efi') {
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
    $destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutPath)
    $stagingZip = "$destination.$([Guid]::NewGuid().ToString('N')).tmp"
    $OutPath = $stagingZip
    if ($WorkingTree) {
        # Only tracked files and the named additions for this version. Never include a local log or config.
        $tracked = @(git -c core.quotepath=false ls-files)
        if ($LASTEXITCODE -ne 0) { throw 'git ls-files failed' }
        $new = 'src/win/src/app/history.rs','docs/hardware.json','docs/HARDWARE.md','docs/WINDOWS_3.1.md','tests/check_legacy_update.py'
        $files = @($tracked + $new | Sort-Object -Unique | Where-Object { $_ -notmatch $forbiddenEntries })
        Add-Type -AssemblyName System.IO.Compression
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        # Check parent directories too. export-ignore on a directory omits its subtree.
        $paths = @($files | ForEach-Object {
            $path = $_
            while ($path) {
                $path
                if (!$path.Contains('/')) { break }
                $path = $path.Substring(0,$path.LastIndexOf('/'))
            }
        } | Sort-Object -Unique)
        $attrs = @($paths | git -c core.quotepath=false check-attr --stdin export-ignore)
        if ($LASTEXITCODE -ne 0 -or $attrs.Count -ne $paths.Count) { throw 'git check-attr failed' }
        $excluded = @{}
        foreach ($attr in $attrs) {
            if ($attr -match '^(.+): export-ignore: set$') { $excluded[$matches[1]] = $true }
        }
        $local = [System.IO.Compression.ZipFile]::Open($OutPath, [System.IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($name in $files) {
                $path = $name
                while (!$excluded[$path] -and $path.Contains('/')) { $path = $path.Substring(0,$path.LastIndexOf('/')) }
                if ($excluded[$path]) { continue }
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
        if ($RequireSigned) {
            foreach ($binary in 'Universal-GPU-Unlock.exe','bin/gpu-unlock.exe','bin/BOOTX64.EFI','bin/AdaUnlockDxe.efi') {
                $part = $check.GetEntry($zipPrefix + $binary)
                if (!$part) { throw "Missing program in ZIP: $binary" }
                $stream = $part.Open()
                try { $actual = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash } finally { $stream.Dispose() }
                if ($actual -ne (Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash) { throw "Mismatched program in ZIP: $binary" }
            }
        }
        foreach ($docName in $documents) {
            $hashes = foreach ($part in @($docName, ('bin/' + $docName))) {
                $item = $check.GetEntry($zipPrefix + $part)
                if (!$item) { throw "Missing document: $part" }
                $stream = $item.Open()
                try { (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash } finally { $stream.Dispose() }
            }
            if ($hashes.Count -ne 2 -or $hashes[0] -ne $hashes[1]) { throw "ZIP documentation mismatch: $docName" }
        }
    } finally { $check.Dispose() }
    Write-Output 'DOCUMENT_COPIES=OK'
    $hash = (Get-FileHash -LiteralPath $OutPath -Algorithm SHA256).Hash
    [IO.File]::WriteAllText("$OutPath.sha256", ($hash.ToLowerInvariant() + '  ' + [IO.Path]::GetFileName($destination) + [Environment]::NewLine), [Text.Encoding]::ASCII)
    [IO.File]::Move($OutPath, $destination)
    try { [IO.File]::Move("$OutPath.sha256", "$destination.sha256") }
    catch {
        [IO.File]::Move($destination, $stagingZip)
        throw
    }
    $OutPath = $destination
    $sizeMb = [math]::Round(((Get-Item -LiteralPath $OutPath).Length / 1MB), 2)
    Write-Output "RELEASE_ZIP=$OutPath"
    Write-Output "VERSION=$ver ENTRIES=$($entries.Count) SIZE_MB=$sizeMb SHA256=$hash"
} finally {
    if ($stagingZip) {
        Remove-Item -LiteralPath $stagingZip, "$stagingZip.sha256" -Force -ErrorAction SilentlyContinue
    }
    Pop-Location
}
