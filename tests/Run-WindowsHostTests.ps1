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
    Assert ($noteOut.Contains('Latest exported log: RUN0007.TXT')) 'BOOT_LOG_INFO.txt must use relative filename.'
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
Write-Output 'WINDOWS_HOST_TESTS=PASS'
