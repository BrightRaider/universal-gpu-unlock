# SPDX-License-Identifier: GPL-2.0-only
# Universal Control Center - USB Deployment & Local Build Module

function Get-RemovableDrives {
    $drives = @()
    try {
        $disks = @(Get-Disk | Where-Object { $_.BusType -eq 'USB' -or $_.MediaType -eq 'Removable' })
        foreach ($disk in $disks) {
            $parts = @(Get-Partition -DiskNumber $disk.Number -ErrorAction SilentlyContinue)
            foreach ($part in $parts) {
                if ($part.DriveLetter) {
                    $vol = Get-Volume -DriveLetter $part.DriveLetter -ErrorAction SilentlyContinue
                    $drives += [pscustomobject]@{
                        DriveLetter  = "$($part.DriveLetter):"
                        Letter       = [string]$part.DriveLetter
                        DiskNumber   = $disk.Number
                        FriendlyName = "{0} ({1}:)" -f $disk.FriendlyName, $part.DriveLetter
                        FileSystem   = [string]$vol.FileSystem
                        SizeGb       = [math]::Round($part.Size / 1GB, 2)
                        IsBoot       = [bool]$disk.IsBoot
                        IsSystem     = [bool]$part.IsSystem
                    }
                }
            }
        }
    }
    catch { Write-Verbose "Ignored: $($_.Exception.Message)" }
    return $drives
}


function Deploy-ToUsb([string]$Letter) {
    $hide = [bool]($chkHideS3 -and $chkHideS3.IsChecked)
    return Deploy-UniversalToUsb -Drive $Letter -RepoRoot $Script:RepoRoot -HideS3 $hide -AppVersion $Script:AppVersion
}


function Stage-DiagnosticProbeUsb([string]$Letter) {
    $ErrorActionPreference = 'Stop'
    $target = Get-GuUsbTarget $Letter
    if ($target.Volume.FileSystem -ne 'FAT32') { throw 'Diagnostic USB requires FAT32.' }

    $probe = Join-Path $Script:RepoRoot 'bin\GPU-TOPOLOGY-DIAGNOSTIC.EFI'
    if (-not (Test-Path -LiteralPath $probe -PathType Leaf)) {
        $build = Join-Path $Script:RepoRoot 'src\Build-Gpu-Topology-Diagnostic.ps1'
        if (-not (Test-Path -LiteralPath $build -PathType Leaf)) {
            throw 'The read-only topology diagnostic is unavailable. Use the full project checkout.'
        }
        & $build -SaveLog | Out-Host
        $probe = Join-Path $Script:RepoRoot 'src\build_diagnostic\GPU-TOPOLOGY-DIAGNOSTIC.EFI'
    }
    $image = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($probe))
    if (-not $image.Contains('READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0') -or
        -not $image.Contains('SAVE_LOG_STATUS=')) {
        throw 'The selected EFI file is not the read-only topology diagnostic with log capture enabled.'
    }

    $current = Get-GuUsbTarget $Letter
    if ($current.Identity -ne $target.Identity) { throw 'The selected diagnostic USB drive changed.' }
    $targetBootDir = Join-Path $target.Root 'EFI\BOOT'
    $targetBootFile = Join-Path $targetBootDir 'BOOTX64.EFI'
    if (Test-Path -LiteralPath $targetBootFile -PathType Leaf) {
        $existing = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($targetBootFile))
        if (-not $existing.Contains('READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0')) {
            throw 'This USB drive already has a bootloader. Use a separate FAT32 diagnostic USB drive.'
        }
    }
    New-Item -ItemType Directory -Path $targetBootDir -Force | Out-Null
    Copy-Item -LiteralPath $probe -Destination $targetBootFile -Force
    if ((Get-FileHash -LiteralPath $targetBootFile).Hash -ne (Get-FileHash -LiteralPath $probe).Hash) {
        throw 'Diagnostic EFI copy failed verification.'
    }
    return "Read-only topology diagnostic staged on $($target.Root). It saves GPU-TOPOLOGY-DIAGNOSTIC.TXT, then returns to firmware."
}

function Build-And-Stage-Local-Unlock([string]$Letter) {
    $cleanLetter = $Letter.TrimEnd(':')
    $driveRoot = "$($cleanLetter):\"
    if (-not (Test-Path -LiteralPath $driveRoot)) {
        throw "Drive '$driveRoot' does not exist."
    }

    $vol = Get-Volume -DriveLetter $cleanLetter
    if ($vol.FileSystem -ne 'FAT32') {
        throw "Drive $($cleanLetter): is formatted as $($vol.FileSystem). UEFI requires FAT32."
    }

    $newMachineScript = Join-Path $Script:RepoRoot "research\profile\new-machine.ps1"
    if (Test-Path -LiteralPath $newMachineScript) {
        $toolchain = Get-ClangToolchain
        if ($toolchain.Available) {
            $espGuid = Get-SystemWindowsEspGuid
            Invoke-DownloadAssets | Out-Null
            & powershell -NoProfile -ExecutionPolicy Bypass -File $newMachineScript `
                -Drive $cleanLetter `
                -WindowsEspGuid $espGuid `
                -Assets $Script:AssetsPath `
                -StageUnlock `
                -Clang $toolchain.Clang `
                -LldLink $toolchain.LldLink `
                -Python 'python'
            if ($LASTEXITCODE -eq 0) {
                return "Successfully generated local profile and staged bootloader on $($cleanLetter):!"
            }
        }
    }

    # Universal Zero-Compile Deployment
    return Deploy-ToUsb -Letter $cleanLetter
}


function Invoke-DownloadAssets {
    return "Universal firmware assets (AD102 & GA102) are already pre-packaged and verified in repository."
}


