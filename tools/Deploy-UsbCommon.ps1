# SPDX-License-Identifier: GPL-2.0-only
# Common USB Deployment Module for Universal GPU Unlock

function Get-GuUsbTarget([string]$Drive) {
    if ($Drive.Trim() -notmatch '^([A-Za-z]):?\\?$') {
        throw 'Enter a single USB drive letter.'
    }
    $letter = $Matches[1].ToUpperInvariant()
    $partition = Get-Partition -DriveLetter $letter -ErrorAction Stop
    $disk = Get-Disk -Number $partition.DiskNumber -ErrorAction Stop
    $volume = Get-Volume -Partition $partition -ErrorAction Stop
    $diskId = if ($disk.UniqueId) { $disk.UniqueId } else { $disk.Path }
    if ($disk.BusType -ne 'USB' -or $disk.IsBoot -or $disk.IsSystem -or $disk.IsReadOnly -or
        $partition.IsBoot -or $partition.IsSystem -or -not $diskId -or -not $volume) {
        throw "Drive ${letter}: must be on a writable USB disk that is separate from Windows startup."
    }
    [pscustomobject]@{
        Root = "${letter}:\"
        Partition = $partition
        Volume = $volume
        Identity = "$diskId|$($partition.Offset)|$($partition.Size)"
    }
}

# The single source of the version is src/version.h. Returns 'unknown' if it is missing.
function Get-GuVersion([string]$RepoRoot) {
    $versionH = Join-Path $RepoRoot 'src\version.h'
    if (Test-Path -LiteralPath $versionH) {
        if ((Get-Content -LiteralPath $versionH -Raw) -match '#define\s+GU_VERSION_TAG\s+"([^"]+)"') {
            return $matches[1]
        }
    }
    return 'unknown'
}

