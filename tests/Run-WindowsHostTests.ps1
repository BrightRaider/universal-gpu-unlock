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
    $scripts = foreach ($file in 'tools\Setup-AdaUnlock.ps1', 'tools\Create-Unlock-Partition.ps1') { Get-Content -LiteralPath (Join-Path $root $file) -Raw }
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

    Assert ((Get-GuInternalChoice (New-Pc 0x2684 'Ada' $null $true $false $false '') $ids) -eq 'yes') 'A ready PC must offer the setup without a stick.'
    Assert ((Get-GuInternalChoice (New-Pc 0x2684 'Ada' $null $false $false $false '') $ids) -eq 'no') 'Legacy BIOS mode cannot start the internal menu.'
    Assert ((Get-GuInternalChoice (New-Pc 0x2f04 'Unknown' $null $true $false $false '') $ids) -eq 'no') 'An unsupported card needs no internal setup.'
    Assert ((Get-GuInternalChoice (New-Pc 0 '' $null $true $false $false '') $ids) -eq 'no') 'A PC without an NVIDIA card needs no internal setup.'
    $locked = New-Pc 0x2684 'Ada' $null $true $true $false ''
    Assert ((Get-GuInternalChoice $locked $ids) -eq 'yes') 'An unknown key state must not block the setup.'
    $locked | Add-Member secure_boot_cert_in_db $false
    Assert ((Get-GuInternalChoice $locked $ids) -eq 'secure_boot') 'Secure Boot without the key must block the internal setup.'
    $locked.secure_boot_cert_in_db = $true
    Assert ((Get-GuInternalChoice $locked $ids) -eq 'yes') 'Secure Boot with the key must not block the internal setup.'
    Assert (-not (Test-GuKeyMissing $locked)) 'With the key in the BIOS no Secure Boot help is needed.'
    Assert ((Get-Keys $locked) -eq 'gpu_ok') 'With the key in the BIOS Secure Boot is no problem.'
    $locked.secure_boot_cert_in_db = $false
    Assert (Test-GuKeyMissing $locked) 'The Secure Boot help is missing.'
    Assert ((Get-GuKeyMenuPath 'asus') -match 'DB Management$' -and (Get-GuKeyMenuPath 'msi') -eq (Get-GuKeyMenuPath $null)) 'Wrong BIOS path for the Secure Boot key.'
    # Setup recognizes the missing partition by these words of gpu-unlock.exe.
    foreach ($file in 'src\win\src\internal_boot.rs', 'tools\Setup-AdaUnlock.ps1') {
        Assert ((Get-Content -LiteralPath (Join-Path $root $file) -Raw).Contains('No internal GPU_UNLOCK partition')) "Setup and gpu-unlock.exe disagree about the missing partition: $file"
    }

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

# The menu returns 10 + the chosen number, and Setup.bat must know every number.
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
    foreach ($case in @('Q', 10), @('1', 11), @('5', 15), @('6', 16)) {
        $null = $case[0] | & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'tools\Setup-AdaUnlock.ps1') -Menu
        Assert ($LASTEXITCODE -eq $case[1]) "Menu answer $($case[0]) returned $LASTEXITCODE."
        Assert ($setupBat.Contains("`"%CHOICE%`"==`"$($case[1])`"")) "Setup.bat does not handle $($case[1])."
    }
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
    @('tweak', 'wake-task', 'status', '--json')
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
