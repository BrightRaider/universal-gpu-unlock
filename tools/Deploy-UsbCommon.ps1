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
        'Create-Unlock-Partition.ps1',
        'Export-Boot-Log.ps1',
        'Restore-USB-Stick.ps1',
        'Undo-Everything.ps1',
        'Update-Release.ps1',
        'compare_run_logs.py',
        'brightraider-logo-24.png',
        'brightraider.ico'
    )
}
