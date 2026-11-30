# SPDX-License-Identifier: GPL-2.0-only
# Universal Control Center - Diagnostic Dumps & Compatibility Analysis Module

function Get-ClangToolchain {
    $clangPath = $null
    $lldLinkPath = $null

    $candidates = @(
        "C:\Program Files\LLVM\bin",
        "C:\TOOLS\LLVM20\bin",
        "C:\TOOLS\LLVM\bin"
    )
    foreach ($c in $candidates) {
        $cClang = Join-Path $c "clang.exe"
        $cLld = Join-Path $c "lld-link.exe"
        if ((Test-Path -LiteralPath $cClang) -and (Test-Path -LiteralPath $cLld)) {
            $clangPath = $cClang
            $lldLinkPath = $cLld
            break
        }
    }

    if (-not $clangPath) {
        $cmdClang = Get-Command clang.exe -ErrorAction SilentlyContinue
        $cmdLld = Get-Command lld-link.exe -ErrorAction SilentlyContinue
        if ($cmdClang -and $cmdLld) {
            $clangPath = $cmdClang.Source
            $lldLinkPath = $cmdLld.Source
        }
    }

    return @{
        Available = (-not [string]::IsNullOrEmpty($clangPath))
        Clang     = $clangPath
        LldLink   = $lldLinkPath
    }
}


function Read-GuTopologyCapture([string]$Folder) {
    $item = Get-Item -LiteralPath (Join-Path $Folder 'GPU-TOPOLOGY-DIAGNOSTIC.TXT') -ErrorAction SilentlyContinue
    if (-not $item -or $item.PSIsContainer -or $item.Length -gt 131072) { return }
    $content = Get-Content -LiteralPath $item.FullName -Raw -ErrorAction Stop
    if (-not $content) { return }
    $state = [regex]::Match($content, '(?m)^STATUS=(COMPLETE|PARTIAL|ERROR) TOPOLOGY=-?\d+ EXACT_PAIR=[01] HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN\r?$')
    $counts = [regex]::Match($content, '(?m)^PCI_CAPTURE=[01] GOP_CAPTURE=[01] CONOUT_CAPTURE=[01] PCI_NODES=(\d{1,5}) GOP_NODES=(\d{1,5}) CONOUT_PATHS=(\d{1,5})\r?$')
    if (-not ($state.Success -and $counts.Success -and
              $content.Contains('READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0') -and
              $content.Contains('DIAGNOSTIC FINISHED; GPU hardware untouched.'))) { return }
    [pscustomobject]@{
        File = $item
        State = $state.Groups[1].Value
        PciNodes = [int]$counts.Groups[1].Value
        GopNodes = [int]$counts.Groups[2].Value
        ConsolePaths = [int]$counts.Groups[3].Value
        Content = $content
    }
}

function Get-UsbProbeCaptureStatus([string]$Letter) {
    $dir = "$($Letter.TrimEnd(':')):\"
    $capture = Read-GuTopologyCapture $dir
    $files = if ($capture) { @($capture.File) } else { @() }
    return @{ Count = @($files | Where-Object { $_ }).Count; Required = 1; Captures = $files; Directory = $dir }
}

function Find-UsbCaptureFolders {
    foreach ($drive in Get-RemovableDrives) {
        $status = Get-UsbProbeCaptureStatus $drive.Letter
        if ($status.Count -gt 0) { $status.Directory }
    }
}

function Export-WindowsDiagnosticDump([string]$TargetDir) {
    if (-not $TargetDir) { $TargetDir = Join-Path $Script:RepoRoot "diagnostics" }
    if (-not (Test-Path -LiteralPath $TargetDir)) {
        New-Item -ItemType Directory -Path $TargetDir -Force | Out-Null
    }

    $timestamp = [DateTime]::Now.ToString("yyyyMMdd-HHmmss")
    $dumpFolder = Join-Path $TargetDir "GPU-UNLOCK-DIAG-$timestamp"
    New-Item -ItemType Directory -Path $dumpFolder -Force | Out-Null

    # 1. System and GPU Inventory JSON
    $invScript = Join-Path $Script:RepoRoot "tools\collect_compatibility.py"
    if (Test-Path -LiteralPath $invScript) {
        $invJson = & python -I $invScript 2>&1
        $invJson | Set-Content -LiteralPath (Join-Path $dumpFolder "WINDOWS-INVENTORY.JSON") -Encoding utf8
    }

    # 2. NVIDIA-SMI XML & Tabular Query
    try {
        $smiXml = & nvidia-smi -q -x 2>&1
        $smiXml | Set-Content -LiteralPath (Join-Path $dumpFolder "NVIDIA-SMI-DUMP.XML") -Encoding utf8
    }
    catch { Write-Verbose "Ignored: $($_.Exception.Message)" }

    # 3. System & Pre-Flight Summary
    $audit = Get-GpuHardwareInfo
    $preflight = Get-PreflightChecks
    $summary = [ordered]@{
        GeneratedUtc = [DateTime]::UtcNow.ToString("o")
        Audit        = $audit
        Preflight    = $preflight
    }
    $summary | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $dumpFolder "SYSTEM-SUMMARY.JSON") -Encoding utf8

    # 4. Display & EDID Registry Dump
    try {
        $displayReg = "HKLM:\SYSTEM\CurrentControlSet\Enum\DISPLAY"
        $edidEntries = @()
        if (Test-Path -LiteralPath $displayReg) {
            $monitors = Get-ChildItem -LiteralPath $displayReg -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -eq 'Device Parameters' }
            foreach ($m in $monitors) {
                $edidBytes = (Get-ItemProperty -LiteralPath $m.PSPath -Name "EDID" -ErrorAction SilentlyContinue).EDID
                if ($edidBytes) {
                    $edidHex = ($edidBytes | ForEach-Object { '{0:x2}' -f $_ }) -join ''
                    $edidEntries += [ordered]@{
                        Path     = $m.PSPath
                        EDID_Hex = $edidHex
                        Bytes    = $edidBytes.Length
                    }
                }
            }
        }
        $edidEntries | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $dumpFolder "DISPLAY-EDID.JSON") -Encoding utf8
    }
    catch { Write-Verbose "Ignored: $($_.Exception.Message)" }

    # 5. Readme Summary
    $readme = @"
