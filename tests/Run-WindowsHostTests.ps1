$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $root 'tools\Deploy-UsbCommon.ps1')
. (Join-Path $root 'tools\Universal-Control-Center-Diagnostics.ps1')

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

$temp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ('gu-test-' + [guid]::NewGuid().ToString('N')))
Set-Content -LiteralPath (Join-Path $temp.FullName 'unrelated.txt') -Value 'not a capture'
$result = Invoke-OfflineCompatibilityCheck -Folder $temp.FullName
Assert ($result.CaptureCount -eq 0 -and $result.Status -eq 'invalid_data') 'An unrelated file passed as a topology capture.'

Set-Content -LiteralPath (Join-Path $temp.FullName 'GPU-TOPOLOGY-DIAGNOSTIC.TXT') -Value @(
    'READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0',
    'PCI_CAPTURE=1 GOP_CAPTURE=1 CONOUT_CAPTURE=1 PCI_NODES=3 GOP_NODES=2 CONOUT_PATHS=1',
    'STATUS=COMPLETE TOPOLOGY=0 EXACT_PAIR=1 HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN',
    'DIAGNOSTIC FINISHED; GPU hardware untouched.'
)
$result = Invoke-OfflineCompatibilityCheck -Folder $temp.FullName
Assert ($result.CaptureCount -eq 1 -and $result.Status -eq 'needs_data') 'Topology should be shown without an unlock compatibility claim.'
Write-Output 'WINDOWS_HOST_TESTS=PASS'
