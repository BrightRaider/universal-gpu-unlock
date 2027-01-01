# SPDX-License-Identifier: GPL-2.0-only
# Everything that changes partitions, for Universal-GPU-Unlock.exe. The program contains this file
# and runs it hidden. It only shows the result, so there are no texts for the user in here.
# GU_DISK_ACTION says what to do. Without it only the functions are loaded, for the tests.

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$GuBasicData = '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}'

# --- The extra partition on an internal drive ----------------------------------

function Get-GuInternalDisks {
    @(Get-Disk -ErrorAction SilentlyContinue | Where-Object {
        $_.PartitionStyle -eq 'GPT' -and $_.BusType -in 'ATA', 'SATA', 'SAS', 'NVMe', 'RAID', 'SCSI', 'SCM', 'UFS', 'MMC'
    })
}

# The names that Get-BitLockerVolume takes: "X:", or "\\?\Volume{...}\" with the backslash at its end.
function Get-GuMountPoint($Volume) {
    if (-not $Volume) { return '' }
    if ($Volume.DriveLetter) { return "$($Volume.DriveLetter):" }
    if ($Volume.Path) { return ([string]$Volume.Path).TrimEnd('\') + '\' }
    ''
}

# 'on', 'off', or the reason why it is not known. It only looks and never changes the encryption.
function Get-GuBitLockerState($Volume) {
    $place = Get-GuMountPoint $Volume
    if (-not $place) { return 'The volume has no name.' }
    try {
        $bl = Get-BitLockerVolume -MountPoint $place -ErrorAction Stop
        if (-not $bl) { return 'Windows gave no answer.' }
        if ($bl.ProtectionStatus -eq 'On' -or $bl.VolumeStatus -in 'FullyEncrypted', 'EncryptionInProgress') { 'on' } else { 'off' }
    } catch {
        "$($_.Exception.Message)".Trim()
    }
}

# Every extra partition of this PC with its volume and BitLocker state. internal_boot.rs looks for the same names.
function Get-GuExtraPartition {
    foreach ($part in @(Get-GuInternalDisks | Get-Partition -ErrorAction SilentlyContinue | Where-Object {
        -not $_.IsBoot -and -not $_.IsSystem -and $_.GptType -eq $GuBasicData -and $_.Size -le 2GB })) {
        $volume = $part | Get-Volume -ErrorAction SilentlyContinue
        if ($volume.FileSystemLabel -in 'GPU_UNLOCK', 'UNLOCK_ESP' -and $volume.FileSystem -eq 'FAT32') {
            [pscustomobject]@{ Partition = $part; Volume = $volume; BitLocker = Get-GuBitLockerState $volume }
        }
    }
}

# Without those that are encrypted for sure. If Windows does not say it, the first sector decides:
# internal_boot.rs reads it before it copies anything.
function Get-GuUnlockPartition { Get-GuExtraPartition | Where-Object BitLocker -ne 'on' }

function Get-GuBitLockerUnlockPartition { Get-GuExtraPartition | Where-Object BitLocker -eq 'on' }

# Windows can need a moment until it shows the new file system (#171).
function Wait-GuFormatted($Partition, $Volume) {
    for ($try = 0; $try -lt 20; $try++) {
        if ($try) {
            if ($try -gt 1) { Start-Sleep -Milliseconds 500 }
            $Volume = Get-Volume -Partition $Partition -ErrorAction SilentlyContinue
        }
        $Volume = @($Volume)[0]
        if ($Volume.FileSystem -eq 'FAT32' -and $Volume.FileSystemLabel -eq 'GPU_UNLOCK') { return $Volume }
    }
    throw "The formatted volume could not be verified (file system '$($Volume.FileSystem)', name '$($Volume.FileSystemLabel)')."
}

# Takes 512 MB from the end of a drive for the partition GPU_UNLOCK. It gets no drive letter.
function New-GuUnlockPartition([string]$Letter) {
    if (@(Get-GuUnlockPartition).Count) { return }
    if (@(Get-GuBitLockerUnlockPartition).Count) { throw 'BITLOCKER_ENCRYPTED' }
    $volume = Get-Volume -DriveLetter $Letter
    $source = Get-Partition -DriveLetter $Letter
    $disk = @(Get-GuInternalDisks | Where-Object Number -eq $source.DiskNumber)[0]
    if (-not $disk -or -not $disk.UniqueId -or -not $source.Guid -or $source.GptType -ne $GuBasicData -or
        $volume.DriveType -ne 'Fixed' -or $volume.FileSystem -ne 'NTFS' -or $volume.SizeRemaining -lt 1GB) { throw 'NO_SHRINK' }

    # New-Partition can refuse an offset that is not on a 1 MB boundary, so give up the odd rest too.
    $size = 512MB
    $target = $source.Size - $size - (($source.Offset + $source.Size) % 1MB)
    if ($target -lt (Get-PartitionSupportedSize -InputObject $source).SizeMin) { throw 'NO_SHRINK' }

    $known = @(Get-Partition -DiskNumber $disk.Number | ForEach-Object Guid)
    $shrunk = $null
    $created = $null
    try {
        Resize-Partition -InputObject $source -Size $target
        $now = Get-Partition -DiskNumber $disk.Number -PartitionNumber $source.PartitionNumber
        if ($now.Guid -ne $source.Guid -or $now.Size -ne $target -or (Get-Disk -Number $disk.Number).UniqueId -ne $disk.UniqueId) {
            throw 'The shrink result could not be verified.'
        }
        $shrunk = $now
        $offset = $shrunk.Offset + $shrunk.Size
        $created = New-Partition -InputObject $disk -Offset $offset -Size $size
        $new = Get-Partition -DiskNumber $disk.Number -PartitionNumber $created.PartitionNumber
        if (-not $new.Guid -or $new.Guid -ne $created.Guid -or $new.Guid -in $known -or $new.Offset -lt $offset -or
            $new.Offset - $offset -ge 1MB -or $new.Size -ne $size -or $new.IsBoot -or $new.IsSystem -or
            (Get-Disk -Number $disk.Number).UniqueId -ne $disk.UniqueId) {
            throw 'The newly created partition could not be verified.'
        }
        $formatted = Format-Volume -Partition $new -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false
        $formatted = Wait-GuFormatted $new $formatted
    } catch {
        # Only a partition that was not there before is deleted, then the drive gets its space back.
        $undo = if ($created -and $created.Guid -and $created.Guid -notin $known) {
            @(Get-Partition -DiskNumber $disk.Number -ErrorAction SilentlyContinue | Where-Object Guid -eq $created.Guid)[0]
        }
        if ($undo -and -not $undo.IsBoot -and -not $undo.IsSystem) { try { Remove-Partition -InputObject $undo -Confirm:$false } catch {} }
        if ($shrunk) { try { Resize-Partition -InputObject $shrunk -Size $source.Size } catch {} }
        throw
    }
    Save-GuOwner $new
    # The partition works with a drive letter too, so report any hide failure instead of rolling back.
    $hideWarning = ''
    try {
        Set-Partition -InputObject $new -NoDefaultDriveLetter $true
        $new = Get-Partition -DiskNumber $disk.Number -PartitionNumber $new.PartitionNumber
        if ($new.DriveLetter) { Remove-PartitionAccessPath -InputObject $new -AccessPath "$($new.DriveLetter):\" }
    } catch {
        $hideWarning = "Could not hide drive letter on GPU_UNLOCK: $($_.Exception.Message)".Trim()
    }
    $checkVol = Get-Volume -Partition $new -ErrorAction SilentlyContinue
    if ((Get-GuBitLockerState $(if ($checkVol) { $checkVol } else { $formatted })) -eq 'on') { throw 'BITLOCKER_ENCRYPTED' }
    if ($hideWarning) { return $hideWarning }
}

# --- Remove the unlock ---------------------------------------------------------

# Names in the main folder and in EFI that this project or Windows itself creates there.
function Get-GuForeignEntries([string[]]$Entries) {
    $own = 'EFI', 'GPU-UNLOCK', 'AD102-UNLOCK', 'AD102-ASSETS', 'GA102-ASSETS', 'TU102-ASSETS',
        'AdaUnlock_SecureBoot.cer', 'System Volume Information', '$RECYCLE.BIN', 'EFI\BOOT', 'EFI\Drivers', 'EFI\GPU-UNLOCK'
    @($Entries | Where-Object { $_ -and $own -notcontains $_ })
}

# What happens with the extra partition. Action: 'none' (there is none), 'keep' (it must stay,
# Reason says why) or 'delete'. Grow is the drive that gets the space back, if there is one.
# $Found are all extra partitions of this PC, $OnDisk are all partitions of the same disk.
function Get-GuUndoPlan($Found, $OnDisk, [string[]]$Entries, [bool]$Own = $true) {
    function New-Plan([string]$Action, [string]$Reason = '', $Target = $null, $Grow = $null, [long]$GrowTo = 0) {
        [pscustomobject]@{ Action = $Action; Reason = $Reason; Target = $Target; Grow = $Grow; GrowTo = $GrowTo }
    }
    $found = @($Found | Where-Object { $_ })
    if (-not $found.Count) { return New-Plan 'none' }
    if ($found.Count -gt 1) { return New-Plan 'keep' 'many' }
    $target = $found[0].Partition
    if (-not $Own -or $target.IsBoot -or $target.IsSystem -or $target.GptType -ne $GuBasicData -or $target.Size -gt 2GB -or -not $target.Guid) {
        return New-Plan 'keep' 'strange'
    }
    if (@(Get-GuForeignEntries $Entries).Count) { return New-Plan 'keep' 'foreign' }
    # Only the drive directly before it can grow into the space.
    $before = @($OnDisk | Where-Object { $_.Offset -lt $target.Offset } | Sort-Object Offset)[-1]
    $gap = if ($before) { $target.Offset - ($before.Offset + $before.Size) } else { -1 }
    if ($before -and $before.DriveLetter -and $before.GptType -eq $GuBasicData -and $gap -ge 0 -and $gap -lt 2MB) {
        return New-Plan 'delete' '' $target $before ($target.Offset + $target.Size - $before.Offset)
    }
    New-Plan 'delete' '' $target
}

function Get-GuOwnerPath {
    Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'UniversalGpuUnlock\partition-id.txt'
}

function Save-GuOwner($Part) {
    $file = Get-GuOwnerPath
    $null = [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($file))
    [IO.File]::WriteAllText($file, "$($Part.Guid)|$($Part.Offset)|$($Part.Size)")
}

# False if this program has created another partition than this one. Versions before 3.1 wrote no record,
# and the record of a partition that is gone says nothing. Then the name, the size and the files decide.
function Test-GuOwner($Part) {
    $file = Get-GuOwnerPath
    if (-not [IO.File]::Exists($file)) { return $true }
    $record = [IO.File]::ReadAllText($file).Trim()
    if ($record -eq "$($Part.Guid)|$($Part.Offset)|$($Part.Size)") { return $true }
    $all = @(Get-Partition | ForEach-Object Guid)
    $all -contains $Part.Guid -and $all -notcontains $record.Split('|')[0]
}

function Clear-GuOwner {
    try { [IO.File]::Delete((Get-GuOwnerPath)) } catch {}
}

# Enumerate only known directories. An unknown child or an unreadable directory keeps the volume.
function Get-GuUnknownFiles([string]$Root, [string]$Prefix) {
    $dirs = 'EFI','EFI\BOOT','EFI\Drivers','EFI\GPU-UNLOCK','GPU-UNLOCK','AD102-UNLOCK','AD102-ASSETS','GA102-ASSETS','TU102-ASSETS'
    foreach ($path in [IO.Directory]::GetFileSystemEntries($Root + $Prefix)) {
        $name = $Prefix + [IO.Path]::GetFileName($path)
        # A part of an interrupted copy has the name of its file and this ending.
        $file = $name -replace '\.gu-new$', ''
        if ([IO.Directory]::Exists($path)) {
            if ($name -eq 'System Volume Information') { continue }
            # Windows creates it on every drive with a letter. Only a deleted file in it belongs to somebody.
            if ($name -eq '$RECYCLE.BIN' -and -not @([IO.Directory]::GetFiles($path, '*', 'AllDirectories') | Where-Object { [IO.Path]::GetFileName($_) -ne 'desktop.ini' }).Count) { continue }
            if ($name -in $dirs -and -not ([IO.File]::GetAttributes($path) -band [IO.FileAttributes]::ReparsePoint)) {
                Get-GuUnknownFiles $Root ($name + '\')
                continue
            }
        } elseif ($file -in 'AdaUnlock_SecureBoot.cer','EFI\BOOT\lang.cfg','EFI\BOOT\AdaUnlockDxe.efi','EFI\GPU-UNLOCK\GpuUnlock.efi' -or
                  $file -match '^EFI\\Drivers\\AdaUnlockDxe?[1-9]?\.efi$' -or
                  $file -match '^(GPU-UNLOCK|AD102-UNLOCK)\\(RUN[0-9]{4}\.TXT|AUTOINST\.FLG|ATTEMPT\.FLG|DISABLE\.FLG|DXE_PEND\.CNT)$' -or
                  ($file -in ($env:GU_ASSET_FILES -split '\|'))) { continue }
        '?' # Never feed an unknown name back through the shallow legacy allowlist.
        return
    }
}

function Get-GuCurrentUndoPlan {
    # Encrypted by Windows it is of no use for the unlock, but it must go too. A locked one has no name
    # and is not found, so nothing is deleted that cannot be read.
    $found = @(Get-GuExtraPartition)
    $entries = @()
    $onDisk = @()
    $own = $true
    if ($found.Count -eq 1) {
        $root = ([string]$found[0].Volume.Path).TrimEnd('\') + '\'
        # A folder that cannot be read counts as foreign, so the partition stays.
        try {
            $entries = @(Get-GuUnknownFiles $root '')
            $own = Test-GuOwner $found[0].Partition
        } catch { $entries = @('?') }
        $onDisk = @(Get-Partition -DiskNumber $found[0].Partition.DiskNumber -ErrorAction SilentlyContinue)
    }
    Get-GuUndoPlan $found $onDisk $entries $own
}

# Everything that must be the same before and after the question.
function Get-GuUndoIdentity($Plan) {
    if ($Plan.Action -ne 'delete') { return '' }
    $t = $Plan.Target
    "$($t.DiskNumber)|$($t.Guid)|$($t.Offset)|$($t.Size)|$($Plan.Grow.Guid)"
}

# Deletes the partition of $Plan and lets the drive before it grow.
function Remove-GuExtraPartition($Plan, [string]$Identity) {
    if ($Plan.Action -ne 'delete' -or -not $Identity -or (Get-GuUndoIdentity $Plan) -ne $Identity) { throw 'The drives have changed.' }
    Remove-Partition -InputObject $Plan.Target -Confirm:$false
    Clear-GuOwner
    if (-not $Plan.Grow) { return }
    $grow = Get-Partition -DiskNumber $Plan.Grow.DiskNumber -PartitionNumber $Plan.Grow.PartitionNumber
    if ($grow.Guid -ne $Plan.Grow.Guid) { throw 'The drives have changed.' }
    $size = [math]::Min($Plan.GrowTo, (Get-PartitionSupportedSize -InputObject $grow).SizeMax)
    if ($size -gt $grow.Size) { Resize-Partition -InputObject $grow -Size $size }
}

# --- USB sticks ----------------------------------------------------------------

function Test-GuSafeRemovableDisk($Disk) {
    if (-not $Disk) { return $false }
    $diskId = if ($Disk.UniqueId) { $Disk.UniqueId } else { $Disk.Path }
    if (-not $diskId -or $Disk.BusType -ne 'USB') { return $false }
    if ($Disk.IsBoot -or $Disk.IsSystem -or $Disk.IsReadOnly -or $Disk.IsOffline) { return $false }
    -not ($Disk.PSObject.Properties['IsClustered'] -and $Disk.IsClustered)
}

# Partitions that can hold files of the user. Small reserved ones do not count.
function Get-GuDataPartitions($Partitions) {
    @($Partitions | Where-Object { $_ -and $_.Type -ne 'Reserved' -and -not ($_.Type -eq 'Unknown' -and [long]$_.Size -lt 16MB) })
}

# The disk of a stick. $Bytes is the size that the user has seen.
function Get-GuStickDisk([string]$Letter, [long]$Bytes) {
    $part = Get-Partition -DriveLetter $Letter
    $disk = Get-Disk -Number $part.DiskNumber
    if ($env:GU_DISK_ACTION) {
        $number, $offset, $length, $volume = $env:GU_DISK_IDENTITY -split '\|', 4
        $extent = "$number|$offset|$length"
        if (!$volume -or $part.AccessPaths -notcontains $volume -or $extent -ne "disk-$($disk.Number)|$($part.Offset)|$($part.Size)") { throw 'The USB stick changed.' }
    }
    if (-not (Test-GuSafeRemovableDisk $disk) -or $disk.Size -ne $Bytes) { throw 'The USB stick changed.' }
    $disk
}

# FAT32 in Windows ends at 32 GB, so a larger stick gets a small partition for the start and a large
# one for files. Returns the letter of the small one.
function Split-GuUsbStick([string]$Letter, [long]$Bytes) {
    $disk = Get-GuStickDisk $Letter $Bytes
    if ($disk.Size -le 32GB) { throw 'Splitting is only needed for USB sticks larger than 32 GB.' }
    if (@(Get-GuDataPartitions @(Get-Partition -DiskNumber $disk.Number)).Count -gt 1) { throw 'The USB stick has more than one partition with data.' }
    Clear-Disk -Number $disk.Number -RemoveData -RemoveOEM -Confirm:$false
    Initialize-Disk -Number $disk.Number -PartitionStyle GPT
    $boot = New-Partition -DiskNumber $disk.Number -Size 1GB -AssignDriveLetter -GptType $GuBasicData
    $null = Format-Volume -Partition $boot -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false
    $data = New-Partition -DiskNumber $disk.Number -UseMaximumSize -AssignDriveLetter -GptType $GuBasicData
    $null = Format-Volume -Partition $data -FileSystem exFAT -NewFileSystemLabel 'USB_DATA' -Confirm:$false
    $boot = Get-Partition -DiskNumber $disk.Number -PartitionNumber $boot.PartitionNumber
    if (-not $boot.DriveLetter) { throw 'Windows did not assign a drive letter to the new boot partition.' }
    if ($env:GU_DISK_ACTION) {
        $volume = $boot.AccessPaths | Where-Object { $_ -match '^\\\\\?\\Volume\{' } | Select-Object -First 1
        if (!$volume) { throw 'Cannot verify the new USB volume.' }
        $result.identity = "disk-$($disk.Number)|$($boot.Offset)|$($boot.Size)|$($volume.ToLowerInvariant())"
    }
    [string]$boot.DriveLetter
}

# Makes one full-size drive out of a stick again.
function Join-GuUsbStick([string]$Letter, [long]$Bytes) {
    $disk = Get-GuStickDisk $Letter $Bytes
    $parts = @(Get-GuDataPartitions @(Get-Partition -DiskNumber $disk.Number))
    if ($parts.Count -ne 2) { throw 'The USB layout changed.' }
    $volumes = @($parts | Get-Volume)
    if ($volumes.Count -ne 2 -or 'GPU_UNLOCK' -notin $volumes.FileSystemLabel -or 'USB_DATA' -notin $volumes.FileSystemLabel) { throw 'The USB volumes changed.' }
    if ($disk.PartitionStyle -ne 'RAW') { Clear-Disk -Number $disk.Number -RemoveData -RemoveOEM -Confirm:$false }
    Initialize-Disk -Number $disk.Number -PartitionStyle $(if ($disk.Size -gt 2TB) { 'GPT' } else { 'MBR' })
    $part = New-Partition -DiskNumber $disk.Number -UseMaximumSize -AssignDriveLetter
    $null = Format-Volume -Partition $part -FileSystem exFAT -NewFileSystemLabel 'USB_DRIVE' -Confirm:$false
}

# --- Started by the program ----------------------------------------------------

if (-not $env:GU_DISK_ACTION) { return }

$result = @{ ok = $true }
try {
    $letter = "$env:GU_DISK_DRIVE"
    if ($letter -and $letter -notmatch '^[A-Z]$') { throw 'Unexpected drive letter.' }
    switch ($env:GU_DISK_ACTION) {
        'partition' {
            $warn = New-GuUnlockPartition $letter
            if ($warn) { $result.warning = $warn }
        }
        'split' { $result.drive = Split-GuUsbStick $letter $env:GU_DISK_BYTES }
        'join' { Join-GuUsbStick $letter $env:GU_DISK_BYTES }
        'undo' { Remove-GuExtraPartition (Get-GuCurrentUndoPlan) $env:GU_DISK_IDENTITY }
        'undo-plan' {
            $plan = Get-GuCurrentUndoPlan
            $result.plan = @{
                action = $plan.Action; reason = $plan.Reason; grow = "$($plan.Grow.DriveLetter)"
                size_mb = [long][math]::Round($plan.Target.Size / 1MB); identity = Get-GuUndoIdentity $plan
            }
        }
        default { throw 'Unexpected action.' }
    }
} catch {
    $result = @{ ok = $false; error = "$($_.Exception.Message)".Trim() }
}
# Only ASCII, because the code page of the output depends on the language of Windows.
$json = [regex]::Replace(($result | ConvertTo-Json -Compress), '[^\x20-\x7e]', { param($c) '\u{0:x4}' -f [int]$c.Value[0] })
"GU-RESULT $json"