# The single source of supported GPUs is src/gpu_device_ids.h, the same list the
# bootloader is built from. Returns a hashtable keyed by the lower-case 4-digit
# device ID, each value @{ Arch = 'Ada'|'Ampere'|'Turing'; Family = 'AD102'...; Name = ... }.
# Name is only set when the header comment names exactly one card for that ID.
function Get-GuSupportedGpuIds([string]$RepoRoot) {
    $table = @{}
    $header = Join-Path $RepoRoot 'src\gpu_device_ids.h'
    if (-not (Test-Path -LiteralPath $header)) { return $table }
    $arch = $null
    foreach ($line in Get-Content -LiteralPath $header) {
        if ($line -match '#define\s+GU_(ADA|AMPERE|TURING)_DEVICE_IDS') {
            $arch = @{ ADA = 'Ada'; AMPERE = 'Ampere'; TURING = 'Turing' }[$matches[1]]
        }
        if (-not $arch) { continue }
        $ids = @([regex]::Matches($line, 'X\(0x([0-9A-Fa-f]{4})U\)') | ForEach-Object { $_.Groups[1].Value.ToLowerInvariant() })
        $comment = if ($line -match '/\*\s*(.*?)\s*\*/') { $matches[1] } else { '' }
        $family = if ($comment -match '\(((?:AD|GA|TU)\d{3})\)') { $matches[1] } else { @{ Ada = 'AD10x'; Ampere = 'GA10x'; Turing = 'TU10x' }[$arch] }
        foreach ($id in $ids) {
            $name = if ($ids.Count -eq 1 -and $comment -and $comment -notmatch ',') { ($comment -replace '\s*\([^)]*\)\s*$', '') } else { $null }
            $table[$id] = @{ Arch = $arch; Family = $family; Name = $name }
        }
        if (-not $line.TrimEnd().EndsWith('\')) { $arch = $null }
    }
    return $table
}

function Test-GuSafeRemovableDisk($Disk) {
    if (-not $Disk) { return $false }
    $diskId = if ($Disk.UniqueId) { $Disk.UniqueId } else { $Disk.Path }
    if (-not $diskId) { return $false }
    if ($Disk.BusType -ne 'USB') { return $false }
    if ($Disk.IsBoot -or $Disk.IsSystem -or $Disk.IsReadOnly -or $Disk.IsOffline) { return $false }
    if ($Disk.PSObject.Properties['IsClustered'] -and $Disk.IsClustered) { return $false }
    return $true
}

function Get-GuUsbDiskPartitionsSummary($Partitions) {
    $all = @($Partitions | Where-Object { $_ } | Sort-Object PartitionNumber)
    $data = @($all | Where-Object {
        $type = [string]$_.Type
        $size = [int64]$_.Size
        -not ($type -eq 'Reserved' -or ($type -eq 'Unknown' -and $size -lt 16MB))
    })
    $lines = foreach ($p in $all) {
        $letter = if ($p.DriveLetter) { "$($p.DriveLetter):" } else { 'no letter' }
        $type = if ($p.Type) { [string]$p.Type } else { 'Unknown' }
        $sizeGB = [math]::Round([int64]$p.Size / 1GB, 1)
        $volLabel = ''
        $fs = ''
        if ($p.PSObject.Properties['FileSystemLabel'] -and $p.FileSystemLabel) { $volLabel = "$($p.FileSystemLabel), " }
        if ($p.PSObject.Properties['FileSystem'] -and $p.FileSystem) { $fs = "$($p.FileSystem), " }
        "#$($p.PartitionNumber) ($letter, ${volLabel}${fs}$type, $sizeGB GB)"
    }
    [pscustomobject]@{
        AllPartitions     = $all
        DataPartitions    = $data
        TotalCount        = $all.Count
        DataCount         = $data.Count
        PartitionListText = if ($lines.Count) { $lines -join '; ' } else { 'none' }
    }
}

function Test-GuDiskLooksExternalDrive($Disk) {
    if (-not $Disk) { return $false }
    $media = if ($Disk.PSObject.Properties['MediaType']) { [string]$Disk.MediaType } else { '' }
    if ($media -in 'HDD', 'SSD') { return $true }
    if ([int64]$Disk.Size -gt 256GB) { return $true }
    return $false
}

function Get-GuUsbSplitPlan($Disk, [int]$BootSizeMB = 1024, $Partitions = $null) {
    if (-not (Test-GuSafeRemovableDisk $Disk)) {
        throw 'Target disk must be a writable, online, removable USB disk separate from Windows startup.'
    }
    $sizeBytes = [int64]$Disk.Size
    if ($sizeBytes -le 32GB) {
        throw 'Splitting is only needed for USB sticks larger than 32 GB.'
    }
    $bootBytes = [int64]$BootSizeMB * 1MB
    if ($BootSizeMB -lt 256 -or $BootSizeMB -gt 8192) {
        throw 'Boot partition size must be between 256 MB and 8192 MB.'
    }
    if ($sizeBytes -lt ($bootBytes + 512MB)) {
        throw 'USB stick is too small for a boot partition plus a data partition.'
    }
    $summary = $null
    if ($null -ne $Partitions) {
        $summary = Get-GuUsbDiskPartitionsSummary $Partitions
        if ($summary.DataCount -gt 1) {
            throw "Refusing to wipe Disk #$($Disk.Number): it has $($summary.DataCount) data partitions ($($summary.PartitionListText))."
        }
    }
    $media = if ($Disk.PSObject.Properties['MediaType'] -and $Disk.MediaType) { [string]$Disk.MediaType } else { 'Unspecified' }
    $diskId = if ($Disk.UniqueId) { [string]$Disk.UniqueId } else { [string]$Disk.Path }
    [pscustomobject]@{
        DiskNumber             = [int]$Disk.Number
        DiskIdentity           = $diskId
        TotalBytes             = $sizeBytes
        TotalGB                = [math]::Round($sizeBytes / 1GB, 1)
        MediaType              = $media
        LooksLikeExternalDrive = (Test-GuDiskLooksExternalDrive $Disk)
        PartitionCount         = if ($summary) { $summary.TotalCount } else { 0 }
        DataPartitionCount     = if ($summary) { $summary.DataCount } else { 0 }
        PartitionListText      = if ($summary) { $summary.PartitionListText } else { '' }
        PartitionStyle         = 'GPT'
        BootSizeMB             = $BootSizeMB
        BootFileSystem         = 'FAT32'
        BootLabel              = 'GPU_UNLOCK'
        DataFileSystem         = 'exFAT'
        DataLabel              = 'USB_DATA'
        ApproxDataGB           = [math]::Round(($sizeBytes - $bootBytes) / 1GB, 1)
    }
}

function Get-GuUsbRestorePlan($Disk) {
    if (-not (Test-GuSafeRemovableDisk $Disk)) {
        throw 'Target disk must be a writable, online, removable USB disk separate from Windows startup.'
    }
    $sizeBytes = [int64]$Disk.Size
    if ($sizeBytes -lt 64MB) {
        throw 'USB stick is too small to restore.'
    }
    $diskId = if ($Disk.UniqueId) { [string]$Disk.UniqueId } else { [string]$Disk.Path }
    $style = if ($sizeBytes -gt 2TB) { 'GPT' } else { 'MBR' }
    [pscustomobject]@{
        DiskNumber      = [int]$Disk.Number
        DiskIdentity    = $diskId
        TotalBytes      = $sizeBytes
        TotalGB         = [math]::Round($sizeBytes / 1GB, 1)
        PartitionStyle  = $style
        FileSystem      = 'exFAT'
        Label           = 'USB_DRIVE'
        UseMaximumSize  = $true
    }
}

# Everything the Dashboard, Setup, and Benchmark need on the USB drive under tools\.
function Get-GuUsbToolFiles {
    return @(
        'quick_check.py',
        'gpu_dashboard.py',
        'dashboard_i18n.py',
        'gu_benchmark.py',
        'gu_boot_logs.py',
        'gu_cli.py',
        'gu_config.py',
        'gu_gpu.py',
        'gu_idle_guard.py',
        'gu_system_info.py',
        'gu_tuning.py',
        'Deploy-UsbCommon.ps1',
        'Setup-AdaUnlock.ps1',
        'Update-USB.bat',
        'Create-Unlock-Partition.bat',
        'Create-Unlock-Partition.ps1',
        'Setup-FastResume.bat',
        'Export-Boot-Log.ps1',
        'Toggle-Turing-GSP.bat',
        'Toggle-Turing-GSP.ps1',
        'Toggle-Sleep-Button.bat',
        'Toggle-Sleep-Button.ps1',
        'Toggle-DXE-Bypass.bat',
        'Toggle-DXE-Bypass.ps1',
        'Restore-USB-Stick.bat',
        'Restore-USB-Stick.ps1',
        'Undo-Everything.ps1',
        'Update-Release.ps1',
        'compare_run_logs.py',
        'brightraider-logo-24.png',
        'brightraider.ico'
    )
}

# Shared Windows Pre-Flight check for BIOS CSM (blocker if ON) and Resizable BAR (optional tuning).
function Show-GuCsmAndRebarPreFlight {
    param(
        [scriptblock]$OnLog = $null
    )
    function _Emit($Text, $Color = 'Gray') {
        if ($OnLog) { & $OnLog $Text $Color }
        elseif ($Color) { Write-Host $Text -ForegroundColor $Color }
        else { Write-Host $Text }
    }

    # 1. BIOS CSM / Firmware Mode check
    $fwMode = $null
    if ($env:firmware_type -eq 'UEFI') { $fwMode = 'UEFI' }
    elseif ($env:firmware_type -eq 'Legacy') { $fwMode = 'Legacy' }
    if (-not $fwMode) {
        try {
            $peFw = (Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control' -Name PEFirmwareType -ErrorAction SilentlyContinue).PEFirmwareType
            if ($peFw -eq 2) { $fwMode = 'UEFI' }
            elseif ($peFw -eq 1) { $fwMode = 'Legacy' }
        } catch { }
    }
    if (-not $fwMode) {
        try {
            $null = Confirm-SecureBootUEFI -ErrorAction Stop
            $fwMode = 'UEFI'
        } catch {
            if ($_.Exception.Message -match 'not supported on this platform') { $fwMode = 'Legacy' }
        }
    }

    if ($fwMode -eq 'UEFI') {
        _Emit "  [OK] BIOS CSM: Disabled (Pure UEFI mode)." "Green"
    } elseif ($fwMode -eq 'Legacy') {
        _Emit "  [!] BLOCKER - BIOS CSM: ENABLED (Legacy BIOS detected)!" "Red"
        _Emit "      Set BIOS CSM = [Disabled] before booting USB (CSM blocks/breaks unlock with Code 43)." "Red"
    } else {
        _Emit "  [i] BIOS CSM: Could not read via Windows (UEFI menu still checks live before unlock)." "Yellow"
    }

    # 2. Resizable BAR (ReBAR) check via nvidia-smi (strictly optional performance check)
    $nvSmi = (Get-Command nvidia-smi -ErrorAction SilentlyContinue).Source
    if (-not $nvSmi) {
        foreach ($cand in @("$env:ProgramFiles\NVIDIA Corporation\NVSMI\nvidia-smi.exe", "$env:SystemRoot\System32\nvidia-smi.exe")) {
            if (Test-Path -LiteralPath $cand) { $nvSmi = $cand; break }
        }
    }
    if (-not $nvSmi) {
        _Emit "  [i] Resizable BAR: nvidia-smi not found (optional check skipped — does not stop unlock)." "DarkGray"
    } else {
        try {
            $gpuLines = & $nvSmi --query-gpu=index,name --format=csv,noheader 2>$null
            foreach ($gl in $gpuLines) {
                if ($gl -notmatch '^\s*(\d+)\s*,\s*(.+?)\s*$') { continue }
                $idx = $matches[1]
                $gName = $matches[2].Trim()
            $isGtx16 = ($gName -match '(?i)\bgtx\s*16\d{2}\b|\b16(?:30|50|60)\b')
            $memOut = (& $nvSmi -i $idx -q -d MEMORY 2>$null) -join "`n"
            $bar1 = if ($memOut -match 'BAR1 Memory Usage[\s\S]*?Total\s*:\s*(\d+)\s*MiB') { [int]$matches[1] } else { $null }
            $fb   = if ($memOut -match 'FB Memory Usage[\s\S]*?Total\s*:\s*(\d+)\s*MiB') { [int]$matches[1] } else { $null }
            if ($null -eq $bar1) {
                _Emit "  [i] Resizable BAR ($gName): Unavailable (optional check only — does not stop unlock)." "DarkGray"
                continue
            }
            $rebarOn = ($bar1 -gt 1024) -or ($null -ne $fb -and $bar1 -ge $fb)
            if ($rebarOn) {
                $fbTxt = if ($null -ne $fb) { " / VRAM: ${fb} MiB" } else { "" }
                _Emit "  [OK] Resizable BAR ($gName): ENABLED (BAR1: ${bar1} MiB${fbTxt})." "Green"
            } elseif ($isGtx16) {
                _Emit "  [i] Resizable BAR ($gName): Unsupported natively (${bar1} MiB, Turing GTX 16xx) — bypassed cleanly." "Cyan"
            } else {
                _Emit "  [i] Resizable BAR ($gName): DISABLED (BAR1: ${bar1} MiB restricted)." "Yellow"
                _Emit "      Optional tuning only: unlike BIOS CSM, disabled ReBAR does NOT stop or interrupt the unlock." "Cyan"
                _Emit "      Tip: Enable 'Above 4G Decoding' + 'Re-Size BAR Support' in BIOS for extra AI & gaming speed." "DarkCyan"
            }
        }
        } catch {
            _Emit "  [i] Resizable BAR: Check skipped ($($_.Exception.Message)) — does not stop unlock." "DarkGray"
        }
    }

    # 3. Stickless [I] Upgrade Preflight via gpu-unlock.exe (best-effort)
    try {
        $repoRoot = Split-Path -Parent $PSScriptRoot
        $cliExe = Join-Path $repoRoot 'bin\gpu-unlock.exe'
        if (Test-Path -LiteralPath $cliExe) {
            $preJson = & $cliExe preflight --json 2>$null
            if ($preJson) {
                $pre = ($preJson -join "`n") | ConvertFrom-Json -ErrorAction Stop
                $st = $pre.stickless_status
                if ($st) {
                    if ($st.status -eq 'reinstall_via_remove_recommended') {
                        _Emit "  [!] Stickless [I] Upgrade Check: CLEAN RE-INSTALL RECOMMENDED ($($st.active_binary))" "Yellow"
                        _Emit "      Action: After booting this USB, run [R] -> reboot -> [I] (legacy slots or assets differ)." "Yellow"
                    } elseif ($st.status -eq 'installed_not_in_driver_order') {
                        _Emit "  [!] Stickless [I] Upgrade Check: AdaUnlockDxe.efi is installed but NOT in DriverOrder (disabled, e.g. after a failed unlock)." "Yellow"
                        _Emit "      Action: After booting this USB, press [I] to enable it again, or [R] to remove it." "Yellow"
                    } elseif ($st.status -eq 'in_place_ok') {
                        _Emit "  [i] Stickless [I] Upgrade Check: Update available - direct in-place [I] OK after USB boot." "Cyan"
                    } elseif ($st.status -eq 'up_to_date') {
                        _Emit "  [OK] Stickless [I] Upgrade Check: Installed AdaUnlockDxe.efi matches current package." "Green"
                    }
                }
            }
        }
    } catch { }
}

function Get-GuDeploymentFiles([string]$RepoRoot, [string]$Version) {
    $files = [ordered]@{
        'EFI\Drivers\AdaUnlockDxe.efi' = 'bin\AdaUnlockDxe.efi'
        'EFI\BOOT\AdaUnlockDxe.efi' = 'bin\AdaUnlockDxe.efi'
        'bin\gpu-unlock.exe' = 'bin\gpu-unlock.exe'
        'bin\gpu-unlock-start.exe' = 'bin\gpu-unlock-start.exe'
        'Setup.bat' = 'Setup.bat'
        'Launch-Dashboard.bat' = 'Launch-Dashboard.bat'
        'Check-GPU-Unlock.bat' = 'Check-GPU-Unlock.bat'
        'AdaUnlock_SecureBoot.cer' = 'AdaUnlock_SecureBoot.cer'
        'src\version.h' = 'src\version.h'
        'src\gpu_device_ids.h' = 'src\gpu_device_ids.h'
        'src\profile.c' = 'src\profile.c'
    }
    foreach ($name in Get-GuUsbToolFiles) { $files["tools\$name"] = "tools\$name" }

    $expected = @{}
    $profiles = Get-Content -LiteralPath (Join-Path $RepoRoot 'src\profile.c') -Raw -ErrorAction Stop
    $entries = [regex]::Matches($profiles, 'L"\\\\([A-Z0-9-]+)\\\\([^"]+)",\s*"[^"]+",\s*"([0-9a-f]{64})",\s*(\d+)')
    $expectedAssetLines = [regex]::Matches($profiles, '"gpu-unlock/[^"]+"').Count
    if ($entries.Count -lt 1 -or $entries.Count -ne $expectedAssetLines) {
        throw "Could not read all firmware asset entries from src\profile.c ($($entries.Count)/$expectedAssetLines)."
    }
    foreach ($entry in $entries) {
        $folder = $entry.Groups[1].Value
        $name = $entry.Groups[2].Value
        $destination = "$folder\$name"
        $asset = "assets\$destination"
        if ($asset -eq 'assets\GA102-ASSETS\gsp_ga10x.bin' -and
            -not (Test-Path -LiteralPath (Join-Path $RepoRoot $asset) -PathType Leaf)) {
            $asset = 'assets\AD102-ASSETS\gsp_ga10x.bin'
        }
        $files[$destination] = $asset
        $expected[$destination] = @{ Hash = $entry.Groups[3].Value; Size = [long]$entry.Groups[4].Value }
    }
    # Replace the boot entry point only after the other files have been verified.
    $files['EFI\BOOT\BOOTX64.EFI'] = 'bin\BOOTX64.EFI'

    foreach ($destination in $files.Keys) {
        $source = Join-Path $RepoRoot $files[$destination]
        $item = Get-Item -LiteralPath $source -ErrorAction Stop
        if ($item.PSIsContainer -or $item.Length -eq 0) { throw "Invalid source file: $source" }
        $hash = (Get-FileHash -LiteralPath $source -Algorithm SHA256 -ErrorAction Stop).Hash
        if ($expected.ContainsKey($destination) -and
            ($item.Length -ne $expected[$destination].Size -or $hash -ne $expected[$destination].Hash)) {
            throw "Firmware asset failed integrity verification: $source"
        }
        if ($source -like '*.efi') {
            $image = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($source))
            if ($Version -eq 'unknown' -or -not $image.Contains($Version)) {
                throw "EFI version does not match $Version in $source. Build the matching EFI files first."
            }
        }
        [pscustomobject]@{ Source = $source; Destination = $destination; Hash = $hash }
    }
}

function Deploy-UniversalToUsb {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$Drive,

        [Parameter(Mandatory = $true)]
        [string]$RepoRoot,

        [bool]$HideS3 = $false,

        [string]$AppVersion = '',
        [string]$TargetIdentity,

        [scriptblock]$OnLog = $null
    )

    function Emit-Log([string]$Message, [string]$Color = "") {
        if ($OnLog) {
            & $OnLog $Message $Color
        }
    }

    if (-not $AppVersion) { $AppVersion = Get-GuVersion $RepoRoot }

    $ErrorActionPreference = 'Stop'
    $manifest = @(Get-GuDeploymentFiles $RepoRoot $AppVersion)
    $target = Get-GuUsbTarget $Drive
    if ($TargetIdentity -and $target.Identity -ne $TargetIdentity) { throw 'The selected USB drive changed.' }
    if ($target.Volume.FileSystem -ne 'FAT32') { throw 'UEFI deployment requires a FAT32 target.' }
    $driveRoot = $target.Root
    $targetBootDir = Join-Path $driveRoot 'EFI\BOOT'

    foreach ($file in $manifest) {
        $destination = Join-Path $driveRoot $file.Destination
        $destDir = Split-Path -Parent $destination
        if ($destDir -and -not (Test-Path -LiteralPath $destDir -PathType Container)) {
            New-Item -ItemType Directory -Path $destDir -Force | Out-Null
        }
        $staged = "$destination.gu-new"
        try {
            Copy-Item -LiteralPath $file.Source -Destination $staged -Force
            if ((Get-FileHash -LiteralPath $staged -Algorithm SHA256).Hash -ne $file.Hash) {
                throw "USB copy failed integrity verification: $destination"
            }
            Move-Item -LiteralPath $staged -Destination $destination -Force
        } finally {
            if (Test-Path -LiteralPath $staged) { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
        }
    }
    $assetsCopied = @($manifest | Where-Object Destination -like '*-ASSETS\*').Count
    Emit-Log "  [OK] Verified $($manifest.Count) files on $driveRoot." 'Green'

    # Handle S3 Menu Option
    $hideS3Cfg = Join-Path $targetBootDir "hide_s3.cfg"
    if ($HideS3) {
        Set-Content -LiteralPath $hideS3Cfg -Value "HIDE_S3=1" -Encoding ascii
        Emit-Log "  [OK] Bootloader configured to hide S3: [U/I/R/S] menu active." "Green"
    } else {
        if (Test-Path -LiteralPath $hideS3Cfg) { Remove-Item -LiteralPath $hideS3Cfg -Force }
        Emit-Log "  [OK] Bootloader configured with full options: [U/P/I/R/S] menu active." "Green"
    }

    # Sync UEFI Boot Menu Language Preset (en / zh / de)
    $bootLang = $null
    try {
        $cfgPath = Join-Path $env:LOCALAPPDATA "UniversalGpuUnlock\config.json"
        if (Test-Path -LiteralPath $cfgPath) {
            $cfgObj = Get-Content -LiteralPath $cfgPath -Raw -Encoding UTF8 | ConvertFrom-Json
            if ($cfgObj -and $cfgObj.ui -and $cfgObj.ui.language) {
                $rawLang = ([string]$cfgObj.ui.language).Trim().ToLowerInvariant()
                if ($rawLang -match '^zh') { $bootLang = 'zh' }
                elseif ($rawLang -match '^de') { $bootLang = 'de' }
                elseif ($rawLang -match '^en') { $bootLang = 'en' }
            }
        }
    } catch { }
    if (-not $bootLang) {
        try {
            $lcid = [System.Globalization.CultureInfo]::CurrentUICulture.LCID -band 0x3ff
            if ($lcid -eq 0x04) { $bootLang = 'zh' }
            elseif ($lcid -eq 0x07) { $bootLang = 'de' }
            else { $bootLang = 'en' }
        } catch {
            $bootLang = 'en'
        }
    }
    Set-Content -LiteralPath (Join-Path $targetBootDir "lang.cfg") -Value $bootLang -Encoding ascii
    Emit-Log "  [OK] Boot menu language preset set to '$bootLang' (switch anytime with [L] at boot)." "Green"

    # 4. Write USB README
    $pLine = if ($HideS3) { "" } else { "   - [P] Like U, but the card also stays unlocked after sleep mode`r`n" }
    $readmeContent = @"
# UNIVERSAL GPU UNLOCK $AppVersion - USB stick

## Start from this stick
1. Restart the PC and press the boot menu key again and again: F8 (ASUS), F11 (MSI, ASRock), F12 (Gigabyte).
2. Choose the entry with 'USB'.
3. Press a key in the menu:
   - [U] Unlock once (until you switch the PC off)
$pLine   - [I] Always unlock automatically, without the stick (type INSTALL and press Enter)
   - [R] Remove the automatic unlock (type REMOVE and press Enter)
   - [S] Start Windows normally, without unlocking
4. In Windows, double-click Check-GPU-Unlock.bat to see if it worked.

Help with pictures: https://brightraider.github.io/universal-gpu-unlock/
"@
    Set-Content -LiteralPath (Join-Path $driveRoot "README-USB.txt") -Value $readmeContent -Encoding utf8

    return [pscustomobject]@{
        Drive        = $driveRoot
        BootEfi      = (Join-Path $targetBootDir "BOOTX64.EFI")
        AssetsCopied = $assetsCopied
        Status       = "Universal 1-Click Deployment Complete! Bootloader and assets staged."
        IsProbe      = $false
        ProfileMode  = "Universal"
        RequiresBoot = $false
    }
}
