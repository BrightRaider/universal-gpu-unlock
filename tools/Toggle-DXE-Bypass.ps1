# SPDX-License-Identifier: GPL-2.0-only
# Toggle \GPU-UNLOCK\DISABLE.FLG (or \AD102-UNLOCK\DISABLE.FLG) and clear stuck DXE_PEND.CNT.
$ErrorActionPreference = 'Stop'

function Get-GuUnlockRoots {
    $found = @()
    foreach ($d in [IO.DriveInfo]::GetDrives()) {
        if (-not $d.IsReady) { continue }
        $root = $d.RootDirectory.FullName
        foreach ($sub in 'GPU-UNLOCK', 'AD102-UNLOCK') {
            $candidate = Join-Path $root $sub
            if (Test-Path -LiteralPath $candidate -PathType Container) {
                $found += [pscustomobject]@{ Path = $candidate; Source = $root }
                break
            }
        }
    }
    return $found
}

$mountedTemp = $null
try {
    $roots = @(Get-GuUnlockRoots)
    if (-not $roots.Count) {
        $used = @([IO.DriveInfo]::GetDrives() | ForEach-Object { $_.Name.Substring(0, 1).ToUpperInvariant() })
        $freeLetter = ([char[]]([char]'Z'..[char]'S') | ForEach-Object { [string]$_ } | Where-Object { $used -notcontains $_ } | Select-Object -First 1)
        if ($freeLetter) {
            $mountDrive = "${freeLetter}:"
            $null = & mountvol.exe $mountDrive /S 2>$null
            if ($LASTEXITCODE -eq 0) {
                $mountedTemp = $mountDrive
                $roots = @(Get-GuUnlockRoots)
            }
        }
    }
    if (-not $roots.Count) {
        Write-Host ''
        Write-Host '  No GPU-UNLOCK folder found on any mounted drive or EFI partition.' -ForegroundColor Yellow
        Write-Host '  Insert your USB stick or run Setup.bat [1] first.'
        Write-Host ''
        $null = Read-Host '  Press Enter to exit'
        exit 1
    }

    while ($true) {
        Clear-Host
        Write-Host '====================================================================' -ForegroundColor DarkGray
        Write-Host '  UNIVERSAL GPU UNLOCK - DXE Safety Bypass (DISABLE.FLG / DXE_PEND)' -ForegroundColor White
        Write-Host '====================================================================' -ForegroundColor DarkGray
        Write-Host ''
        for ($i = 0; $i -lt $roots.Count; $i++) {
            $p = $roots[$i].Path
            $dis = Test-Path -LiteralPath (Join-Path $p 'DISABLE.FLG')
            $cntFile = Join-Path $p 'DXE_PEND.CNT'
            $cnt = if (Test-Path -LiteralPath $cntFile) {
                $raw = Get-Content -LiteralPath $cntFile -Raw -ErrorAction SilentlyContinue
                if ($null -ne $raw) { $raw.Trim() } else { '0' }
            } else { '0' }
            Write-Host ('  [{0}] {1}' -f ($i + 1), $p) -ForegroundColor Cyan
            Write-Host ('      DISABLE.FLG : {0}' -f $(if ($dis) { 'ON (auto-unlock skipped)' } else { 'OFF (auto-unlock active)' })) -ForegroundColor $(if ($dis) { 'Yellow' } else { 'Green' })
            Write-Host ('      DXE_PEND.CNT: {0}' -f $cnt)
        }
        Write-Host ''
        Write-Host '  [1] Turn DISABLE.FLG ON  (skip DXE auto-unlock safely)'
        Write-Host '  [2] Turn DISABLE.FLG OFF (re-enable DXE auto-unlock)'
        Write-Host '  [3] Clear DXE_PEND.CNT   (reset incomplete-boot counter)'
        Write-Host '  [Q] Exit'
        Write-Host ''
        $choice = (Read-Host '  Select an option').Trim()
        if ($choice -match '^[qQ]') { break }
        if ($choice -notin '1', '2', '3') { continue }

        $target = $roots[0]
        if ($roots.Count -gt 1) {
            $idxRaw = (Read-Host ("  Which folder [1-{0}]?" -f $roots.Count)).Trim()
            if ($idxRaw -notmatch '^\d+$' -or [int]$idxRaw -lt 1 -or [int]$idxRaw -gt $roots.Count) { continue }
            $target = $roots[[int]$idxRaw - 1]
        }
        $flagPath = Join-Path $target.Path 'DISABLE.FLG'
        $cntPath = Join-Path $target.Path 'DXE_PEND.CNT'
        switch ($choice) {
            '1' {
                [IO.File]::WriteAllText($flagPath, "GPU_UNLOCK_DISABLED`r`n", [Text.Encoding]::ASCII)
                Write-Host ("  Enabled DISABLE.FLG on {0}" -f $target.Path) -ForegroundColor Yellow
                Start-Sleep -Seconds 1
            }
            '2' {
                if (Test-Path -LiteralPath $flagPath) { Remove-Item -LiteralPath $flagPath -Force }
                Write-Host ("  Removed DISABLE.FLG from {0}" -f $target.Path) -ForegroundColor Green
                Start-Sleep -Seconds 1
            }
            '3' {
                if (Test-Path -LiteralPath $cntPath) { Remove-Item -LiteralPath $cntPath -Force }
                Write-Host ("  Cleared DXE_PEND.CNT from {0}" -f $target.Path) -ForegroundColor Green
                Start-Sleep -Seconds 1
            }
        }
    }
} finally {
    if ($mountedTemp) {
        $null = & mountvol.exe $mountedTemp /D 2>$null
    }
}
