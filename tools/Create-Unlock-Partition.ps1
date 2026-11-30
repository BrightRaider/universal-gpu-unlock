# Universal GPU Unlock - Dedicated Internal 512 MB Partition Creator
# Author: BrightRaider
# SPDX-License-Identifier: GPL-2.0-only

[CmdletBinding()]
param(
    [ValidatePattern('^[A-Za-z]:?$')]
    [string]$TargetDrive = $null,
    [switch]$Hidden,
    [switch]$NonInteractive
)

# 1. Require Administrator Privileges
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "====================================================================" -ForegroundColor Cyan
    Write-Host "  Requesting Administrator privileges..." -ForegroundColor Yellow
    Write-Host "====================================================================" -ForegroundColor Cyan
    $cmd = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    if ($TargetDrive) { $cmd += " -TargetDrive `"$TargetDrive`"" }
    if ($Hidden) { $cmd += " -Hidden" }
    if ($NonInteractive) { $cmd += " -NonInteractive" }
    Start-Process powershell -ArgumentList $cmd -Verb RunAs
    exit
}

Clear-Host
Write-Host "====================================================================" -ForegroundColor Cyan
Write-Host "  UNIVERSAL GPU UNLOCK - Dedicated Internal ESP Creator (512 MB)" -ForegroundColor White
Write-Host "====================================================================" -ForegroundColor Cyan
Write-Host "  Resolves the standard 100 MB Windows EFI partition space crunch for" -ForegroundColor Gray
Write-Host "  Option [I] (Stickless DXE Driver) on Ada (RTX 40) and Ampere (RTX 30)." -ForegroundColor Gray
Write-Host ""
Write-Host "  HOW IT WORKS:" -ForegroundColor Yellow
Write-Host "  1. Shrinks a selected internal SSD volume by 512 MB (leaving all data intact)." -ForegroundColor Gray
Write-Host "  2. Creates a dedicated 512 MB FAT32 partition labeled 'GPU_UNLOCK'." -ForegroundColor Gray
Write-Host "  3. UEFI BIOS automatically discovers and mounts this FAT32 partition on boot." -ForegroundColor Gray
Write-Host "  4. Option [I] in the bootloader automatically deploys AdaUnlockDxe.efi" -ForegroundColor Gray
Write-Host "     and NVIDIA GSP firmware assets (~85 MB) onto this partition." -ForegroundColor Gray
Write-Host "--------------------------------------------------------------------" -ForegroundColor DarkGray

# 2. Check for an existing GPU_UNLOCK partition
try {
    $existing = Get-Disk -ErrorAction Stop |
        Where-Object { $_.PartitionStyle -eq 'GPT' -and $_.BusType -in 'ATA','SATA','SAS','NVMe','RAID','SCSI','SCM','UFS','MMC' } |
        Get-Partition -ErrorAction SilentlyContinue |
        Where-Object { -not $_.IsBoot -and -not $_.IsSystem -and $_.GptType -eq '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}' -and $_.Size -le 2GB } |
        Get-Volume -ErrorAction SilentlyContinue |
        Where-Object { $_.FileSystemLabel -in 'GPU_UNLOCK','UNLOCK_ESP' -and $_.FileSystem -eq 'FAT32' } |
        Select-Object -First 1
    if ($existing) {
        $exMb = [math]::Round($existing.Size / 1MB)
        Write-Host ""
        Write-Host "  [OK] Dedicated unlock partition already exists:" -ForegroundColor Green
        Write-Host "       Drive: $($existing.DriveLetter): | Label: $($existing.FileSystemLabel) | Size: ${exMb} MB | FileSystem: FAT32" -ForegroundColor Green
        Write-Host ""
        Write-Host "  No additional partition needs to be created. Option [I] will use this drive!" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Press any key to exit..."
        if (-not $NonInteractive) { [void][System.Console]::ReadKey($true) }
        exit 0
    }
} catch { Write-Verbose "Scan existing: $($_.Exception.Message)" }

# 3. Detect candidate volumes for shrinking (Fixed NTFS/ReFS volumes with >= 1 GB free)
$candidates = @()
try {
    $vols = Get-Volume -ErrorAction SilentlyContinue | Where-Object { 
        $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and ($_.FileSystem -eq 'NTFS' -or $_.FileSystem -eq 'ReFS') -and $_.SizeRemaining -ge 1073741824 
    }
    foreach ($v in $vols) {
        # Get partition info to verify disk style is GPT
        $part = Get-Partition -DriveLetter $v.DriveLetter -ErrorAction SilentlyContinue
        if ($part) {
            $disk = Get-Disk -Number $part.DiskNumber -ErrorAction SilentlyContinue
            if ($disk -and $disk.PartitionStyle -eq 'GPT' -and $disk.UniqueId -and $part.Guid -and
                $disk.BusType -in 'ATA','SATA','SAS','NVMe','RAID','SCSI','SCM','UFS','MMC') {
                $candidates += [PSCustomObject]@{
                    DriveLetter     = $v.DriveLetter
                    Label           = if ($v.FileSystemLabel) { $v.FileSystemLabel } else { "(No Label)" }
                    DiskNumber      = $part.DiskNumber
                    DiskName        = $disk.FriendlyName
                    PartitionNumber = $part.PartitionNumber
                    PartitionGuid   = $part.Guid
                    DiskId          = $disk.UniqueId
                    TotalGb         = [math]::Round($v.Size / 1GB, 1)
                    FreeGb          = [math]::Round($v.SizeRemaining / 1GB, 1)
                    CurrentPartSize = $part.Size
                    IsSystemDrive   = ($v.DriveLetter -eq 'C')
                }
            }
        }
    }
} catch {
    Write-Host "  [ERROR] Failed to query disk volumes: $($_.Exception.Message)" -ForegroundColor Red
}

if ($candidates.Count -eq 0) {
    Write-Host ""
    Write-Host "  [!] No suitable GPT volumes with at least 1 GB free space found." -ForegroundColor Yellow
    Write-Host "      You can manually create a 500 MB FAT32 partition using Windows Disk Management." -ForegroundColor DarkYellow
    Write-Host ""
    if (-not $NonInteractive) {
        $openDm = Read-Host "  Would you like to open Windows Disk Management (diskmgmt.msc) now? (y/N)"
        if ($openDm -match '^[yYjJ]') { Start-Process diskmgmt.msc }
    }
    exit 1
}

# Sort candidates: non-C: drives first (secondary SSDs are safest), then by free space
$sorted = @($candidates | Sort-Object @{ Expression = 'IsSystemDrive' }, @{ Expression = 'FreeGb'; Descending = $true })

Write-Host ""
Write-Host "  Available Internal Volumes with Free Space:" -ForegroundColor Cyan
for ($i = 0; $i -lt $sorted.Count; $i++) {
    $c = $sorted[$i]
    $tag = if ($c.IsSystemDrive) { " (System C:)" } else { " (Recommended - Data)" }
    Write-Host "    [$($i+1)] Drive $($c.DriveLetter): [$($c.Label)] - $($c.FreeGb) GB Free / $($c.TotalGb) GB Total ($($c.DiskName))$tag"
}
Write-Host "    [M] Open Windows Disk Management (diskmgmt.msc) for manual partitioning" -ForegroundColor Gray
Write-Host "    [Q] Cancel / Quit" -ForegroundColor Gray
Write-Host ""

$selectedCandidate = $null

if ($TargetDrive) {
    $match = $sorted | Where-Object { $_.DriveLetter -eq $TargetDrive.TrimEnd(':') } | Select-Object -First 1
    if ($match) { $selectedCandidate = $match }
}

if (-not $selectedCandidate -and -not $NonInteractive) {
    $choice = Read-Host "  Select volume to shrink by 512 MB [1-$($sorted.Count), M, Q]"
    if ($choice -match '^[qQ]') {
        Write-Host "  Aborted by user." -ForegroundColor Yellow
        exit 0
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
    Write-Host "  Invalid selection or target drive not found." -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "  Selected Volume: Drive $($selectedCandidate.DriveLetter): ($($selectedCandidate.Label), Disk $($selectedCandidate.DiskNumber))" -ForegroundColor Yellow
Write-Host "  Action: Shrink by 512 MB and create a dedicated FAT32 partition 'GPU_UNLOCK'." -ForegroundColor Yellow
Write-Host ""

if (-not $NonInteractive) {
    $confirm = Read-Host "  Proceed with creating the 512 MB partition on Disk $($selectedCandidate.DiskNumber)? (y/N)"
    if ($confirm -notmatch '^[yYjJ]') {
        Write-Host "  Operation cancelled." -ForegroundColor Yellow
        exit 0
    }
}

# Revalidate the selected disk and partition after operator confirmation.
$shrinkBytes = 512MB
$diskNum = $selectedCandidate.DiskNumber
$partitionNum = $selectedCandidate.PartitionNumber
$hiddenSelected = [bool]$Hidden
if (-not $Hidden -and -not $NonInteractive) {
    $hiddenSelected = (Read-Host "  Hide drive letter from Windows Explorer (Y/n)?") -notmatch '^[nN]'
}

$newPart = $null
$formatSuccess = $false
$hiddenApplied = $false
try {
    $disk = Get-Disk -Number $diskNum -ErrorAction Stop
    $source = Get-Partition -DiskNumber $diskNum -PartitionNumber $partitionNum -ErrorAction Stop
    if ($disk.UniqueId -ne $selectedCandidate.DiskId -or $source.Guid -ne $selectedCandidate.PartitionGuid -or
        $source.Size -ne $selectedCandidate.CurrentPartSize) {
        throw 'The disk or partition changed after selection.'
    }

    $targetSize = $source.Size - $shrinkBytes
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

    $offset = $shrunk.Offset + $shrunk.Size
    $created = New-Partition -InputObject $disk -Offset $offset -Size $shrinkBytes -ErrorAction Stop
    $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $created.PartitionNumber -ErrorAction Stop
    if (-not $newPart.Guid -or $newPart.Guid -ne $created.Guid -or $newPart.Guid -in $existingGuids -or
        $newPart.Offset -ne $offset -or $newPart.Size -ne $shrinkBytes -or $newPart.IsBoot -or $newPart.IsSystem -or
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
    Write-Host "  [ERROR] $($_.Exception.Message)" -ForegroundColor Red
    Write-Host "  Review the resulting layout in Disk Management before retrying." -ForegroundColor Yellow
    exit 1
}

Write-Host ""
Write-Host "====================================================================" -ForegroundColor Cyan
if ($formatSuccess -and $newPart) {
    Write-Host "  SUCCESS: Dedicated 512 MB FAT32 Unlock Partition is Ready!" -ForegroundColor Green
    Write-Host "====================================================================" -ForegroundColor Cyan
    $driveDisplay = if ($hiddenApplied) { "(Hidden - No Drive Letter)" } else { "$($newPart.DriveLetter):" }
    Write-Host "  * Drive Letter:    $driveDisplay" -ForegroundColor White
    Write-Host "  * Volume Label:    GPU_UNLOCK" -ForegroundColor White
    Write-Host "  * File System:     FAT32 (UEFI Boot Compliant)" -ForegroundColor White
    Write-Host "  * Physical Disk:   Disk $diskNum ($($selectedCandidate.DiskName))" -ForegroundColor White
    Write-Host ""
    Write-Host "  NEXT STEPS FOR STICKLESS PERSISTENCE:" -ForegroundColor Yellow
    Write-Host "  1. Reboot your PC and boot from your Universal GPU Unlock USB stick." -ForegroundColor Gray
    Write-Host "  2. At the boot prompt, press [I], type INSTALL and press Enter." -ForegroundColor Gray
    Write-Host "  3. The bootloader will automatically detect this 512 MB FAT32 partition" -ForegroundColor Gray
    Write-Host "     and install AdaUnlockDxe.efi and all active firmware assets onto it!" -ForegroundColor Gray
    Write-Host "  4. You can now remove the USB stick. Your system will unlock on every boot!" -ForegroundColor Gray
} else {
    Write-Host "  PARTITION CREATION PARTIALLY COMPLETED" -ForegroundColor Yellow
    Write-Host "====================================================================" -ForegroundColor Cyan
    Write-Host "  The partition was created but formatting may require manual completion." -ForegroundColor Yellow
    Write-Host "  Opening Windows Disk Management (diskmgmt.msc)..." -ForegroundColor Yellow
    Start-Process diskmgmt.msc
}

Write-Host ""
Write-Host "Press any key to exit..."
if (-not $NonInteractive) { [void][System.Console]::ReadKey($true) }