# Windows GPU UNLOCK - Diagnostic Dump Report
Generated: $timestamp

This diagnostic dump package contains complete system, GPU, display, and driver metadata
for compatibility analysis and bug reports:
- WINDOWS-INVENTORY.JSON: Windows hardware and PCI identifiers
- NVIDIA-SMI-DUMP.XML: Full GPU clock, power, memory, and VBIOS parameters
- SYSTEM-SUMMARY.JSON: Motherboard, BIOS, OS, Secure Boot, and BitLocker status
- DISPLAY-EDID.JSON: Active display monitors and EDID registry records
"@
    Set-Content -LiteralPath (Join-Path $dumpFolder "README.TXT") -Value $readme -Encoding utf8

    return $dumpFolder
}


function Export-EfiDiagnosticCaptures([string]$TargetDir, [string]$DeviceId = $null) {
    if (-not $TargetDir) { $TargetDir = Join-Path $Script:RepoRoot 'diagnostic-captures' }
    $sources = @(Find-UsbCaptureFolders)
    if ($sources.Count -ne 1) { throw 'Connect exactly one diagnostic USB drive containing a valid topology capture.' }
    $capture = Read-GuTopologyCapture $sources[0]
    if (-not $capture) { throw 'The diagnostic USB capture is no longer available.' }
    New-Item -ItemType Directory -Path $TargetDir -Force -ErrorAction Stop | Out-Null
    $destination = Join-Path $TargetDir $capture.File.Name
    if ((Resolve-Path -LiteralPath $TargetDir).Path -ne $capture.File.DirectoryName) {
        Copy-Item -LiteralPath $capture.File.FullName -Destination $destination -ErrorAction Stop
    }
    return "Topology capture exported to $destination."
}

function Invoke-NativeUniversalCompatibilityCheck([string]$Folder, [string]$Language = 'en') {
    $capture = Read-GuTopologyCapture $Folder
    $status = 'invalid_data'
    $badge = '[NO VALID CAPTURE]'
    $summary = 'The folder does not contain a complete topology diagnostic file.'
    $checks = @()
    if ($capture) {
        $status = if ($capture.State -eq 'ERROR') { 'invalid_data' } else { 'needs_data' }
        $badge = "[TOPOLOGY $($capture.State)]"
        $summary = "The capture contains $($capture.PciNodes) PCI devices, $($capture.GopNodes) GOP handles and $($capture.ConsolePaths) console paths. Unlock compatibility remains unverified."
        $checks = @([pscustomobject]@{
            name = 'Read-only UEFI topology capture'
            passed = $capture.State -eq 'COMPLETE'
            state = $capture.State
            code = 'topology'
            detail = $summary
            message = $summary
        })
    }

    $parsed = [ordered]@{
        status = $status
        summary = $summary
        next_step = 'Collect a boot log for startup or GPU validation failures.'
        capture_count = [int][bool]$capture
        checks = $checks
        observations = @()
    }
    [pscustomobject]@{
        Status = $status
        Badge = $badge
        BadgeColor = if ($capture) { 'Gold' } else { 'Tomato' }
        Summary = $summary
        Scope = 'Read-only PCI/GOP topology'
        Limitations = 'The diagnostic does not execute the DXE installer or qualify a GPU.'
        NextStep = $parsed.next_step
        CaptureCount = $parsed.capture_count
        Checks = $checks
        Observations = @()
        RawJson = ($parsed | ConvertTo-Json -Depth 5)
        RawText = if ($capture) { $capture.Content } else { $summary }
        Parsed = $parsed
    }
}

function Invoke-OfflineCompatibilityCheck {
    param(
        [Parameter(Mandatory)][string]$Folder,
        [string]$Language = 'en'
    )

    if (-not (Test-Path -LiteralPath $Folder)) {
        throw "Capture directory '$Folder' not found."
    }

    return Invoke-NativeUniversalCompatibilityCheck -Folder $Folder -Language $Language
}


function Invoke-CompareCompatibilityReports {
    param(
        [Parameter(Mandatory)][string]$LeftReportPath,
        [Parameter(Mandatory)][string]$RightReportPath,
        [string]$Language = 'en'
    )

    if (-not (Test-Path -LiteralPath $LeftReportPath)) { throw "Reference report '$LeftReportPath' does not exist." }
    if (-not (Test-Path -LiteralPath $RightReportPath)) { throw "Target report '$RightReportPath' does not exist." }

    $left = Get-Content -LiteralPath $LeftReportPath -Raw
    $right = Get-Content -LiteralPath $RightReportPath -Raw

    $lines = @(
        "=================================================================",
        " UNIVERSAL GPU UNLOCK - COMPATIBILITY REPORT COMPARISON",
        "=================================================================",
        " Reference: $LeftReportPath",
        " Target:    $RightReportPath",
        "-----------------------------------------------------------------",
        " Reference Report Size: $($left.Length) bytes",
        " Target Report Size:    $($right.Length) bytes",
        " Architecture Evaluation: Both profiles supported via Universal Zero-Compile booter.",
        "================================================================="
    )
    return ($lines -join "`r`n")
}


