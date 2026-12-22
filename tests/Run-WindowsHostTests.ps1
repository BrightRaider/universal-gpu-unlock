$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $root 'tools\Deploy-UsbCommon.ps1')

function Assert($Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

$files = Get-ChildItem (Join-Path $root 'tools'),(Join-Path $root 'src') -Filter '*.ps1' -File
foreach ($file in $files) {
    $tokens = $null
    $errors = $null
    $null = [System.Management.Automation.Language.Parser]::ParseFile($file.FullName, [ref]$tokens, [ref]$errors)
    Assert ($errors.Count -eq 0) "PowerShell parse error in $($file.Name): $errors"
}

& {
    function Get-Partition { [pscustomobject]@{ DiskNumber = 1; Offset = 1MB; Size = 2GB } }
    function Get-Disk { [pscustomobject]@{ UniqueId = 'disk-1'; BusType = $busType } }
    function Get-Volume { [pscustomobject]@{ FileSystem = 'FAT32' } }
    $busType = 'SATA'
    $rejected = $false
    try { $null = Get-GuUsbTarget 'F:' } catch { $rejected = $true }
    Assert $rejected 'An internal disk passed USB target validation.'
    $busType = 'USB'
    Assert ((Get-GuUsbTarget 'F:').Root -eq 'F:\') 'Valid USB target was not recognized.'
}


# Setup texts and decisions (no drive is touched).
& {
    $setup = Join-Path $root 'tools\Setup-AdaUnlock.ps1'
    $head = [IO.File]::ReadAllBytes($setup)[0..2]
    Assert (($head -join ',') -eq '239,187,191') 'Setup-AdaUnlock.ps1 needs a UTF-8 BOM, or PowerShell 5.1 breaks the German and Chinese texts.'
    . $setup -LoadOnly
    $keys = @($GuSetupTexts.en.Keys | Sort-Object)
    foreach ($lang in $GuSetupTexts.Keys) {
        Assert ((@($GuSetupTexts[$lang].Keys | Sort-Object) -join ',') -eq ($keys -join ',')) "Setup texts differ for $lang."
        foreach ($key in $keys) {
            $want = ([regex]::Matches($GuSetupTexts.en[$key], '\{\d\}') | ForEach-Object Value) -join ','
            $have = ([regex]::Matches($GuSetupTexts[$lang][$key], '\{\d\}') | ForEach-Object Value) -join ','
            Assert ($want -eq $have) "Placeholder differs: $lang/$key"
        }
    }
    $scripts = foreach ($file in 'tools\Setup-AdaUnlock.ps1', 'tools\Create-Unlock-Partition.ps1', 'tools\Update-Release.ps1', 'tools\Undo-Everything.ps1') { Get-Content -LiteralPath (Join-Path $root $file) -Raw }
    $usedKeys = @([regex]::Matches(($scripts -join "`n"), "(?:Get-GuText|Write-GuTitle) '(\w+)'") | ForEach-Object { $_.Groups[1].Value })
    foreach ($bat in 'Launch-Dashboard.bat', 'Check-GPU-Unlock.bat') {
        $usedKeys += [regex]::Matches((Get-Content -LiteralPath (Join-Path $root $bat) -Raw), '(?:-|call :)Say (\w\S*)') | ForEach-Object { $_.Groups[1].Value -split ',' }
    }
    foreach ($used in $usedKeys) { Assert ($keys -contains $used) "Unknown setup text: $used" }
    Assert ((Get-GuSetupLanguage 'de-AT') -eq 'de' -and (Get-GuSetupLanguage 'zh-CN') -eq 'zh' -and (Get-GuSetupLanguage 'fr-FR') -eq 'en') 'Setup language detection failed.'

    $ids = Get-GuSupportedGpuIds $root
    function New-Pc([int]$Id, [string]$Arch, $Gsp, [bool]$Uefi, $SecureBoot, [bool]$BitLocker, [string]$Stickless) {
        [pscustomobject]@{
            display_adapters = @(if ($Id) { [pscustomobject]@{ driver_desc = 'Card'; pci_device_id = $Id; arch_family = $Arch; enable_gpu_firmware = $Gsp } })
            firmware = [pscustomobject]@{ is_uefi = $Uefi }
            secure_boot_enabled = $SecureBoot
            bitlocker_c = [pscustomobject]@{ active = $BitLocker }
            acpi_s3 = [pscustomobject]@{ s0ix_active = $false }
            stickless_status = [pscustomobject]@{ installed_on_disk = [bool]$Stickless; status = $Stickless }
        }
    }
    function Get-Keys($Pc) { (@(Get-GuSetupFindings $Pc $ids).Key) -join ',' }
    Assert ((Get-Keys (New-Pc 0x2684 'Ada' $null $true $false $false '')) -eq 'gpu_ok') 'A ready PC must show no warning.'
    Assert ((Get-Keys (New-Pc 0x2684 'Ada' $null $true $true $false 'up_to_date')) -eq 'gpu_ok') 'An installed unlock must not warn about Secure Boot.'
    Assert ((Get-Keys (New-Pc 0x2484 'Ampere' $null $false $true $true '')) -eq 'gpu_ok,csm_on,sb_on,bitlocker') 'BIOS warnings are missing.'
    Assert ((Get-Keys (New-Pc 0x1f03 'Turing' $null $true $false $false '')) -eq 'gpu_ok,gsp') 'The RTX 20 step is missing.'
    Assert ((Get-Keys (New-Pc 0x1f03 'Turing' 1 $true $false $false '')) -eq 'gpu_ok') 'The RTX 20 step is shown although it is done.'
    Assert ((Get-Keys (New-Pc 0x2f04 'Unknown' $null $true $false $false '')) -eq 'gpu_no') 'An RTX 50 must be reported as unsupported.'
    Assert ((Get-Keys (New-Pc 0 '' $null $true $false $false '')) -eq 'gpu_none') 'A PC without an NVIDIA card must be reported.'
    Assert ((Get-Keys (New-Pc 0x2684 'Ada' $null $true $false $false 'reinstall_via_remove_recommended')) -eq 'gpu_ok,reinstall') 'The upgrade hint is missing.'

    # The start screen offers one thing. $Pc is a simulated PC, $Drives are the drives with room.
    function Get-Plan($Pc, [bool]$Partition = $true, [string[]]$Drives = @()) {
        $plan = Get-GuStartPlan $Pc $ids $Partition $Drives
        foreach ($key in @($plan.Text, $plan.Enter | Where-Object { $_ })) { Assert ($keys -contains $key) "Unknown start text: $key" }
        "$($plan.Action) $($plan.Text) $($plan.Number) $($plan.Steps -join '+') $($plan.Drive)".Trim() -replace '\s+', ' '
    }
    function Assert-Plan([string]$Want, [string]$Have, [string]$What) { Assert ($Have -eq $Want) "${What}: expected '$Want', got '$Have'." }
    $ready = New-Pc 0x2684 'Ada' $null $true $false $false ''
    Assert-Plan 'go st_ready install' (Get-Plan $ready) 'A PC with the partition'
    Assert-Plan 'go st_ready partition+install E' (Get-Plan $ready $false 'E', 'C') 'A PC without the partition'
    Assert-Plan 'stick st_space E20' (Get-Plan $ready $false) 'A PC without room'
    Assert-Plan 'go st_ready gsp+install' (Get-Plan (New-Pc 0x1f03 'Turing' $null $true $false $false '')) 'An RTX 20 card'
    Assert-Plan 'go st_ready install' (Get-Plan (New-Pc 0x1f03 'Turing' 1 $true $false $false '')) 'An RTX 20 card with the setting'
    Assert-Plan 'stick gpu_no' (Get-Plan (New-Pc 0x2f04 'Unknown' $null $true $false $false '')) 'An unsupported card'
    Assert-Plan 'stick gpu_none' (Get-Plan (New-Pc 0 '' $null $true $false $false '')) 'A PC without an NVIDIA card'
    Assert-Plan 'help csm_on E18' (Get-Plan (New-Pc 0x2684 'Ada' $null $false $false $false '')) 'Legacy BIOS mode'
    Assert-Plan 'go st_update install' (Get-Plan (New-Pc 0x2684 'Ada' $null $true $true $false 'in_place_ok')) 'An older version'
    Assert-Plan 'go st_old remove+install' (Get-Plan (New-Pc 0x2684 'Ada' $null $true $true $false 'reinstall_via_remove_recommended')) 'An older unlock in the way'
    Assert-Plan 'go st_off install' (Get-Plan (New-Pc 0x2684 'Ada' $null $true $true $false 'installed_not_in_driver_order')) 'A switched off unlock'
    $done = New-Pc 0x2684 'Ada' $null $true $true $false 'up_to_date'
    Assert-Plan 'done st_done' (Get-Plan $done) 'A finished PC'
    $done | Add-Member fast_boot_suspected $true
    Assert-Plan 'bios st_fast E10' (Get-Plan $done) 'Fast Boot skipped the unlock'
    $done | Add-Member has_current_boot_log_proof $true
    Assert-Plan 'done st_done' (Get-Plan $done) 'Fast Boot without harm'
    $done | Add-Member dxe_safety ([pscustomobject]@{ disable_flag_present = $true })
    Assert-Plan 'go st_paused unpause' (Get-Plan $done) 'A paused unlock'

    $locked = New-Pc 0x2684 'Ada' $null $true $true $false ''
    Assert-Plan 'go st_ready install' (Get-Plan $locked) 'An unknown key state must not block the setup'
    $locked | Add-Member secure_boot_cert_in_db $false
    $locked | Add-Member secure_boot_blocks $false
    Assert-Plan 'go st_ready install' (Get-Plan $locked) 'A board that starts my files without the key'
    Assert ((Get-Keys $locked) -eq 'gpu_ok') 'A board that starts my files without the key needs no warning.'
    $locked.secure_boot_blocks = $true
    Assert-Plan 'bios st_key E19' (Get-Plan $locked) 'Secure Boot without the key'
    $older = New-Pc 0x2684 'Ada' $null $true $true $false 'in_place_ok'
    $older | Add-Member secure_boot_cert_in_db $false
    $older | Add-Member secure_boot_blocks $false
    Assert-Plan 'go st_update install' (Get-Plan $older) 'An older version that runs without the key in the BIOS'
    $older.secure_boot_blocks = $true
    Assert-Plan 'bios st_key E19' (Get-Plan $older) 'A blocked update must stop before anything is copied'
    $locked.secure_boot_cert_in_db = $true
    $locked.secure_boot_blocks = $false
    Assert-Plan 'go st_ready install' (Get-Plan $locked) 'Secure Boot with the key'
    Assert (-not (Test-GuKeyMissing $locked)) 'With the key in the BIOS no Secure Boot help is needed.'
    Assert ((Get-Keys $locked) -eq 'gpu_ok') 'With the key in the BIOS Secure Boot is no problem.'
    $locked.secure_boot_cert_in_db = $false
    $locked.secure_boot_blocks = $true
    Assert (Test-GuKeyMissing $locked) 'The Secure Boot help is missing.'
    Assert ((Get-GuKeyMenuPath 'asus') -match 'DB Management$' -and (Get-GuKeyMenuPath 'msi') -eq (Get-GuKeyMenuPath $null)) 'Wrong BIOS path for the Secure Boot key.'

    function New-Stick([string]$Fs, [long]$Size) {
        [pscustomobject]@{ Root = 'X:\'; Volume = [pscustomobject]@{ FileSystem = $Fs; FileSystemLabel = 'STICK'; Size = $Size }; Partition = [pscustomobject]@{ Size = $Size } }
    }
    Assert ((Get-GuStickAction (New-Stick 'FAT32' 128GB) 'C:\gpu') -eq 'copy') 'A FAT32 stick must never be formatted.'
    Assert ((Get-GuStickAction (New-Stick 'exFAT' 16GB) 'C:\gpu') -eq 'format') 'An exFAT stick must be formatted.'
    Assert ((Get-GuStickAction (New-Stick 'NTFS' 64GB) 'C:\gpu') -eq 'big') 'Windows cannot format 64 GB with FAT32.'
    Assert ((Get-GuStickAction (New-Stick 'exFAT' 16GB) 'x:\gpu') -eq 'same') 'Setup must not format the stick it runs from.'
    Assert ((Get-GuStickName (New-Stick 'FAT32' 16GB)) -eq 'X: (STICK, 16 GB)') 'Stick name is wrong.'

    # "Update" must offer only sticks that already contain the tool.
    function Test-Path([string]$LiteralPath) { $LiteralPath -eq $script:guTestFile }
    $script:guTestFile = 'X:\EFI\BOOT\AdaUnlockDxe.efi'
    Assert (Test-GuPreparedStick (New-Stick 'FAT32' 16GB)) 'A prepared stick was not recognized.'
    Assert (-not (Test-GuPreparedStick (New-Stick 'NTFS' 16GB))) 'An NTFS drive must not be updated.'
    $script:guTestFile = 'X:\photo.jpg'
    Assert (-not (Test-GuPreparedStick (New-Stick 'FAT32' 16GB))) 'Update must leave other sticks alone.'
}

# The start screen returns 10 + the chosen number, and Setup.bat must know every number.
& {
    $setupBat = Get-Content -LiteralPath (Join-Path $root 'Setup.bat') -Raw
    foreach ($bat in Get-ChildItem -LiteralPath $root, (Join-Path $root 'tools') -Filter '*.bat') {
        $text = Get-Content -LiteralPath $bat.FullName -Raw
        $labels = @([regex]::Matches($text, '(?m)^:(\w+)') | ForEach-Object { $_.Groups[1].Value })
        Assert (@($labels | Select-Object -Unique).Count -eq $labels.Count) "$($bat.Name) has a label twice."
        foreach ($target in [regex]::Matches($text, '(?i)(?:goto|call) :(\w+)')) {
            Assert ($labels -contains $target.Groups[1].Value) "$($bat.Name) jumps to an unknown label: $($target.Groups[1].Value)"
        }
    }
    # Without a keyboard an empty answer must never start the setup.
    foreach ($case in @('Q', 10), @('', 10), @('1', 11), @('5', 15), @('7', 17), @('8', 18)) {
        $null = $case[0] | & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'tools\Setup-AdaUnlock.ps1') -Menu
        Assert ($LASTEXITCODE -eq $case[1]) "Menu answer $($case[0]) returned $LASTEXITCODE."
        Assert ($setupBat.Contains("`"%CHOICE%`"==`"$($case[1])`"")) "Setup.bat does not handle $($case[1])."
    }
}

# The whole setup without a stick, in a copy with a fake gpu-unlock.exe and a fake partition tool.
$goTemp = Join-Path ([IO.Path]::GetTempPath()) ('gu-go-' + [guid]::NewGuid().ToString('N'))
try {
    foreach ($folder in 'tools', 'bin', 'src', 'Pc\GPU-UNLOCK') { $null = New-Item -ItemType Directory -Force -Path (Join-Path $goTemp $folder) }
    Copy-Item (Join-Path $root 'tools\Deploy-UsbCommon.ps1') (Join-Path $goTemp 'tools')
    foreach ($file in 'src\version.h', 'src\gpu_device_ids.h') { if (Test-Path (Join-Path $root $file)) { Copy-Item (Join-Path $root $file) (Join-Path $goTemp 'src') } }
    $text = [IO.File]::ReadAllText((Join-Path $root 'tools\Setup-AdaUnlock.ps1'))
    foreach ($change in @(
        @('(?m)^\$isAdmin = .*$', '$isAdmin = $true'),
        @("'bin\\gpu-unlock\.exe'", "'bin\gpu-unlock.cmd'"),
        @('(?m)^if \(\$Say\) \{', @'
function Get-GuUnlockPartition { if (Test-Path "$PSScriptRoot\..\Pc\partition.txt") { [pscustomobject]@{ Partition = 1 } } }
function Get-GuShrinkCandidates { [pscustomobject]@{ DriveLetter = 'E' } }
function Get-GuBoardBootHint { @{ Name = 'ASUS'; Key = 'F8'; Slug = 'asus' } }
function Get-GuSupportedGpuIds { @{ '2684' = 1; '1f03' = 1 } }
if ($Say) {
'@))) {
        Assert ([regex]::Matches($text, $change[0]).Count -ge 1) "The setup copy cannot be prepared: $($change[0])"
        $text = [regex]::Replace($text, $change[0], $change[1].Replace('$', '$$'))
    }
    [IO.File]::WriteAllText((Join-Path $goTemp 'tools\Setup-AdaUnlock.ps1'), $text, [Text.UTF8Encoding]::new($true))
    [IO.File]::WriteAllText((Join-Path $goTemp 'tools\Create-Unlock-Partition.ps1'), @'
param([string]$TargetDrive, [switch]$Hidden, [switch]$NonInteractive, [switch]$FromSetup)
Add-Content "$PSScriptRoot\..\Pc\calls.txt" "partition $TargetDrive"
if ($TargetDrive -ne 'X') { Set-Content "$PSScriptRoot\..\Pc\partition.txt" '1' }
exit 0
'@)
    [IO.File]::WriteAllText((Join-Path $goTemp 'bin\gpu-unlock.cmd'), @'
@echo off
if "%~1"=="preflight" (type "%~dp0..\Pc\preflight.json" & exit /b 0)
echo %1 %2 %3 %4>> "%~dp0..\Pc\calls.txt"
if exist "%~dp0..\Pc\fail-%~1.txt" (echo {"error":"it broke"} & exit /b 1)
if "%~1"=="install" echo {"ok":true,"auto_install":true}
exit /b 0
'@)
    function Invoke-Go($Pc, [string]$Drive, [bool]$Partition) {
        Get-ChildItem (Join-Path $goTemp 'Pc') -File | Remove-Item -Force
        if ($Partition) { Set-Content (Join-Path $goTemp 'Pc\partition.txt') '1' }
        if ($script:guFail) { Set-Content (Join-Path $goTemp "Pc\fail-$($script:guFail).txt") '1' }
        [IO.File]::WriteAllText((Join-Path $goTemp 'Pc\preflight.json'), ($Pc | ConvertTo-Json -Depth 6))
        $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $goTemp 'tools\Setup-AdaUnlock.ps1'), '-Go')
        if ($Drive) { $arguments += '-Drive', $Drive }
        $script:guOut = ('n' | & powershell.exe @arguments) -join "`n"
        $calls = Join-Path $goTemp 'Pc\calls.txt'
        "$LASTEXITCODE " + $(if (Test-Path $calls) { (@(Get-Content $calls) | ForEach-Object { $_.Trim() }) -join ' | ' })
    }
    function New-GoPc([int]$Id, [string]$Arch, [string]$Status) {
        [pscustomobject]@{
            display_adapters = @([pscustomobject]@{ driver_desc = 'Card'; pci_device_id = $Id; arch_family = $Arch; enable_gpu_firmware = $null })
            firmware = @{ is_uefi = $true }; secure_boot_enabled = $true; secure_boot_cert_in_db = $true
            stickless_status = @{ installed_on_disk = [bool]$Status; status = $Status }
            dxe_safety = @{ disable_flag_present = $false; flagged_roots = @() }
        }
    }
    function Assert-Go([string]$Want, [string]$Have, [string]$What) { Assert ($Have.Trim() -eq $Want) "${What}: expected '$Want', got '$Have'.`n$script:guOut" }
    $script:guFail = ''
    $install = 'install internal --dry-run --json | install internal --yes --json | tweak result-window enable --auto'
    Assert-Go "0 $install" (Invoke-Go (New-GoPc 0x2684 'Ada' '') '' $true) 'Setup with the partition'
    Assert-Go "0 partition E | $install" (Invoke-Go (New-GoPc 0x2684 'Ada' '') 'E' $false) 'Setup that creates the partition'
    Assert-Go '1' (Invoke-Go (New-GoPc 0x2684 'Ada' '') 'D' $false) 'A drive that the user has not seen'
    Assert-Go "0 tweak gsp enable | $install" (Invoke-Go (New-GoPc 0x1f03 'Turing' '') '' $true) 'Setup for an RTX 20 card'
    Assert-Go "0 $($install.Replace('| install', '| uninstall --include-esp | install'))" (Invoke-Go (New-GoPc 0x2684 'Ada' 'reinstall_via_remove_recommended') '' $true) 'Setup over an older unlock'
    Assert-Go '0' (Invoke-Go (New-GoPc 0x2684 'Ada' 'up_to_date') '' $true) 'A finished PC'
    $paused = New-GoPc 0x2684 'Ada' 'up_to_date'
    $flag = Join-Path $goTemp 'Pc\GPU-UNLOCK\DISABLE.FLG'
    Set-Content $flag 'x'
    $paused.dxe_safety = @{ disable_flag_present = $true; flagged_roots = @((Split-Path -Parent $flag)) }
    Assert-Go '0' (Invoke-Go $paused '' $true) 'A paused unlock'
    Assert (-not (Test-Path $flag)) 'The setup did not switch the paused unlock on.'
    $script:guFail = 'install'
    Assert-Go '1 install internal --dry-run --json' (Invoke-Go (New-GoPc 0x2684 'Ada' 'reinstall_via_remove_recommended') '' $true) 'A failed check must not remove the older unlock'
    Assert ($script:guOut.Contains('it broke') -and $script:guOut.Contains('E14')) 'The setup does not show the error.'
} finally {
    Remove-Item -LiteralPath $goTemp -Recurse -Force -ErrorAction SilentlyContinue
}

# Undo everything: which partition may go, and what happens to it (no drive is touched).
& {
    . (Join-Path $root 'tools\Undo-Everything.ps1') -FunctionsOnly
    function New-Part([int]$Number, [string]$Letter, [long]$Offset, [long]$Size, [string]$Type = $GuBasicData) {
        [pscustomobject]@{ DiskNumber = 0; PartitionNumber = $Number; DriveLetter = $Letter; Guid = "guid-$Number"; Offset = $Offset; Size = $Size; GptType = $Type; IsBoot = $false; IsSystem = $false }
    }
    $windows = New-Part 3 'C' 1GB 99GB
    $extra = New-Part 4 '' 100GB 512MB
    $recovery = New-Part 5 '' (100GB + 512MB) 600MB '{de94bba4-06d1-4d40-a16a-bfd50179d6ac}'
    $found = [pscustomobject]@{ Partition = $extra; Volume = $null }
    $names = 'EFI', 'GPU-UNLOCK', 'AD102-ASSETS', 'System Volume Information', 'EFI\Drivers', 'EFI\GPU-UNLOCK', 'EFI\BOOT'
    $plan = Get-GuUndoPlan $found @($recovery, $windows, $extra) $names
    Assert ($plan.Action -eq 'delete' -and $plan.Grow.DriveLetter -eq 'C' -and $plan.GrowTo -eq 99GB + 512MB) 'The space must go back to the drive before the partition.'
    Assert ((Get-GuUndoPlan $null @() @()).Action -eq 'none') 'Without the partition there is nothing to delete.'
    Assert ((Get-GuUndoPlan @($found, $found) @($windows) $names).Reason -eq 'undo_many') 'Two partitions must both stay.'
    foreach ($name in 'photo.jpg', 'EFI\Microsoft', '?') {
        Assert ((Get-GuUndoPlan $found @($windows, $extra) ($names + $name)).Reason -eq 'undo_foreign') "A partition with $name must stay."
    }
    foreach ($change in @{ IsSystem = $true }, @{ IsBoot = $true }, @{ Size = 3GB }, @{ GptType = '{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}' }, @{ Guid = '' }) {
        $odd = $extra.PSObject.Copy()
        foreach ($key in $change.Keys) { $odd.$key = $change[$key] }
        Assert ((Get-GuUndoPlan ([pscustomobject]@{ Partition = $odd }) @($windows) $names).Reason -eq 'undo_strange') "This partition must stay: $($change.Keys)"
    }
    foreach ($other in (New-Part 3 'C' 1GB 50GB), (New-Part 3 '' 1GB 99GB), (New-Part 3 'C' 1GB 99GB '{de94bba4-06d1-4d40-a16a-bfd50179d6ac}')) {
        $alone = Get-GuUndoPlan $found @($other, $extra) $names
        Assert ($alone.Action -eq 'delete' -and -not $alone.Grow) 'Only a drive directly before the partition may grow.'
    }

    $script:guLog = @()
    function Remove-Partition { param($InputObject, [switch]$Confirm) $script:guLog += "remove $($InputObject.PartitionNumber)" }
    function Get-Partition { param($DiskNumber, $PartitionNumber) $windows }
    function Get-PartitionSupportedSize { param($InputObject) [pscustomobject]@{ SizeMax = $script:guMax } }
    function Resize-Partition { param($InputObject, $Size) $script:guLog += "resize $($InputObject.PartitionNumber) $($Size / 1MB)" }
    $script:guMax = 200GB
    Remove-GuExtraPartition $plan $plan 6>$null
    Assert (($script:guLog -join ',') -eq "remove 4,resize 3 $((99GB + 512MB) / 1MB)") "Wrong undo steps: $script:guLog"
    $script:guLog = @()
    $changed = $plan.PSObject.Copy()
    $changed.Target = New-Part 4 '' 100GB 512MB
    $changed.Target.Guid = 'another'
    $message = ''
    try { Remove-GuExtraPartition $plan $changed } catch { $message = $_.Exception.Message }
    Assert ($message -and -not $script:guLog.Count) 'A changed drive must stop the undo before anything is deleted.'
}

# Get the new version: checks and the whole run in a copy, with a made-up release instead of GitHub.
$newTemp = Join-Path ([IO.Path]::GetTempPath()) ('gu-new-' + [guid]::NewGuid().ToString('N'))
try {
    & {
        . (Join-Path $root 'tools\Update-Release.ps1') -FunctionsOnly
        function New-Release([string]$Tag, [string]$Name, [string]$Url, $Digest) {
            [pscustomobject]@{ tag_name = $Tag; assets = @([pscustomobject]@{ name = $Name; size = 5; digest = $Digest; browser_download_url = $Url }) }
        }
        $sum = 'sha256:' + ('ab' * 32)
        $name = 'Universal_GPU_Unlock_v9.1.0.zip'
        $url = "${GuReleaseFiles}v9.1.0/$name"
        Assert ((Get-GuReleaseAsset (New-Release 'v9.1.0' $name $url $sum)).Sha256 -eq 'ab' * 32) 'A good release was not accepted.'
        foreach ($bad in (New-Release 'v9.1.0' 'other.zip' $url $sum), (New-Release 'v9.1.0' $name "https://example.com/$name" $sum),
            (New-Release 'v9.1.0' $name $url $null), (New-Release '..\x' $name $url $sum)) {
            $refused = $false
            try { $null = Get-GuReleaseAsset $bad } catch { $refused = $true }
            Assert $refused "A bad release was accepted: $($bad | ConvertTo-Json -Compress -Depth 4)"
        }

        $ownFolder = Join-Path $newTemp 'Own'
        $newFolder = Join-Path $newTemp 'Release'
        foreach ($folder in $ownFolder, $newFolder) {
            foreach ($sub in 'tools', 'bin', 'src') { $null = New-Item -ItemType Directory -Force -Path (Join-Path $folder $sub) }
            foreach ($file in 'Setup.bat', 'bin\BOOTX64.EFI', 'bin\AdaUnlockDxe.efi', 'src\version.h', 'tools\Setup-AdaUnlock.ps1', 'tools\Deploy-UsbCommon.ps1', 'tools\Update-Release.ps1') {
                Copy-Item -LiteralPath (Join-Path $root $file) -Destination (Join-Path $folder $file)
            }
            Set-Content -LiteralPath (Join-Path $folder 'bin\gpu-unlock.exe') 'x'
        }
        $version = Join-Path $newFolder 'src\version.h'
        [IO.File]::WriteAllText($version, [IO.File]::ReadAllText($version).Replace((Get-GuVersion $root), 'v99.0.0').Replace((Get-GuVersion $root).TrimStart('v'), '99.0.0'))
        Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
        $box = @{}
        $box.Zip = Join-Path $newTemp 'release.zip'
        [IO.Compression.ZipFile]::CreateFromDirectory($newFolder, $box.Zip)

        # Stand-ins for the network and the keyboard. $box is found from inside of the other script too.
        function Clear-Host { }
        function Start-Sleep { }
        function Read-Host { '' }
        function Start-Process { param($FilePath, $WorkingDirectory) $box.Started = $FilePath }
        function Invoke-WebRequest { param($Uri, $OutFile, $UserAgent, [switch]$UseBasicParsing) Copy-Item -LiteralPath $box.Zip -Destination $OutFile }
        function Invoke-RestMethod { param($Uri, $UserAgent, $TimeoutSec) $box.Release }
        function Invoke-Update([string]$Tag, [string]$Sum) {
            $file = "Universal_GPU_Unlock_$Tag.zip"
            $box.Release = New-Release $Tag $file "$GuReleaseFiles$Tag/$file" "sha256:$Sum"
            $box.Release.assets[0].size = (Get-Item -LiteralPath $box.Zip).Length
            $box.Started = ''
            $box.Out = (& (Join-Path $ownFolder 'tools\Update-Release.ps1') 6>&1 | ForEach-Object { "$_" }) -join "`n"
            $LASTEXITCODE
        }
        function Get-Folders { (@(Get-ChildItem -LiteralPath $newTemp -Directory).Name | Sort-Object) -join ',' }
        $good = (Get-FileHash -LiteralPath $box.Zip -Algorithm SHA256).Hash
        Assert ((Invoke-Update (Get-GuVersion $root) $good) -eq 0 -and -not $box.Started) 'The same version must not be downloaded again.'
        Assert ((Invoke-Update 'v99.0.0' ('0' * 64)) -eq 1 -and $box.Out.Contains('E21') -and (Get-Folders) -eq 'Own,Release') 'A wrong checksum was accepted.'
        Assert ((Invoke-Update 'v99.0.1' $good) -eq 1 -and (Get-Folders) -eq 'Own,Release') 'A ZIP file with another version was accepted.'
        Assert ((Invoke-Update 'v99.0.0' $good) -eq 0) "The update failed: $($box.Out)"
        Assert ($box.Started -eq (Join-Path $newTemp 'Universal_GPU_Unlock_v99.0.0\Setup.bat') -and (Test-Path -LiteralPath $box.Started)) "Wrong setup started: $($box.Started)"
        Assert ((Invoke-Update 'v99.0.0' $good) -eq 0 -and $box.Started.Contains('v99.0.0_2')) 'An existing folder must not be overwritten.'

        # A changed boot file and a path that leaves the folder.
        $bytes = [IO.File]::ReadAllBytes((Join-Path $newFolder 'bin\BOOTX64.EFI'))
        $bytes[5000] = $bytes[5000] -bxor 255
        [IO.File]::WriteAllBytes((Join-Path $newFolder 'bin\BOOTX64.EFI'), $bytes)
        $message = ''
        try { Assert-GuReleaseFolder $newFolder 'v99.0.0' $ownFolder } catch { $message = $_.Exception.Message }
        Assert ($message -match 'signature') "A changed boot file was accepted: $message"
        $slip = [IO.Compression.ZipFile]::Open((Join-Path $newTemp 'slip.zip'), 'Create')
        $null = $slip.CreateEntry('..\evil.txt')
        $slip.Dispose()
        $message = ''
        try { Expand-GuRelease (Join-Path $newTemp 'slip.zip') (Join-Path $newTemp 'Slip') } catch { $message = $_.Exception.Message }
        Assert ($message -match 'path' -and -not (Test-Path -LiteralPath (Join-Path $newTemp 'evil.txt'))) 'A path outside of the folder was accepted.'
    }
} finally {
    Remove-Item -LiteralPath $newTemp -Recurse -Force -ErrorAction SilentlyContinue
}

$tokens = $null
$errors = $null
$partitionFile = Join-Path $root 'tools\Create-Unlock-Partition.ps1'
$partitionAst = [System.Management.Automation.Language.Parser]::ParseFile($partitionFile, [ref]$tokens, [ref]$errors)
$operation = $partitionAst.Find({
    param($node)
    $node -is [System.Management.Automation.Language.TryStatementAst] -and
        $node.Extent.Text.Contains('$created = New-Partition')
}, $true)
Assert $operation 'The partition operation was not found.'
& {
    function Get-Disk { [pscustomobject]@{ UniqueId = 'disk-1' } }
    function Get-Partition {
        param($DiskNumber, $PartitionNumber)
        if ($PartitionNumber -eq 2) {
            $size = if ($script:guTestShrunk) { 2GB - 512MB } else { 2GB }
            [pscustomobject]@{ PartitionNumber = 2; Guid = 'source'; Size = $size; Offset = 1MB }
        } else {
            [pscustomobject]@{ PartitionNumber = 3; Guid = 'existing'; Size = 512MB; Offset = 3GB }
        }
    }
    function Get-PartitionSupportedSize { [pscustomobject]@{ SizeMin = 1GB } }
    function Resize-Partition { $script:guTestShrunk = $true }
    function New-Partition { throw 'Mock partition creation failure' }
    function Format-Volume { throw 'Formatting must be unreachable after a failed creation.' }
    $diskNum = 1
    $partitionNum = 2
    $shrinkBytes = 512MB
    $selectedCandidate = @{ PartitionGuid = 'source'; DiskId = 'disk-1'; CurrentPartSize = 2GB }
    # Execute only the production try body with mocked Storage cmdlets.
    $body = $operation.Body.Extent.Text
    $message = ''
    try { . ([scriptblock]::Create($body.Substring(1, $body.Length - 2))) } catch { $message = $_.Exception.Message }
    Assert ($message -eq 'Mock partition creation failure') "Unexpected partition result: $message"
}

# A drive that does not end on a 1 MB boundary: the new partition must still start on one.
& {
    $script:guTestSize = 2GB + 300KB
    function Get-Disk { [pscustomobject]@{ UniqueId = 'disk-1' } }
    function Get-Partition { [pscustomobject]@{ PartitionNumber = 2; Guid = 'source'; Size = $script:guTestSize; Offset = 1MB + 512KB } }
    function Get-PartitionSupportedSize { [pscustomobject]@{ SizeMin = 1GB } }
    function Resize-Partition { param($InputObject, $Size) $script:guTestSize = $Size }
    function New-Partition { param($InputObject, $Offset, $Size) $script:guTestOffset = $Offset; throw 'stop here' }
    $diskNum = 1; $partitionNum = 2; $shrinkBytes = 512MB
    $selectedCandidate = @{ PartitionGuid = 'source'; DiskId = 'disk-1'; CurrentPartSize = 2GB + 300KB }
    $body = $operation.Body.Extent.Text
    try { . ([scriptblock]::Create($body.Substring(1, $body.Length - 2))) } catch { $message = $_.Exception.Message }
    Assert ($message -eq 'stop here' -and $script:guTestOffset % 1MB -eq 0) "The new partition does not start on a 1 MB boundary: $script:guTestOffset ($message)"
    $room = 1MB + 512KB + 2GB + 300KB - $script:guTestOffset
    Assert ($room -ge 512MB -and $room -lt 513MB) "Wrong space for the new partition: $room"
}
Assert ((Get-Content -LiteralPath (Join-Path $root 'src\win\src\install.rs') -Raw).Contains('(($source.Offset + $origSize) % 1MB)')) 'gpu-unlock.exe must align the new partition like Create-Unlock-Partition.ps1.'

& {
    function Get-GuUsbTarget([string]$Drive) {
        [pscustomobject]@{
            Root = 'Z:\'
            Partition = [pscustomobject]@{ DiskNumber = 9 }
            Volume = [pscustomobject]@{ FileSystem = 'FAT32' }
            Identity = 'disk-9|1|2'
        }
    }
    function Join-Path([string]$Path, [string]$ChildPath) {
        if ($Path -like 'Z:*') { return [IO.Path]::Combine($Path, $ChildPath) }
        return Microsoft.PowerShell.Management\Join-Path -Path $Path -ChildPath $ChildPath
    }
    function Test-Path([string]$LiteralPath, [string]$Path, [string]$PathType, [switch]$IsValid) {
        $p = if ($LiteralPath) { $LiteralPath } else { $Path }
        if ($p -like 'Z:\*') {
            return ($p -eq 'Z:\' -or $script:guCreatedDirs -contains $p)
        }
        return Microsoft.PowerShell.Management\Test-Path @PSBoundParameters
    }
    function New-Item([string]$ItemType, [string]$Path, [switch]$Force) {
        if ($ItemType -eq 'Directory' -and $Path -like 'Z:*') {
            if ($Path -match '^[A-Za-z]:\\?$') {
                throw [ArgumentException]::new('The path is not of a legal form.')
            }
            $script:guCreatedDirs += $Path
            return
        }
        return Microsoft.PowerShell.Management\New-Item @PSBoundParameters
    }
    function Copy-Item([string]$LiteralPath, [string]$Destination, [switch]$Force) { }
    function Move-Item([string]$LiteralPath, [string]$Destination, [switch]$Force) { }
    function Set-Content([string]$LiteralPath, $Value, [string]$Encoding) { }
    function Remove-Item([string]$LiteralPath, [switch]$Force) { }
    function Get-FileHash([string]$LiteralPath, [string]$Algorithm) {
        if ($LiteralPath -like 'Z:\*.gu-new') {
            $orig = $LiteralPath.Substring(0, $LiteralPath.Length - 7)
            $rel = $orig.Substring(3)
            return [pscustomobject]@{ Hash = $script:guExpectedHashes[$rel] }
        }
        return Microsoft.PowerShell.Utility\Get-FileHash -LiteralPath $LiteralPath -Algorithm $Algorithm
    }

    $script:guCreatedDirs = @()
    $script:guExpectedHashes = @{}
    $ver = Get-GuVersion $root
    foreach ($entry in (Get-GuDeploymentFiles $root $ver)) {
        $script:guExpectedHashes[$entry.Destination] = $entry.Hash
    }
    $deployRes = Deploy-UniversalToUsb -Drive 'Z:' -RepoRoot $root -AppVersion $ver -TargetIdentity 'disk-9|1|2'
    Assert ($deployRes.Drive -eq 'Z:\') 'Drive-root deploy returned unexpected target.'
    Assert ($script:guCreatedDirs.Count -gt 0 -and -not ($script:guCreatedDirs | Where-Object { $_ -match '^[A-Za-z]:\\?$' })) 'New-Item targeted a drive root.'
}

$deployTemp = Join-Path ([IO.Path]::GetTempPath()) ('gu-usb-deploy-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $deployTemp | Out-Null
try {
    & {
        function Get-GuUsbTarget([string]$Drive) {
            [pscustomobject]@{
                Root = ($deployTemp.TrimEnd('\') + '\')
                Partition = [pscustomobject]@{ DiskNumber = 9 }
                Volume = [pscustomobject]@{ FileSystem = 'FAT32' }
                Identity = 'disk-9|1|2'
            }
        }
        $ver = Get-GuVersion $root
        $res = Deploy-UniversalToUsb -Drive 'F:' -RepoRoot $root -HideS3 $true -AppVersion $ver -TargetIdentity 'disk-9|1|2'
        Assert (Test-Path -LiteralPath (Join-Path $deployTemp 'Setup.bat') -PathType Leaf) 'Setup.bat missing from deployed target.'
        Assert (Test-Path -LiteralPath (Join-Path $deployTemp 'bin\gpu-unlock.exe') -PathType Leaf) 'gpu-unlock.exe missing from deployed target.'
        Assert (Test-Path -LiteralPath (Join-Path $deployTemp 'EFI\BOOT\BOOTX64.EFI') -PathType Leaf) 'BOOTX64.EFI missing.'
        Assert (Test-Path -LiteralPath (Join-Path $deployTemp 'EFI\BOOT\hide_s3.cfg') -PathType Leaf) 'hide_s3.cfg missing.'
        Assert (Test-Path -LiteralPath (Join-Path $deployTemp 'EFI\BOOT\lang.cfg') -PathType Leaf) 'lang.cfg missing.'
        Assert (Test-Path -LiteralPath (Join-Path $deployTemp 'README-USB.txt') -PathType Leaf) 'README-USB.txt missing.'
        Assert (-not (Get-Content -LiteralPath (Join-Path $deployTemp 'README-USB.txt') -Raw).Contains('[P]')) 'README-USB.txt must omit [P] when HideS3 is enabled.'
        Assert ($res.AssetsCopied -eq 16) "Expected 16 assets copied, got $($res.AssetsCopied)."
    }
} finally {
    Remove-Item -LiteralPath $deployTemp -Recurse -Force -ErrorAction SilentlyContinue
}

$repoVer = Get-GuVersion $root
$cliExe = Join-Path $root 'bin\gpu-unlock.exe'
Assert (Test-Path -LiteralPath $cliExe -PathType Leaf) 'Missing bin\gpu-unlock.exe companion CLI.'
$cliVerOut = (& $cliExe --version) -join "`n"
Assert ($LASTEXITCODE -eq 0 -and $cliVerOut.Contains($repoVer)) "gpu-unlock.exe version mismatch (expected $repoVer, got '$cliVerOut')."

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
Assert ($LASTEXITCODE -eq 0 -and $uninstDry.ok -and $uninstDry.dry_run) 'uninstall --dry-run failed.'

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
    @('tweak', 'wake-task', 'status', '--json'),
    @('tweak', 'result-window', 'status', '--json'),
    @('tweak', 'result-window', '--dry-run', 'enable', '--json')
)) {
    $tw = (& $cliExe @tweakCmd) -join "`n" | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $tw.ok) "Tweak check failed: $($tweakCmd -join ' ')"
}

& {
    $expFile = Join-Path $root 'tools\Export-Boot-Log.ps1'
    $expTokens = $null
    $expErrors = $null
    $expAst = [System.Management.Automation.Language.Parser]::ParseFile($expFile, [ref]$expTokens, [ref]$expErrors)
    $fnAst = $expAst.Find({
        param($node)
        $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and
            $node.Name -eq 'Get-GuBootLogInfoLines'
    }, $true)
    Assert ($null -ne $fnAst) 'Get-GuBootLogInfoLines helper missing from Export-Boot-Log.ps1.'
    . ([scriptblock]::Create($fnAst.Extent.Text))
    $sampleLatest = [pscustomobject]@{
        Path   = 'C:\Users\TestUser\Desktop\Release\Boot-Logs\RUN0007.TXT'
        Source = 'Drive F: (USB)'
    }
    $noteOut = (Get-GuBootLogInfoLines -Latest $sampleLatest -ExportedCount 1 -AttemptPresent $false) -join "`n"
    Assert ($noteOut.Contains('LatestFile: RUN0007.TXT')) 'BOOT_LOG_INFO.txt must use relative LatestFile.'
    Assert (-not $noteOut.Contains('TestUser') -and -not $noteOut.Contains('C:\Users')) 'BOOT_LOG_INFO.txt leaked full host path.'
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

# Pure unit tests for >32 GB USB split / restore planners and safety guards
& {
    . (Join-Path $root 'tools\Deploy-UsbCommon.ps1')

    $badNvme = [pscustomobject]@{ Number = 0; UniqueId = 'NVME-1'; Path = 'p0'; BusType = 'NVMe'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 512GB }
    $badBoot = [pscustomobject]@{ Number = 1; UniqueId = 'USB-BOOT'; Path = 'p1'; BusType = 'USB'; IsBoot = $true; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 64GB }
    $badSys  = [pscustomobject]@{ Number = 2; UniqueId = 'USB-SYS'; Path = 'p2'; BusType = 'USB'; IsBoot = $false; IsSystem = $true; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 64GB }
    $badRo   = [pscustomobject]@{ Number = 3; UniqueId = 'USB-RO'; Path = 'p3'; BusType = 'USB'; IsBoot = $false; IsSystem = $false; IsReadOnly = $true; IsOffline = $false; IsClustered = $false; Size = 64GB }
    $badId   = [pscustomobject]@{ Number = 4; UniqueId = ''; Path = ''; BusType = 'USB'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 64GB }
    $smallUsb = [pscustomobject]@{ Number = 5; UniqueId = 'USB-16'; Path = 'p5'; BusType = 'USB'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 16GB }
    $bigUsb   = [pscustomobject]@{ Number = 6; UniqueId = 'USB-64'; Path = 'p6'; BusType = 'USB'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 64GB }
    $hugeUsb  = [pscustomobject]@{ Number = 7; UniqueId = 'USB-3T'; Path = 'p7'; BusType = 'USB'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 3TB }

    foreach ($bad in @($badNvme, $badBoot, $badSys, $badRo, $badId)) {
        Assert (-not (Test-GuSafeRemovableDisk $bad)) "Unsafe disk unexpectedly passed: #$($bad.Number)"
        $splitFailed = $false
        try { $null = Get-GuUsbSplitPlan -Disk $bad } catch { $splitFailed = $true }
        Assert $splitFailed "Split plan should reject unsafe disk #$($bad.Number)"
        $restoreFailed = $false
        try { $null = Get-GuUsbRestorePlan -Disk $bad } catch { $restoreFailed = $true }
        Assert $restoreFailed "Restore plan should reject unsafe disk #$($bad.Number)"
    }

    $smallSplitFailed = $false
    try { $null = Get-GuUsbSplitPlan -Disk $smallUsb } catch { $smallSplitFailed = $true }
    Assert $smallSplitFailed 'Split plan must reject <= 32 GB USB sticks.'

    $splitPlan = Get-GuUsbSplitPlan -Disk $bigUsb -BootSizeMB 1024
    Assert ($splitPlan.PartitionStyle -eq 'GPT' -and $splitPlan.BootFileSystem -eq 'FAT32' -and $splitPlan.BootLabel -eq 'GPU_UNLOCK' -and $splitPlan.DataFileSystem -eq 'exFAT' -and $splitPlan.DataLabel -eq 'USB_DATA' -and $splitPlan.ApproxDataGB -eq 63.0) '64 GB split plan mismatch.'

    $restore64 = Get-GuUsbRestorePlan -Disk $bigUsb
    Assert ($restore64.PartitionStyle -eq 'MBR' -and $restore64.FileSystem -eq 'exFAT' -and $restore64.UseMaximumSize -and $restore64.TotalGB -eq 64.0) '64 GB restore plan mismatch.'

    $restore3t = Get-GuUsbRestorePlan -Disk $hugeUsb
    Assert ($restore3t.PartitionStyle -eq 'GPT' -and $restore3t.FileSystem -eq 'exFAT') '3 TB restore plan must use GPT.'

    # Multi-partition rejection & external HDD/SSD warning metadata (#1)
    $extHdd = [pscustomobject]@{ Number = 8; UniqueId = 'USB-HDD'; Path = 'p8'; BusType = 'USB'; MediaType = 'HDD'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false; Size = 1TB }
    Assert (Test-GuDiskLooksExternalDrive $extHdd) 'External USB HDD must be flagged.'
    Assert (-not (Test-GuDiskLooksExternalDrive $bigUsb)) 'Normal 64 GB USB stick must not be flagged as HDD/SSD.'

    $oneDataPlusMsr = @(
        [pscustomobject]@{ PartitionNumber = 1; DriveLetter = $null; Type = 'Reserved'; Size = 16MB },
        [pscustomobject]@{ PartitionNumber = 2; DriveLetter = 'E'; Type = 'Basic'; Size = 63GB; FileSystem = 'exFAT'; FileSystemLabel = 'STICK' }
    )
    $planMsr = Get-GuUsbSplitPlan -Disk $bigUsb -BootSizeMB 1024 -Partitions $oneDataPlusMsr
    Assert ($planMsr.DataPartitionCount -eq 1 -and $planMsr.PartitionListText.Contains('E:') -and $planMsr.PartitionListText.Contains('Reserved')) 'Split plan must allow 1 data partition + MSR and list all partitions.'

    $twoData = @(
        [pscustomobject]@{ PartitionNumber = 1; DriveLetter = 'E'; Type = 'Basic'; Size = 32GB; FileSystem = 'NTFS'; FileSystemLabel = 'DATA1' },
        [pscustomobject]@{ PartitionNumber = 2; DriveLetter = 'F'; Type = 'Basic'; Size = 31GB; FileSystem = 'exFAT'; FileSystemLabel = 'DATA2' }
    )
    $multiRejected = $false
    try { $null = Get-GuUsbSplitPlan -Disk $bigUsb -BootSizeMB 1024 -Partitions $twoData } catch {
        $multiRejected = $_.Exception.Message.Contains('E:') -and $_.Exception.Message.Contains('F:')
    }
    Assert $multiRejected 'Split plan must reject >1 data partition and list every partition.'

    # Verify Toggle-DXE-Bypass.ps1 BOM & deduplication (#5)
    $toggleFile = Join-Path $root 'tools\Toggle-DXE-Bypass.ps1'
    $tHead = [IO.File]::ReadAllBytes($toggleFile)[0..2]
    Assert (($tHead -join ',') -eq '239,187,191') 'Toggle-DXE-Bypass.ps1 must keep its UTF-8 BOM.'
    . $toggleFile -LoadOnly
    $dupGuid = '\\?\Volume{11111111-2222-3333-4444-555555555555}\'
    $merged = @(Merge-GuUnlockRoots @(
        [pscustomobject]@{ Path = "${dupGuid}GPU-UNLOCK"; Source = 'ESP (hidden)'; VolumeGuid = $dupGuid; IsHidden = $true },
        [pscustomobject]@{ Path = 'Z:\GPU-UNLOCK'; Source = 'Z:\ (ESP)'; VolumeGuid = $dupGuid; IsHidden = $false },
        [pscustomobject]@{ Path = '\\?\Volume{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}\GPU-UNLOCK'; Source = 'GPU_UNLOCK (hidden)'; VolumeGuid = '\\?\Volume{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}\'; IsHidden = $true }
    ))
    Assert ($merged.Count -eq 2 -and $merged[0].Path -eq 'Z:\GPU-UNLOCK' -and $merged[1].IsHidden) 'Toggle-DXE-Bypass root deduplication failed.'

    # The pause window picks the drive itself: the one with the installed driver, never the stick next to it.
    $pauseTemp = Join-Path ([IO.Path]::GetTempPath()) ('gu-pause-' + [guid]::NewGuid().ToString('N'))
    try {
        foreach ($folder in 'stick\GPU-UNLOCK', 'pc\GPU-UNLOCK', 'pc\EFI\Drivers') { $null = New-Item -ItemType Directory -Force -Path (Join-Path $pauseTemp $folder) }
        Set-Content -LiteralPath (Join-Path $pauseTemp 'pc\EFI\Drivers\AdaUnlockDxe5.efi') 'x'
        $stick = [pscustomobject]@{ Path = "$pauseTemp\stick\GPU-UNLOCK"; Source = 'F:\' }
        $pc = [pscustomobject]@{ Path = "$pauseTemp\pc\GPU-UNLOCK"; Source = 'GPU_UNLOCK (hidden)' }
        $box = @{ Answers = [Collections.Queue]::new(); Text = '' }
        function Read-Host { param($Prompt) $box.Text += "$Prompt`n"; $box.Answers.Dequeue() }
        function Write-Host { param($Object, $ForegroundColor) $box.Text += "$Object`n" }
        function Clear-Host { }
        function Invoke-Pause([string[]]$Answers, $Roots = @($stick, $pc)) {
            $box.Text = ''; $box.Answers.Clear(); foreach ($answer in $Answers) { $box.Answers.Enqueue($answer) }
            $result = Show-GuPauseMenu $Roots
            Assert ($box.Answers.Count -eq 0) "The pause window did not ask as expected:`n$($box.Text)"
            $result
        }
        foreach ($code in 'en', 'de', 'zh') {
            $T = $Texts[$code]
            Assert ((($T.Keys | Sort-Object) -join ',') -eq (($Texts.en.Keys | Sort-Object) -join ',')) "Pause window: missing text in $code."
            Assert ((Invoke-Pause '1', 'n') -eq $false -and $box.Text.Contains($T.now_on) -and $box.Text.Contains($T.did_on) -and -not $box.Text.Contains($T.m2)) "Pause ($code) failed."
            Assert ((Test-Path "$($pc.Path)\DISABLE.FLG") -and -not (Test-Path "$($stick.Path)\DISABLE.FLG")) 'The pause must be set on the drive with the driver only.'
            Set-Content -LiteralPath "$($stick.Path)\DISABLE.FLG" 'x'
            Assert ((Invoke-Pause '2', 'y') -eq $true -and $box.Text.Contains($T.now_off) -and $box.Text.Contains($T.did_off) -and -not $box.Text.Contains($T.stick)) "Switching on again ($code) failed."
            Assert (-not (Test-Path "$($pc.Path)\DISABLE.FLG") -and -not (Test-Path "$($stick.Path)\DISABLE.FLG")) 'Switching on again must leave no pause behind.'
        }
        foreach ($answer in 'q', '') { Assert ((Invoke-Pause $answer) -eq $false -and -not (Test-Path "$($pc.Path)\DISABLE.FLG")) 'Closing the pause window must change nothing.' }
        Set-Content -LiteralPath "$($pc.Path)\DXE_PEND.CNT" '2'
        Assert ((Invoke-Pause '3', '') -eq $false -and $box.Text.Contains('2') -and -not (Test-Path "$($pc.Path)\DXE_PEND.CNT")) 'Resetting the start counter failed.'
        Assert ((Invoke-Pause 'q' @($stick)) -eq $false -and $box.Text.Contains($T.stick)) 'Only a stick: the hint is missing.'
    } finally {
        Remove-Item Function:Read-Host, Function:Write-Host, Function:Clear-Host -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $pauseTemp -Recurse -Force -ErrorAction SilentlyContinue
    }

    # Verify Setup-FastResume.bat delayed expansion (#9), Restore-USB-Stick.bat arg forwarding (#10), Setup.bat pause (#13)
    $frBat = Get-Content -LiteralPath (Join-Path $root 'tools\Setup-FastResume.bat') -Raw
    Assert (-not ($frBat.Contains('set "RC1=%ERRORLEVEL%"') -or $frBat.Contains('set "RCR=%ERRORLEVEL%"'))) 'Setup-FastResume.bat must use !ERRORLEVEL! inside parenthesized blocks.'
    Assert ($frBat.Contains('set "RC1=!ERRORLEVEL!"') -and $frBat.Contains('set "RCR=!ERRORLEVEL!"')) 'Setup-FastResume.bat missing delayed-expansion RC assignments.'

    $restoreBat = Get-Content -LiteralPath (Join-Path $root 'tools\Restore-USB-Stick.bat') -Raw
    Assert ($restoreBat.Contains('set "ARGS=%*"') -and $restoreBat.Contains('-ArgumentList $env:ARGS')) 'Restore-USB-Stick.bat must forward CLI args on UAC relaunch.'

    $setupBatText = Get-Content -LiteralPath (Join-Path $root 'Setup.bat') -Raw
    Assert ($setupBatText.Contains('Setup menu exited unexpectedly') -and $setupBatText -match 'unexpectedly[\s\S]{0,80}pause') 'Setup.bat must pause on unexpected menu exit codes.'

    # Verify Restore-USB-Stick.ps1 AST parses cleanly and skips Clear-Disk on RAW disks (#11)
    $restoreFile = Join-Path $root 'tools\Restore-USB-Stick.ps1'
    $rTok = $null; $rErr = $null
    $rAst = [System.Management.Automation.Language.Parser]::ParseFile($restoreFile, [ref]$rTok, [ref]$rErr)
    Assert ($rErr.Count -eq 0) "Restore-USB-Stick.ps1 parse errors: $($rErr | Out-String)"
    & $restoreFile -LoadOnly
    $restoreTry = $rAst.Find({
        param($node)
        $node -is [System.Management.Automation.Language.TryStatementAst] -and
            $node.Extent.Text.Contains('Initialize-Disk')
    }, $true)
    Assert ($null -ne $restoreTry) 'Restore try block not found in Restore-USB-Stick.ps1.'
    & {
        $script:guClearCalls = 0
        $script:guInitCalls = 0
        function Get-Disk { [pscustomobject]@{ UniqueId = 'USB-RAW'; Path = 'p'; BusType = 'USB'; PartitionStyle = 'RAW'; IsBoot = $false; IsSystem = $false; IsReadOnly = $false; IsOffline = $false; IsClustered = $false } }
        function Clear-Disk { $script:guClearCalls++ }
        function Initialize-Disk { $script:guInitCalls++ }
        function New-Partition { [pscustomobject]@{ DriveLetter = 'Y' } }
        function Format-Volume { $null }
        function Get-GuRText { 'ok' }
        function Write-Host { }
        $plan = [pscustomobject]@{ DiskNumber = 99; DiskIdentity = 'USB-RAW'; PartitionStyle = 'MBR'; FileSystem = 'exFAT'; Label = 'USB_DRIVE' }
        $body = $restoreTry.Body.Extent.Text
        . ([scriptblock]::Create($body.Substring(1, $body.Length - 2)))
        Assert ($script:guClearCalls -eq 0 -and $script:guInitCalls -eq 1) 'Restore-USB-Stick.ps1 must skip Clear-Disk on RAW disks and still run Initialize-Disk.'
    }
}

Write-Output 'WINDOWS_HOST_TESTS=PASS'
