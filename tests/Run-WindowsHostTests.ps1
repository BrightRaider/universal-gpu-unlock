$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

function Assert($Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

# Universal-GPU-Unlock.exe is the only file to start. There are no scripts beside it.
$scripts = @(git -C $root ls-files --cached --others --exclude-standard '*.bat' '*.cmd' 'tools/*.ps1' | Where-Object { Test-Path (Join-Path $root $_) })
Assert (-not $scripts.Count) "These scripts should be part of the program: $scripts"
Assert (Test-Path -LiteralPath (Join-Path $root 'Universal-GPU-Unlock.exe') -PathType Leaf) 'Universal-GPU-Unlock.exe is missing.'

$diskScript = Join-Path $root 'src\win\src\app\disk.ps1'
foreach ($file in @(Get-ChildItem (Join-Path $root 'src') -Filter '*.ps1' -File) + (Get-Item -LiteralPath $diskScript)) {
    $tokens = $null
    $errors = $null
    $null = [System.Management.Automation.Language.Parser]::ParseFile($file.FullName, [ref]$tokens, [ref]$errors)
    Assert ($errors.Count -eq 0) "PowerShell parse error in $($file.Name): $errors"
}
Assert (-not ([IO.File]::ReadAllBytes($diskScript) | Where-Object { $_ -gt 126 })) 'disk.ps1 goes through the standard input, so it must be plain ASCII.'

# The partition script inside of the program. No real drive is touched: every command that changes
# or reads one is replaced before the script is loaded, and it does nothing without an action.
Remove-Item Env:GU_DISK_ACTION, Env:GU_DISK_DRIVE, Env:GU_DISK_BYTES, Env:GU_DISK_IDENTITY -ErrorAction SilentlyContinue
foreach ($command in 'Clear-Disk', 'Initialize-Disk', 'Remove-Partition', 'Resize-Partition', 'New-Partition', 'Format-Volume',
    'Set-Partition', 'Remove-PartitionAccessPath', 'Get-Disk', 'Get-Partition', 'Get-Volume', 'Get-PartitionSupportedSize', 'Get-BitLockerVolume') {
    Set-Item -Path "function:script:$command" -Value ([scriptblock]::Create("throw 'No stand-in for $command'"))
}
. $diskScript
# The record of the partition goes to a temporary folder instead of the profile of the user.
$ownerFile = Join-Path ([IO.Path]::GetTempPath()) "gu-owner-$PID\partition-id.txt"
function Get-GuOwnerPath { $ownerFile }

function New-Part([int]$Number, [string]$Letter, [long]$Offset, [long]$Size, [string]$Type = $GuBasicData) {
    [pscustomobject]@{ DiskNumber = 0; PartitionNumber = $Number; DriveLetter = $Letter; Guid = "guid-$Number"; Offset = $Offset; Size = $Size; GptType = $Type; IsBoot = $false; IsSystem = $false }
}
function Get-Message([scriptblock]$Action) {
    try { $null = & $Action; '' } catch { $_.Exception.Message }
}

# Remove the unlock: which partition may go, and what happens to it.
& {
    $windows = New-Part 3 'C' 1GB 99GB
    $extra = New-Part 4 '' 100GB 512MB
    $recovery = New-Part 5 '' (100GB + 512MB) 600MB '{de94bba4-06d1-4d40-a16a-bfd50179d6ac}'
    $found = [pscustomobject]@{ Partition = $extra; Volume = $null }
    $names = 'EFI', 'GPU-UNLOCK', 'AD102-ASSETS', 'AdaUnlock_SecureBoot.cer', 'System Volume Information', 'EFI\Drivers', 'EFI\GPU-UNLOCK', 'EFI\BOOT'
    $plan = Get-GuUndoPlan $found @($recovery, $windows, $extra) $names
    Assert ($plan.Action -eq 'delete' -and $plan.Grow.DriveLetter -eq 'C' -and $plan.GrowTo -eq 99GB + 512MB) 'The space must go back to the drive before the partition.'
    Assert ((Get-GuUndoPlan $null @() @()).Action -eq 'none') 'Without the partition there is nothing to delete.'
    Assert ((Get-GuUndoPlan @($found, $found) @($windows) $names).Reason -eq 'many') 'Two partitions must both stay.'
    foreach ($name in 'photo.jpg', 'EFI\Microsoft', '?') {
        Assert ((Get-GuUndoPlan $found @($windows, $extra) ($names + $name)).Reason -eq 'foreign') "A partition with $name must stay."
    }
    foreach ($change in @{ IsSystem = $true }, @{ IsBoot = $true }, @{ Size = 3GB }, @{ GptType = '{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}' }, @{ Guid = '' }) {
        $odd = $extra.PSObject.Copy()
        foreach ($key in $change.Keys) { $odd.$key = $change[$key] }
        Assert ((Get-GuUndoPlan ([pscustomobject]@{ Partition = $odd }) @($windows) $names).Reason -eq 'strange') "This partition must stay: $($change.Keys)"
    }
    foreach ($other in (New-Part 3 'C' 1GB 50GB), (New-Part 3 '' 1GB 99GB), (New-Part 3 'C' 1GB 99GB '{de94bba4-06d1-4d40-a16a-bfd50179d6ac}')) {
        $alone = Get-GuUndoPlan $found @($other, $extra) $names
        Assert ($alone.Action -eq 'delete' -and -not $alone.Grow) 'Only a drive directly before the partition may grow.'
    }

    $box = @{ Log = @() }
    function Remove-Partition { param($InputObject, [switch]$Confirm) $box.Log += "remove $($InputObject.PartitionNumber)" }
    function Get-Partition { param($DiskNumber, $PartitionNumber) $windows }
    function Get-PartitionSupportedSize { param($InputObject) [pscustomobject]@{ SizeMax = 200GB } }
    function Resize-Partition { param($InputObject, $Size) $box.Log += "resize $($InputObject.PartitionNumber) $($Size / 1MB)" }
    $identity = Get-GuUndoIdentity $plan
    Remove-GuExtraPartition $plan $identity
    Assert (($box.Log -join ',') -eq "remove 4,resize 3 $((99GB + 512MB) / 1MB)") "Wrong undo steps: $($box.Log)"
    $box.Log = @()
    foreach ($wrong in '', $identity.Replace('guid-4', 'another'), $identity.Replace('guid-3', 'another')) {
        Assert ((Get-Message { Remove-GuExtraPartition $plan $wrong }) -eq 'The drives have changed.' -and -not $box.Log.Count) 'A changed drive must stop the undo before anything is deleted.'
    }
    $keep = Get-GuUndoPlan @($found, $found) @($windows) $names
    Assert ((Get-Message { Remove-GuExtraPartition $keep (Get-GuUndoIdentity $keep) }) -and -not $box.Log.Count) 'A partition that must stay was deleted.'
}

# The extra partition: 512 MB from the end of a drive, and everything back if something fails.
& {
    $box = @{}
    function Reset-Box([long]$Size, [long]$Offset, [string]$Fail = '') {
        $box.Log = @(); $box.Fail = $Fail; $box.Label = ''; $box.BitLocker = 'Off'; $box.HideFail = $false; $box.VolumePath = '\\?\Volume{new}\'
        $box.FileSystem = 'FAT32'; $box.States = @{}
        $box.Parts = @((New-Part 2 'D' $Offset $Size), (New-Part 3 '' ($Offset + $Size) 600MB '{de94bba4-06d1-4d40-a16a-bfd50179d6ac}'))
        $box.Drive = [pscustomobject]@{ DriveType = 'Fixed'; FileSystem = 'NTFS'; SizeRemaining = 50GB }
        $box.Min = 1GB
    }
    function Get-BitLockerVolume {
        param($MountPoint, $ErrorAction)
        # Windows only takes the name of a volume for one if it ends with a backslash, and a drive letter with or without it.
        if ($MountPoint -like '\\?\Volume{*' -and $MountPoint -notmatch '^\\\\\?\\Volume\{[^}]+\}\\$') { throw "No volume with the name '$MountPoint'." }
        $asked = if ($box.States.ContainsKey($MountPoint)) { $box.States[$MountPoint] } else { $box.BitLocker }
        if ($asked -eq 'Error') { throw 'The BitLocker service does not answer.' }
        if ($asked -eq 'Nothing') { return }
        $status = if ($asked -eq 'On') { 'FullyEncrypted' } else { 'FullyDecrypted' }
        [pscustomobject]@{ ProtectionStatus = $asked; VolumeStatus = $status }
    }
    function Get-Disk { [pscustomobject]@{ Number = 0; UniqueId = 'disk-1'; PartitionStyle = 'GPT'; BusType = 'NVMe' } }
    function Get-Volume {
        param([Parameter(ValueFromPipeline)]$InputObject, $DriveLetter, $Partition)
        process {
            $p = if ($Partition) { $Partition } else { $InputObject }
            if ($DriveLetter) { $box.Drive }
            elseif ($p -and $p.Guid -eq 'new') { [pscustomobject]@{ FileSystemLabel = $box.Label; FileSystem = $box.FileSystem; DriveLetter = $p.DriveLetter; Path = $box.VolumePath } }
            elseif ($p -and $p.Guid -eq 'second') { [pscustomobject]@{ FileSystemLabel = 'GPU_UNLOCK'; FileSystem = 'FAT32'; DriveLetter = ''; Path = '\\?\Volume{second}\' } }
        }
    }
    function Get-Partition {
        param([Parameter(ValueFromPipeline)]$InputObject, $DiskNumber, $PartitionNumber, $DriveLetter)
        process {
            $box.Parts | Where-Object { (-not $PartitionNumber -or $_.PartitionNumber -eq $PartitionNumber) -and (-not $DriveLetter -or $_.DriveLetter -eq $DriveLetter) } | ForEach-Object { $_.PSObject.Copy() }
        }
    }
    function Get-PartitionSupportedSize { param($InputObject) [pscustomobject]@{ SizeMin = $box.Min } }
    function Resize-Partition { param($InputObject, $Size) $box.Log += 'resize'; $box.Parts[0].Size = $Size }
    function New-Partition {
        param($InputObject, $Offset, $Size)
        if ($box.Fail -eq 'new') { throw 'no new partition' }
        $box.Log += 'new'
        $part = New-Part 4 'E' $Offset $Size
        $part.Guid = 'new'
        $box.Parts += $part
        $part
    }
    function Format-Volume {
        param($Partition, $FileSystem, $NewFileSystemLabel, [switch]$Confirm)
        Assert ($Partition.Guid -eq 'new') 'Only the new partition may be formatted.'
        if ($box.Fail -eq 'format') { throw 'no format' }
        $box.Log += 'format'
        $box.Label = $NewFileSystemLabel
        [pscustomobject]@{ FileSystem = $FileSystem; FileSystemLabel = $NewFileSystemLabel; DriveLetter = 'E'; Path = '\\?\Volume{new}\' }
    }
    function Remove-Partition { param($InputObject, [switch]$Confirm) $box.Log += "remove $($InputObject.Guid)"; $box.Parts = @($box.Parts | Where-Object Guid -ne $InputObject.Guid) }
    function Set-Partition {
        param($InputObject, $NoDefaultDriveLetter)
        if ($box.HideFail) { throw 'access denied' }
        $box.Log += 'hide'
    }
    function Remove-PartitionAccessPath { param($InputObject, $AccessPath) $box.Log += "letter $AccessPath" }

    # A drive that does not end on a 1 MB boundary: the new partition must still start on one.
    Reset-Box (20GB + 300KB) (1MB + 512KB)
    New-GuUnlockPartition 'D'
    Assert (($box.Log -join ',') -eq 'resize,new,format,hide,letter E:\') "Wrong steps: $($box.Log)"
    $new = $box.Parts | Where-Object Guid -eq 'new'
    $room = 1MB + 512KB + 20GB + 300KB - $new.Offset
    Assert ($new.Offset % 1MB -eq 0 -and $room -ge 512MB -and $room -lt 513MB) "The new partition is in the wrong place: $($new.Offset)"
    $box.Log = @()
    New-GuUnlockPartition 'D'
    Assert (-not $box.Log.Count) 'A second extra partition was created.'

    foreach ($fail in 'new', 'format') {
        Reset-Box 20GB 1MB $fail
        $message = Get-Message { New-GuUnlockPartition 'D' }
        $want = if ($fail -eq 'new') { 'resize,resize' } else { 'resize,new,remove new,resize' }
        Assert ($message -like "no *$fail*" -and ($box.Log -join ',') -eq $want -and $box.Parts[0].Size -eq 20GB) "Not everything went back after '$message': $($box.Log)"
    }
    # Issue #171: right after the formatting Windows still shows the old state.
    & {
        $slow = @{ Left = 0; Waits = 0 }
        function Start-Sleep { param($Milliseconds) $slow.Waits++ }
        function Format-Volume { param($Partition, $FileSystem, $NewFileSystemLabel, [switch]$Confirm) $box.Log += 'format'; [pscustomobject]@{ FileSystem = ''; FileSystemLabel = '' } }
        function Get-Volume {
            param([Parameter(ValueFromPipeline)]$InputObject, $DriveLetter, $Partition)
            process {
                if ($DriveLetter) { return $box.Drive }
                $p = if ($Partition) { $Partition } else { $InputObject }
                if (-not $p -or $p.Guid -ne 'new') { return }
                if ($slow.Left -gt 0) { $slow.Left--; return }
                [pscustomobject]@{ FileSystemLabel = 'GPU_UNLOCK'; FileSystem = 'FAT32'; DriveLetter = $p.DriveLetter; Path = $box.VolumePath }
            }
        }
        foreach ($left in 0, 3) {
            Reset-Box 20GB 1MB
            $slow.Left = $left; $slow.Waits = 0
            New-GuUnlockPartition 'D'
            Assert (($box.Log -join ',') -eq 'resize,new,format,hide,letter E:\' -and $slow.Waits -eq $left) "A slow Windows must not stop the setup: $($box.Log), $($slow.Waits)"
        }
        Reset-Box 20GB 1MB
        $slow.Left = 1000; $slow.Waits = 0
        $message = Get-Message { New-GuUnlockPartition 'D' }
        Assert ($message -like "The formatted volume could not be verified (file system*" -and $slow.Waits -eq 18) "Wrong message: $message"
        Assert (($box.Log -join ',') -eq 'resize,new,format,remove new,resize' -and $box.Parts[0].Size -eq 20GB) "Not everything went back: $($box.Log)"
    }
    foreach ($change in @{ DriveType = 'Removable' }, @{ FileSystem = 'exFAT' }, @{ SizeRemaining = 500MB }) {
        Reset-Box 20GB 1MB
        foreach ($key in $change.Keys) { $box.Drive.$key = $change[$key] }
        Assert ((Get-Message { New-GuUnlockPartition 'D' }) -eq 'NO_SHRINK' -and -not $box.Log.Count) "This drive must stay as it is: $($change.Keys)"
    }
    Reset-Box 20GB 1MB
    $box.Min = 20GB
    Assert ((Get-Message { New-GuUnlockPartition 'D' }) -eq 'NO_SHRINK' -and -not $box.Log.Count) 'A drive that cannot shrink must stay as it is.'

    # Issue #53: BitLocker auto-encryption is reported clearly without touching BitLocker or deleting volumes.
    Reset-Box 20GB 1MB
    $box.BitLocker = 'On'
    Assert ((Get-Message { New-GuUnlockPartition 'D' }) -eq 'BITLOCKER_ENCRYPTED') 'Auto-encrypted GPU_UNLOCK must report BITLOCKER_ENCRYPTED.'
    Assert (-not ($box.Log -contains 'remove new')) 'A BitLocker-encrypted partition must not be deleted silently.'

    # Existing BitLocker-encrypted GPU_UNLOCK stops before shrinking anything.
    $box.Log = @()
    $existing = New-Part 4 'F' 22GB 512MB
    $existing.Guid = 'new'
    $box.Parts += $existing
    $box.Label = 'GPU_UNLOCK'
    Assert ((Get-Message { New-GuUnlockPartition 'D' }) -eq 'BITLOCKER_ENCRYPTED' -and -not $box.Log.Count) 'Existing encrypted GPU_UNLOCK must stop before shrinking.'

    # The names as Windows wants them.
    foreach ($case in @(@('F', '\\?\Volume{a}\', 'F:'), @('', '\\?\Volume{a}\', '\\?\Volume{a}\'), @('', '\\?\Volume{a}', '\\?\Volume{a}\'), @('', '', ''))) {
        $place = Get-GuMountPoint ([pscustomobject]@{ DriveLetter = $case[0]; Path = $case[1] })
        Assert ($place -ceq $case[2]) "Wrong name of the volume: '$place' instead of '$($case[2])'"
    }
    $hidden = [pscustomobject]@{ DriveLetter = ''; Path = '\\?\Volume{new}\' }
    foreach ($state in 'On', 'Off') {
        $box.BitLocker = $state
        Assert ((Get-GuBitLockerState $hidden) -eq $state) "A volume without a drive letter must be asked about BitLocker $state."
    }
    # No answer is not the same as "not encrypted".
    foreach ($state in 'Error', 'Nothing') {
        $box.BitLocker = $state
        $answer = Get-GuBitLockerState $hidden
        Assert ($answer -and $answer -notin 'on', 'off') "Without an answer of Windows the state is not known, but it says: $answer"
    }
    Assert ((Get-GuBitLockerState $null) -notin 'on', 'off') 'Without a volume the state is not known.'

    # Every extra partition counts exactly once, also if its state is not known. Otherwise it could never be removed.
    Reset-Box 20GB 1MB
    $box.Parts += $existing
    $box.Label = 'GPU_UNLOCK'
    foreach ($state in 'On', 'Off', 'Error', 'Nothing') {
        $box.BitLocker = $state
        $counts = "$(@(Get-GuUnlockPartition).Count) $(@(Get-GuBitLockerUnlockPartition).Count)"
        Assert ($counts -eq $(if ($state -eq 'On') { '0 1' } else { '1 0' })) "Wrong partitions with BitLocker ${state}: $counts"
        Assert (@(Get-GuExtraPartition).Count -eq 1) "The partition must count once with BitLocker $state."
    }
    # A volume of somebody else with the same name, encrypted or not.
    $box.FileSystem = 'NTFS'
    foreach ($state in 'On', 'Off') {
        $box.BitLocker = $state
        Assert (-not @(Get-GuExtraPartition).Count) "Only a FAT32 volume is the extra partition, but NTFS counted with BitLocker $state."
    }
    # Two of them, one encrypted: both stay, in any order.
    $box.FileSystem = 'FAT32'
    $second = New-Part 5 '' 23GB 512MB
    $second.Guid = 'second'
    $box.Parts += $second
    foreach ($encrypted in '\\?\Volume{second}\', 'F:') {
        $box.States = @{ 'F:' = 'Off'; '\\?\Volume{second}\' = 'Off' }
        $box.States[$encrypted] = 'On'
        $plan = Get-GuCurrentUndoPlan
        Assert ($plan.Action -eq 'keep' -and $plan.Reason -eq 'many' -and -not $plan.Target) "Two partitions must both stay, but the plan is: $($plan.Action) $($plan.Reason)"
    }

    # Issue #51: "Remove the unlock" has to find an encrypted partition too, otherwise the next setup stops at it again.
    Reset-Box 20GB 1MB
    $box.Parts += $existing
    $box.Label = 'GPU_UNLOCK'
    Clear-GuOwner
    $folder = Join-Path ([IO.Path]::GetTempPath()) "gu-undo-$PID"
    $null = New-Item -ItemType Directory -Force "$folder\EFI\GPU-UNLOCK", "$folder\GPU-UNLOCK"
    try {
        foreach ($state in 'Off', 'On') {
            $box.BitLocker = $state
            $box.VolumePath = "$folder\"
            $plan = Get-GuCurrentUndoPlan
            Assert ($plan.Action -eq 'delete' -and $plan.Target.Guid -eq 'new' -and (Get-GuUndoIdentity $plan)) "The extra partition must be found with BitLocker $state, but the plan is: $($plan.Action) $($plan.Reason)"
            # Files of the user, or a volume that cannot be read: it stays.
            $null = New-Item -ItemType Directory -Force "$folder\EFI\Drivers"
            Set-Content -LiteralPath "$folder\EFI\Drivers\mine.txt" -Value 'keep'
            Assert ((Get-GuCurrentUndoPlan).Reason -eq 'foreign') 'Nested file lost'
            Remove-Item -LiteralPath "$folder\EFI\Drivers\mine.txt"
            Set-Content -LiteralPath "$folder\photo.jpg" -Value 'x'
            Assert ((Get-GuCurrentUndoPlan).Reason -eq 'foreign') "A file of the user must keep the partition with BitLocker $state."
            Remove-Item -LiteralPath "$folder\photo.jpg"

            # Set up before 3.1 there is no record. What earlier versions and Windows put there does not keep it.
            Assert (-not (Test-Path -LiteralPath $ownerFile)) 'This test needs a partition without a record.'
            $null = New-Item -ItemType Directory -Force "$folder\EFI\BOOT", "$folder\AD102-ASSETS", "$folder\`$RECYCLE.BIN\S-1-5-21"
            $env:GU_ASSET_FILES = 'AD102-ASSETS\gsp_ga10x.bin|AD102-ASSETS\booter_load_ad102.bin'
            foreach ($name in 'EFI\GPU-UNLOCK\GpuUnlock.efi', 'EFI\BOOT\lang.cfg', 'EFI\Drivers\AdaUnlockDxe.efi', 'EFI\Drivers\AdaUnlockDxe2.efi',
                'EFI\Drivers\AdaUnlockDxe.efi.gu-new', 'AdaUnlock_SecureBoot.cer', 'GPU-UNLOCK\RUN0042.TXT', 'GPU-UNLOCK\DXE_PEND.CNT',
                'AD102-ASSETS\gsp_ga10x.bin', 'AD102-ASSETS\booter_load_ad102.bin.gu-new', '$RECYCLE.BIN\S-1-5-21\desktop.ini') {
                Set-Content -LiteralPath "$folder\$name" -Value 'x'
            }
            $plan = Get-GuCurrentUndoPlan
            Assert ($plan.Action -eq 'delete') "A partition from before 3.1 must go, but the plan is: $($plan.Action) $($plan.Reason)"
            foreach ($name in '$RECYCLE.BIN\S-1-5-21\$R1.jpg', 'photo.gu-new', 'AD102-ASSETS\notes.txt') {
                Set-Content -LiteralPath "$folder\$name" -Value 'x'
                Assert ((Get-GuCurrentUndoPlan).Reason -eq 'foreign') "$name must keep the partition."
                Remove-Item -LiteralPath "$folder\$name"
            }
            # The record of this program says that it was another partition, and that one is still there.
            $other = New-Part 9 '' 30GB 512MB
            $box.Parts += $other
            Save-GuOwner $other
            Assert ((Get-GuCurrentUndoPlan).Reason -eq 'strange') 'A partition that this program did not create must stay.'
            $box.Parts = @($box.Parts | Where-Object Guid -ne $other.Guid)
            Assert ((Get-GuCurrentUndoPlan).Action -eq 'delete') 'The record of a partition that is gone says nothing.'
            # The one of the record itself, and after it is gone the record goes too.
            Save-GuOwner $existing
            $plan = Get-GuCurrentUndoPlan
            Assert ($plan.Action -eq 'delete') 'The own partition must go.'
            $grown = $existing.PSObject.Copy()
            $grown.Size = 1GB
            Assert (-not (Test-GuOwner $grown)) 'A partition with another size is not the one of the record.'
            Remove-GuExtraPartition $plan (Get-GuUndoIdentity $plan)
            Assert (-not (Test-Path -LiteralPath $ownerFile)) 'The record must go with the partition.'
            $box.Parts += $existing
            $box.VolumePath = "$folder\missing\"
            Assert ((Get-GuCurrentUndoPlan).Reason -eq 'foreign') "An unreadable partition must stay with BitLocker $state."
        }
    } finally {
        Remove-Item -LiteralPath $folder -Recurse -Force
        Remove-Item Env:GU_ASSET_FILES -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath (Split-Path $ownerFile) -Recurse -Force -ErrorAction SilentlyContinue
    }

    # Failure to hide the drive letter is returned as a warning instead of swallowed.
    Reset-Box 20GB 1MB
    $box.HideFail = $true
    $warn = New-GuUnlockPartition 'D'
    Assert ($warn -like '*Could not hide drive letter*access denied*') "Expected hide warning, got: $warn"
    Assert (Test-GuOwner ($box.Parts | Where-Object Guid -eq 'new')) 'A new partition must be recorded.'
    Remove-Item -LiteralPath (Split-Path $ownerFile) -Recurse -Force
}
Assert ((Get-Content -LiteralPath (Join-Path $root 'src\win\src\install.rs') -Raw).Contains('(($source.Offset + $origSize) % 1MB)')) 'gpu-unlock.exe must align the new partition like disk.ps1.'

# USB sticks: only the stick that the user has seen may be erased.
& {
    $box = @{ Log = @() }
    function New-Stick([hashtable]$Change = @{}) {
        $stick = [pscustomobject]@{ Number = 6; UniqueId = 'USB-64'; Path = 'p'; BusType = 'USB'; PartitionStyle = 'MBR'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 64GB }
        foreach ($key in $Change.Keys) { $stick.$key = $Change[$key] }
        $stick
    }
    function Get-Disk { param($Number) $box.Stick }
    function Get-Partition {
        param($DriveLetter, $DiskNumber, $PartitionNumber)
        if ($PartitionNumber) { return [pscustomobject]@{ PartitionNumber = $PartitionNumber; DriveLetter = 'G' } }
        if ($DriveLetter) { return [pscustomobject]@{ DiskNumber = 6; Offset = 1MB; Size = 63GB; AccessPaths = @('F:\','\\?\Volume{abc}\') } }
        $box.Parts
    }
    function Clear-Disk { param($Number, [switch]$RemoveData, [switch]$RemoveOEM, [switch]$Confirm) $box.Log += "clear $Number" }
    function Initialize-Disk { param($Number, $PartitionStyle) $box.Log += "init $PartitionStyle" }
    function New-Partition { param($DiskNumber, $Size, $GptType, [switch]$UseMaximumSize, [switch]$AssignDriveLetter) $box.Log += "new $(if ($Size) { $Size / 1MB } else { 'max' })"; [pscustomobject]@{ PartitionNumber = 1 } }
    function Format-Volume { param($Partition, $FileSystem, $NewFileSystemLabel, [switch]$Confirm) $box.Log += "format $FileSystem $NewFileSystemLabel" }

    $reserved = [pscustomobject]@{ Type = 'Reserved'; Size = 16MB }
    $data = [pscustomobject]@{ Type = 'Basic'; Size = 63GB }
    $box.Parts = @($reserved, $data)
    foreach ($change in @{ BusType = 'NVMe' }, @{ IsBoot = $true }, @{ IsSystem = $true }, @{ IsReadOnly = $true }, @{ IsOffline = $true }, @{ IsClustered = $true }, @{ UniqueId = ''; Path = '' }, @{ Size = 65GB }) {
        $box.Stick = New-Stick $change
        Assert ((Get-Message { Split-GuUsbStick 'F' 64GB }) -eq 'The USB stick changed.') "This disk must not be split: $($change.Keys)"
        Assert ((Get-Message { Join-GuUsbStick 'F' 64GB }) -eq 'The USB stick changed.') "This disk must not be joined: $($change.Keys)"
    }
    $box.Stick = New-Stick @{ Size = 16GB }
    Assert (Get-Message { Split-GuUsbStick 'F' 16GB }) 'A stick up to 32 GB must not be split.'
    $box.Stick = New-Stick
    try {
        $env:GU_DISK_ACTION = 'split'
        $env:GU_DISK_IDENTITY = "disk-6|$(1MB)|$(63GB)|\\?\volume{abc}\"
        Assert ((Get-GuStickDisk 'F' 64GB).Number -eq 6) 'Expected the original USB volume.'
        $env:GU_DISK_IDENTITY = "disk-6|$(1MB)|$(63GB)|\\?\volume{def}\"
        Assert ((Get-Message { Split-GuUsbStick 'F' 64GB }) -eq 'The USB stick changed.') 'Reused number, letter and geometry must not authorize formatting.'
    } finally { Remove-Item Env:GU_DISK_ACTION, Env:GU_DISK_IDENTITY -ErrorAction SilentlyContinue }
    $box.Parts = @($data, $data)
    Assert ((Get-Message { Split-GuUsbStick 'F' 64GB }) -match 'more than one partition') 'A stick with two partitions must not be split.'
    Assert (-not $box.Log.Count) "A refused stick was changed: $($box.Log)"

    $box.Parts = @($reserved, $data)
    Assert ((Split-GuUsbStick 'F' 64GB) -eq 'G') 'The letter of the new boot partition is missing.'
    Assert (($box.Log -join ',') -eq 'clear 6,init GPT,new 1024,format FAT32 GPU_UNLOCK,new max,format exFAT USB_DATA') "Wrong split: $($box.Log)"
    $box.Log = @()
    Assert ((Get-Message { Join-GuUsbStick 'F' 64GB }) -match 'layout changed') 'One volume must never be joined.'
    function Get-Volume { param([Parameter(ValueFromPipeline)]$InputObject) process { [pscustomobject]@{ FileSystemLabel=$InputObject.Label } } }
    $box.Parts = @([pscustomobject]@{ Type='Basic'; Label='GPU_UNLOCK' },[pscustomobject]@{ Type='Basic'; Label='USB_DATA' })
    Join-GuUsbStick 'F' 64GB
    Assert (($box.Log -join ',') -eq 'clear 6,init MBR,new max,format exFAT USB_DRIVE') "Wrong join: $($box.Log)"
    $box.Parts += $data
    Assert ((Get-Message { Join-GuUsbStick 'F' 64GB }) -match 'layout changed') 'Three partitions must never be joined.'
}


# Nothing private in the archive. Only the checks are taken out of the script, it does not pack anything here.
& {
    $packer = [System.Management.Automation.Language.Parser]::ParseFile((Join-Path $root 'src\Build-Release-Zip.ps1'), [ref]$null, [ref]$null)
    $function = $packer.Find({ param($node) $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq 'Find-UserFolder' }, $true)
    . ([scriptblock]::Create($function.Extent.Text))
    $rule = $packer.Find({ param($node) $node -is [System.Management.Automation.Language.AssignmentStatementAst] -and "$($node.Left)" -eq '$forbiddenEntries' }, $true)
    . ([scriptblock]::Create($rule.Extent.Text))

    $noise = [byte[]](0, 1, 2, 200, 255, 65)
    foreach ($folder in 'C:\Users\Kim\', 'C:\Users\Kim.Lee\', 'c:\users\Kim-Lee\', 'C:\Users\Kim Lee\', 'C:/Users/kim_1/', 'C:\\Users\\Kim\\', "C:\Users\J$([char]0xF6)rg\") {
        foreach ($encoding in [Text.Encoding]::UTF8, [Text.Encoding]::Unicode) {
            # Windows texts can start at an even or an odd byte of the program.
            foreach ($before in $noise, ($noise + [byte]7)) {
                $found = Find-UserFolder ([byte[]]($before + $encoding.GetBytes("${folder}src\main.rs") + $noise))
                Assert ($found) "Not found in $($encoding.WebName) after $($before.Length) bytes: $folder"
            }
        }
    }
    foreach ($fine in 'C:\Users\Public\Desktop\', 'C:\Users\...\a.efi', 'C:\Users\', '\Users\%s\', 'users found', '/rustc/abc/library/std/') {
        foreach ($encoding in [Text.Encoding]::UTF8, [Text.Encoding]::Unicode) {
            $found = Find-UserFolder ([byte[]]($noise + $encoding.GetBytes($fine) + $noise))
            Assert (-not $found) "No user folder, but found in $($encoding.WebName): $found"
        }
    }
    Assert (-not (Find-UserFolder ([byte[]]@()))) 'An empty file has no user folder.'

    foreach ($entry in 'HANDOFF.md', 'docs/v3.0_launch_drafts.md', 'x/docs/v3.0_launch_drafts.md', 'src/win/target/a.exe', 'Boot-Logs/RUN0001.TXT') {
        Assert ($entry -match $forbiddenEntries) "This file must not be in the archive: $entry"
    }
    foreach ($entry in 'README.md', 'docs/DETAILS.md', 'docs/technical.html', 'bin/AdaUnlockDxe.efi', 'src/win/src/main.rs') {
        Assert ($entry -notmatch $forbiddenEntries) "This file belongs in the archive: $entry"
    }
}

$repoVer = if ((Get-Content -LiteralPath (Join-Path $root 'src\win\Cargo.toml') -Raw) -match '(?m)^version\s*=\s*"([^"]+)"') { "v$($matches[1])" } else { throw 'Unknown version.' }
$program = (Get-Item -LiteralPath (Join-Path $root 'Universal-GPU-Unlock.exe')).VersionInfo
Assert ("v$($program.ProductVersion)" -eq $repoVer -and $program.OriginalFilename -eq 'Universal-GPU-Unlock.exe') "Universal-GPU-Unlock.exe has the wrong version: $($program.ProductVersion)"
$cliExe = Join-Path $root 'bin\gpu-unlock.exe'
Assert (Test-Path -LiteralPath $cliExe -PathType Leaf) 'Missing bin\gpu-unlock.exe companion CLI.'
$cliVerOut = (& $cliExe --version) -join "`n"
Assert ($LASTEXITCODE -eq 0 -and $cliVerOut.Contains($repoVer)) "gpu-unlock.exe version mismatch (expected $repoVer, got '$cliVerOut')."

if ($env:GU_MOCK_TESTS_ONLY -eq '1') {
    $helpOut = (& $cliExe --help) -join "`n"
    Assert ($LASTEXITCODE -eq 0 -and $helpOut.Contains('verify')) 'Missing verify command.'
    $badFlags = (& $cliExe verify --bench --builtin --json) -join "`n"
    Assert ($LASTEXITCODE -eq 2) 'Conflicting benchmark options must stop before any hardware query.'
    Write-Output 'MOCK_DISK_TESTS=PASS ARCHIVE_POLICY=PASS WINDOWS_BINARIES=PASS'
    return
}

$preflightJson = (& $cliExe preflight --json) -join "`n" | ConvertFrom-Json
Assert ($LASTEXITCODE -eq 0 -or $LASTEXITCODE -eq 1) "Unexpected preflight exit code: $LASTEXITCODE"
Assert ($preflightJson.version_tag -eq $repoVer -and $preflightJson.version -eq $repoVer.TrimStart('v')) "Preflight JSON version mismatch: $($preflightJson.version_tag)"
Assert (-not [string]::IsNullOrWhiteSpace($preflightJson.firmware.mode)) 'Preflight JSON firmware mode missing.'
Assert (-not [string]::IsNullOrWhiteSpace($preflightJson.boot_current.status)) 'Preflight JSON boot_current status missing.'
Assert (-not [string]::IsNullOrWhiteSpace($preflightJson.driver_order.status)) 'Preflight JSON driver_order status missing.'

$helpOut = (& $cliExe --help) -join "`n"
Assert ($LASTEXITCODE -eq 0 -and $helpOut.Contains('install usb') -and $helpOut.Contains('uninstall') -and $helpOut.Contains('tweak') -and $helpOut.Contains('verify')) 'gpu-unlock.exe --help missing expected subcommands.'

$verifyDry = (& $cliExe verify --no-bench --json) -join "`n" | ConvertFrom-Json
Assert ($LASTEXITCODE -eq 0 -and $verifyDry.ok -and $verifyDry.mode -eq 'native_only' -and $verifyDry.bench_status -eq 'skipped') 'verify --no-bench --json failed.'
Assert (-not [string]::IsNullOrWhiteSpace($verifyDry.boot_current.status)) 'verify JSON boot_current status missing.'
Assert (-not [string]::IsNullOrWhiteSpace($verifyDry.driver_order.status)) 'verify JSON driver_order status missing.'

$partDry = (& $cliExe install partition --dry-run --json) -join "`n" | ConvertFrom-Json
Assert ($LASTEXITCODE -eq 0 -and $partDry.ok -and $partDry.dry_run) 'install partition --dry-run failed.'

$internalDry = (& $cliExe install internal --dry-run --json) -join "`n" | ConvertFrom-Json
Assert (($LASTEXITCODE -eq 0 -and $internalDry.dry_run -and -not $internalDry.boot_next_set) -or ($LASTEXITCODE -eq 1 -and $internalDry.error)) 'install internal --dry-run failed.'

$uninstDry = (& $cliExe uninstall --dry-run --json) -join "`n" | ConvertFrom-Json
Assert ($LASTEXITCODE -eq 0 -and $uninstDry.dry_run) 'uninstall --dry-run did not return a preview.'
if (-not $preflightJson.elevated -and $uninstDry.nvram_status -eq 'privilege_required') {
    # A standard user can preview files but must never see a successful NVRAM scan.
    Assert ($uninstDry.ok -eq $false -and @($uninstDry.nvram_slots_removed).Count -eq 0) 'Incomplete NVRAM scan reported success.'
    Assert (@($uninstDry.warnings).Count -eq 1 -and $uninstDry.warnings[0] -match 'SeSystemEnvironmentPrivilege') 'Unexpected uninstall warning.'
    Write-Output 'UNINSTALL_PREVIEW=PARTIAL (standard user, NVRAM permission required)'
} else {
    Assert ($uninstDry.ok -and @($uninstDry.warnings).Count -eq 0) 'uninstall --dry-run failed.'
}

$gspDry = (& $cliExe tweak gsp --dry-run enable --json) -join "`n" | ConvertFrom-Json
if ((@($preflightJson.display_adapters | Where-Object { $null -ne $_ })).Count -gt 0) {
    Assert ($LASTEXITCODE -eq 0 -and $gspDry.ok -and $gspDry.dry_run -and $gspDry.target -eq 'gsp') "Tweak check failed: tweak gsp --dry-run enable --json"
} else {
    Assert ($LASTEXITCODE -eq 1 -and $gspDry.error -eq 'No NVIDIA display adapters found in registry.') "Expected no-adapter GSP error on GPU-less host, got exit=$LASTEXITCODE error=$($gspDry.error)"
}

foreach ($tweakCmd in @(
    @('tweak', 'idle-guard', '--dry-run', 'enable', '--json'),
    @('tweak', 'idle-guard', 'status', '--json'),
    @('tweak', 'sleep-button', 'status', '--json'),
    @('tweak', 'hibernate', 'status', '--json'),
    @('tweak', 'wake-task', 'status', '--json')
)) {
    $tw = (& $cliExe @tweakCmd) -join "`n" | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $tw.ok) "Tweak check failed: $($tweakCmd -join ' ')"
}

$temp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ('gu-test-' + [guid]::NewGuid().ToString('N')))
try {
    Set-Content -LiteralPath (Join-Path $temp.FullName 'unrelated.txt') -Value 'not a capture'
    $result = (& $cliExe topology $temp.FullName --json) -join "`n" | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $result.capture_count -eq 0 -and $result.status -eq 'invalid_data') 'An unrelated file passed as a topology capture.'

    Set-Content -LiteralPath (Join-Path $temp.FullName 'GPU-TOPOLOGY-DIAGNOSTIC.TXT') -Value @(
        'READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0',
        'PCI_CAPTURE=1 GOP_CAPTURE=1 CONOUT_CAPTURE=1 PCI_NODES=3 GOP_NODES=2 CONOUT_PATHS=1',
        'STATUS=COMPLETE TOPOLOGY=0 EXACT_PAIR=1 HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN',
        'DIAGNOSTIC FINISHED; GPU hardware untouched.'
    )
    $result = (& $cliExe topology $temp.FullName --json) -join "`n" | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $result.capture_count -eq 1 -and $result.status -eq 'needs_data' -and $result.pci_nodes -eq 3 -and $result.gop_nodes -eq 2 -and $result.conout_paths -eq 1) 'Topology should be shown without an unlock compatibility claim.'
} finally {
    Remove-Item -LiteralPath $temp.FullName -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Output 'WINDOWS_HOST_TESTS=PASS'
