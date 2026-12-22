# Universal GPU Unlock - Dedicated Internal 512 MB Partition Creator
# Author: BrightRaider
# SPDX-License-Identifier: GPL-2.0-only

[CmdletBinding()]
param(
    [ValidatePattern('^[A-Za-z]:?$')]
    [string]$TargetDrive = $null,
    [switch]$Hidden,
    [switch]$NonInteractive,
    # Called by the setup, which goes on by itself afterwards.
    [switch]$FromSetup
)

# All texts are in Setup-AdaUnlock.ps1 (English, German, Chinese).
. (Join-Path $PSScriptRoot 'Setup-AdaUnlock.ps1') -LoadOnly

function Stop-GuPartition([int]$Code) {
    Write-Host ''
    if (-not $NonInteractive -and -not $FromSetup) { $null = Read-Host "  $(Get-GuText 'bye')" }
    exit $Code
}

# 1. Require Administrator Privileges
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "  $(Get-GuText 'admin')" -ForegroundColor Cyan
    $cmd = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    if ($TargetDrive) { $cmd += " -TargetDrive `"$TargetDrive`"" }
    if ($Hidden) { $cmd += " -Hidden" }
    if ($NonInteractive) { $cmd += " -NonInteractive" }
    try {
        $proc = Start-Process powershell.exe -ArgumentList $cmd -Verb RunAs -PassThru -Wait -ErrorAction Stop
        exit $proc.ExitCode
    }
    catch {
        Write-Host "  $(Get-GuText 'stopped')" -ForegroundColor Yellow
        Stop-GuPartition 0
    }
}

if ($FromSetup) {
    Write-Host "  $(Get-GuText 'int_why')"
} else {
    Clear-Host
    Write-Host ('=' * 74) -ForegroundColor DarkGray
    Write-Host "  $(Get-GuText 'p_title')" -ForegroundColor White
    Write-Host ('=' * 74) -ForegroundColor DarkGray
    Write-Host ''
    Write-Host "  $(Get-GuText 'p_why')"
}
Write-Host "  $(Get-GuText 'p_how')"
Write-Host ''

# 2. Check for an existing GPU_UNLOCK partition
$existing = @(Get-GuUnlockPartition)[0]
if ($existing) {
    Write-Host "  $(Get-GuText 'p_exists' ([math]::Round($existing.Partition.Size / 1MB)))" -ForegroundColor Green
    Stop-GuPartition 0
}

# 3. Drives that can give up 512 MB, the best one first
$sorted = @(Get-GuShrinkCandidates)
if ($sorted.Count -eq 0) {
    Write-Host "  $(Get-GuText 'p_none')" -ForegroundColor Yellow
    if (-not $NonInteractive -and (Read-Host "  $(Get-GuText 'p_disk_ask')") -match '^[yYjJ]') { Start-Process diskmgmt.msc }
    exit 1
}

if (-not $NonInteractive) {
    Write-Host "  $(Get-GuText 'p_list')" -ForegroundColor Cyan
    for ($i = 0; $i -lt $sorted.Count; $i++) {
        $c = $sorted[$i]
        $tag = if ($c.IsSystemDrive) { Get-GuText 'p_windows' } elseif ($i -eq 0) { Get-GuText 'p_best' } else { '' }
        Write-Host "    [$($i+1)] $(Get-GuText 'p_item' $c.DriveLetter, $c.Label, $c.FreeGb, $c.TotalGb, $c.DiskName) $tag"
    }
    Write-Host "    [M] $(Get-GuText 'p_disk')" -ForegroundColor Gray
    Write-Host "    [Q] $(Get-GuText 'p_quit')" -ForegroundColor Gray
    Write-Host ''
}

$selectedCandidate = $null

if ($TargetDrive) {
    $match = $sorted | Where-Object { $_.DriveLetter -eq $TargetDrive.TrimEnd(':') } | Select-Object -First 1
    if ($match) { $selectedCandidate = $match }
}

if (-not $selectedCandidate -and -not $NonInteractive) {
    $choice = Read-Host "  $(Get-GuText 'p_ask')"
    if ($choice -match '^[qQ]') {
        Write-Host "  $(Get-GuText 'stopped')" -ForegroundColor Yellow
        Stop-GuPartition 0
    }
    if ($choice -match '^[mM]') {
        Start-Process diskmgmt.msc
        exit 0
    }
    if ($choice -match '^\d+$' -and [int]$choice -ge 1 -and [int]$choice -le $sorted.Count) {
        $selectedCandidate = $sorted[[int]$choice - 1]
    }
}

if (-not $selectedCandidate) {
    Write-Host "  $(Get-GuText 'p_bad')" -ForegroundColor Red
    Stop-GuPartition 1
}

Write-Host ""
Write-Host "  $(Get-GuText 'p_plan' $selectedCandidate.DriveLetter)" -ForegroundColor Yellow
Write-Host ''

if (-not $NonInteractive) {
    $confirm = Read-Host "  $(Get-GuText 'p_go')"
    if ($confirm -notmatch '^[yYjJ]') {
        Write-Host "  $(Get-GuText 'stopped')" -ForegroundColor Yellow
        Stop-GuPartition 0
    }
}

# Revalidate the selected disk and partition after operator confirmation.
$shrinkBytes = 512MB
$diskNum = $selectedCandidate.DiskNumber
$partitionNum = $selectedCandidate.PartitionNumber
$hiddenSelected = [bool]$Hidden
if (-not $Hidden -and -not $NonInteractive) {
    $hiddenSelected = (Read-Host "  $(Get-GuText 'p_hide')") -notmatch '^[nN]'
}

$created = $null
$newPart = $null
$shrunk = $null
$shrinkVerified = $false
$existingGuids = @()
$formatSuccess = $false
$hiddenApplied = $false
try {
    $disk = Get-Disk -Number $diskNum -ErrorAction Stop
    $source = Get-Partition -DiskNumber $diskNum -PartitionNumber $partitionNum -ErrorAction Stop
    if ($disk.UniqueId -ne $selectedCandidate.DiskId -or $source.Guid -ne $selectedCandidate.PartitionGuid -or
        $source.Size -ne $selectedCandidate.CurrentPartSize) {
        throw 'The disk or partition changed after selection.'
    }

    # New-Partition can refuse an offset that is not on a 1 MB boundary, so give up the odd rest too.
    $targetSize = $source.Size - $shrinkBytes - (($source.Offset + $source.Size) % 1MB)
    $supported = Get-PartitionSupportedSize -InputObject $source -ErrorAction Stop
    if ($targetSize -lt $supported.SizeMin) {
        throw 'The selected partition cannot be shrunk by 512 MB.'
    }

    $existingGuids = @(Get-Partition -DiskNumber $diskNum -ErrorAction Stop | ForEach-Object Guid)
    Resize-Partition -InputObject $source -Size $targetSize -ErrorAction Stop
    $shrunk = Get-Partition -DiskNumber $diskNum -PartitionNumber $partitionNum -ErrorAction Stop
    if ($shrunk.Guid -ne $source.Guid -or $shrunk.Size -ne $targetSize -or
        (Get-Disk -Number $diskNum -ErrorAction Stop).UniqueId -ne $selectedCandidate.DiskId) {
        throw 'The shrink result could not be verified.'
    }
    $shrinkVerified = $true

    $offset = $shrunk.Offset + $shrunk.Size
    $created = New-Partition -InputObject $disk -Offset $offset -Size $shrinkBytes -ErrorAction Stop
    $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $created.PartitionNumber -ErrorAction Stop
    $offsetAligned = ($newPart.Offset -ge $offset) -and (($newPart.Offset - $offset) -lt 1MB)
    if (-not $newPart.Guid -or $newPart.Guid -ne $created.Guid -or $newPart.Guid -in $existingGuids -or
        -not $offsetAligned -or $newPart.Size -ne $shrinkBytes -or $newPart.IsBoot -or $newPart.IsSystem -or
        (Get-Disk -Number $diskNum -ErrorAction Stop).UniqueId -ne $selectedCandidate.DiskId) {
        throw 'The newly created partition could not be verified.'
    }

    $formatted = Format-Volume -Partition $newPart -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false -ErrorAction Stop
    if ($formatted.FileSystem -ne 'FAT32' -or $formatted.FileSystemLabel -ne 'GPU_UNLOCK') {
        throw 'The formatted volume could not be verified.'
    }
    $formatSuccess = $true
    if ($hiddenSelected) {
        Set-Partition -InputObject $newPart -NoDefaultDriveLetter $true -ErrorAction Stop
        $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $newPart.PartitionNumber -ErrorAction Stop
        if ($newPart.DriveLetter) {
            Remove-PartitionAccessPath -InputObject $newPart -AccessPath "$($newPart.DriveLetter):\" -ErrorAction Stop
        }
        $hiddenApplied = $true
    } elseif (-not $newPart.DriveLetter) {
        Add-PartitionAccessPath -InputObject $newPart -AssignDriveLetter -ErrorAction Stop
        $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $newPart.PartitionNumber -ErrorAction Stop
    }
} catch {
    if (-not $formatSuccess) {
        $rmTarget = $newPart
        if (-not $rmTarget -and $created -and $created.Guid -and ($created.Guid -notin $existingGuids)) {
            try { $rmTarget = Get-Partition -DiskNumber $diskNum -ErrorAction Stop | Where-Object { $_.Guid -eq $created.Guid } | Select-Object -First 1 } catch {}
        }
        if ($rmTarget -and -not $rmTarget.IsBoot -and -not $rmTarget.IsSystem -and $rmTarget.Guid -and ($rmTarget.Guid -notin $existingGuids)) {
            try { Remove-Partition -InputObject $rmTarget -Confirm:$false -ErrorAction Stop } catch {}
        }
        if ($shrinkVerified -and $shrunk) {
            try { Resize-Partition -InputObject $shrunk -Size $selectedCandidate.CurrentPartSize -ErrorAction Stop } catch {}
        }
    }
    Write-Host "  $(Get-GuText 'failed' $_.Exception.Message)" -ForegroundColor Red
    Write-Host "  $(Get-GuText 'p_look')" -ForegroundColor Yellow
    Stop-GuPartition 1
}

Write-Host ''
Write-Host "  $(Get-GuText 'p_done')" -ForegroundColor Green
if (-not $FromSetup) {
    Write-Host ''
    Write-Host "  $(Get-GuText 'p_next1')"
    Write-Host "  $(Get-GuText 'p_next2')"
}
Stop-GuPartition 0
