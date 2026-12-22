# SPDX-License-Identifier: GPL-2.0-only
# Trilingual (EN/DE/ZH) toggle for \GPU-UNLOCK\DISABLE.FLG and DXE_PEND.CNT.
$ErrorActionPreference = 'Stop'

$Texts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK - DXE Safety Bypass'
        none1 = 'No GPU-UNLOCK folder found on any mounted drive or EFI partition.'
        none2 = 'Insert your USB stick or run Setup.bat [1] first.'
        bye = 'Press Enter to exit'
        flag_on = 'ON (auto-unlock skipped)'
        flag_off = 'OFF (auto-unlock active)'
        m1 = 'Turn DISABLE.FLG ON  (skip DXE auto-unlock safely)'
        m2 = 'Turn DISABLE.FLG OFF (re-enable DXE auto-unlock)'
        m3 = 'Clear DXE_PEND.CNT   (reset incomplete-boot counter)'
        mq = 'Quit'
        ask = 'Select an option'
        which = 'Which folder [1-{0}]?'
        did_on = 'Enabled DISABLE.FLG on {0}'
        did_off = 'Removed DISABLE.FLG from {0}'
        did_clr = 'Cleared DXE_PEND.CNT from {0}'
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK - DXE-Schutzschalter'
        none1 = 'Kein GPU-UNLOCK-Ordner auf einem Laufwerk oder der EFI-Partition gefunden.'
        none2 = 'Stecke deinen USB-Stick ein oder starte zuerst Setup.bat [1].'
        bye = 'Drücke Enter zum Beenden'
        flag_on = 'AN (Auto-Unlock pausiert)'
        flag_off = 'AUS (Auto-Unlock aktiv)'
        m1 = 'DISABLE.FLG AN  (Auto-Unlock sicher pausieren)'
        m2 = 'DISABLE.FLG AUS (Auto-Unlock wieder einschalten)'
        m3 = 'DXE_PEND.CNT löschen (Fehlerzähler zurücksetzen)'
        mq = 'Beenden'
        ask = 'Auswahl eingeben'
        which = 'Welcher Ordner [1-{0}]?'
        did_on = 'DISABLE.FLG aktiviert in {0}'
        did_off = 'DISABLE.FLG entfernt aus {0}'
        did_clr = 'DXE_PEND.CNT gelöscht aus {0}'
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK - DXE 安全开关'
        none1 = '未在任何已挂载磁盘或 EFI 分区中找到 GPU-UNLOCK 文件夹。'
        none2 = '请先插入 U 盘或运行 Setup.bat [1]。'
        bye = '按 Enter 退出'
        flag_on = '已开启（跳过自动解锁）'
        flag_off = '已关闭（自动解锁生效）'
        m1 = '开启 DISABLE.FLG（安全暂停自动解锁）'
        m2 = '关闭 DISABLE.FLG（重新开启自动解锁）'
        m3 = '清除 DXE_PEND.CNT（重置未完成启动计数）'
        mq = '退出'
        ask = '请输入选项'
        which = '选择哪个文件夹 [1-{0}]？'
        did_on = '已在 {0} 启用 DISABLE.FLG'
        did_off = '已从 {0} 移除 DISABLE.FLG'
        did_clr = '已从 {0} 清除 DXE_PEND.CNT'
    }
}
$two = [Globalization.CultureInfo]::CurrentUICulture.Name.Split('-')[0].ToLowerInvariant()
$lang = if ($Texts.ContainsKey($two)) { $two } else { 'en' }
$T = $Texts[$lang]

function Get-GuVolumeGuidKey([string]$PathOrGuid) {
    if (-not $PathOrGuid) { return '' }
    if ($PathOrGuid -match '(?i)(volume\{[0-9a-f-]+\})') {
        return ('\\?\' + $Matches[1].ToLowerInvariant() + '\')
    }
    return $PathOrGuid.Trim().TrimEnd('\').ToLowerInvariant()
}

function Merge-GuUnlockRoots($Candidates) {
    $byKey = [ordered]@{}
    foreach ($c in @($Candidates | Where-Object { $_ })) {
        $key = if ($c.VolumeGuid) { Get-GuVolumeGuidKey $c.VolumeGuid } else { Get-GuVolumeGuidKey $c.Path }
        if (-not $key) { continue }
        $hasLetter = ($c.Source -match '^[A-Za-z]:\\')
        if (-not $byKey.Contains($key)) {
            $byKey[$key] = $c
        } else {
            $existingHasLetter = ($byKey[$key].Source -match '^[A-Za-z]:\\')
            if ($hasLetter -and -not $existingHasLetter) {
                $byKey[$key] = $c
            }
        }
    }
    return @($byKey.Values)
}

function Get-GuUnlockRoots([string]$MountedEspDrive = '', [string]$MountedEspGuid = '') {
    $candidates = @()
    $volGuidByLetter = @{}
    $allVols = @()
    try {
        $allVols = @(Get-Volume -ErrorAction SilentlyContinue)
    } catch { }
    foreach ($v in $allVols) {
        if ($v.DriveLetter -and $v.Path) {
            $volGuidByLetter[([string]$v.DriveLetter).ToUpperInvariant()] = [string]$v.Path
        }
    }

    foreach ($d in [IO.DriveInfo]::GetDrives()) {
        if (-not $d.IsReady) { continue }
        $root = $d.RootDirectory.FullName
        $letter = $root.Substring(0, 1).ToUpperInvariant()
        $vGuid = if ($MountedEspDrive -and ($root.TrimEnd('\').ToUpperInvariant() -eq $MountedEspDrive.ToUpperInvariant())) {
            $MountedEspGuid
        } elseif ($volGuidByLetter.ContainsKey($letter)) {
            $volGuidByLetter[$letter]
        } else {
            ''
        }
        $srcLabel = if ($MountedEspDrive -and ($root.TrimEnd('\').ToUpperInvariant() -eq $MountedEspDrive.ToUpperInvariant())) {
            "$root (ESP)"
        } else {
            $root
        }
        foreach ($sub in 'GPU-UNLOCK', 'AD102-UNLOCK') {
            $candidate = $root.TrimEnd('\') + '\' + $sub
            if ([IO.Directory]::Exists($candidate)) {
                $candidates += [pscustomobject]@{ Path = $candidate; Source = $srcLabel; VolumeGuid = $vGuid; IsHidden = $false }
                break
            }
        }
    }

    foreach ($v in $allVols) {
        if ($v.DriveLetter) { continue }
        if (-not $v.Path -or -not $v.FileSystem) { continue }
        if ($v.FileSystem.ToUpperInvariant() -notin 'FAT32', 'FAT', 'EXFAT') { continue }
        $vRoot = ([string]$v.Path).TrimEnd('\') + '\'
        foreach ($sub in 'GPU-UNLOCK', 'AD102-UNLOCK') {
            $candidate = $vRoot + $sub
            if ([IO.Directory]::Exists($candidate)) {
                $lbl = if ($v.FileSystemLabel) { "$($v.FileSystemLabel) (hidden)" } else { "$vRoot (hidden)" }
                $candidates += [pscustomobject]@{ Path = $candidate; Source = $lbl; VolumeGuid = [string]$v.Path; IsHidden = $true }
                break
            }
        }
    }

    return @(Merge-GuUnlockRoots $candidates)
}

if ($args -contains '-LoadOnly') { return }

$mountedTemp = $null
$mountedEspGuid = ''
try {
    $used = @([IO.DriveInfo]::GetDrives() | ForEach-Object { $_.Name.Substring(0, 1).ToUpperInvariant() })
    $freeLetter = ([char[]]([char]'Z'..[char]'S') | ForEach-Object { [string]$_ } | Where-Object { $used -notcontains $_ } | Select-Object -First 1)
    if ($freeLetter) {
        $mountDrive = "${freeLetter}:"
        $null = & mountvol.exe $mountDrive /S 2>$null
        if ($LASTEXITCODE -eq 0) {
            $mountedTemp = $mountDrive
            $guidOut = (& mountvol.exe $mountDrive /L 2>$null | Out-String).Trim()
            if ($guidOut -match '(?i)(\\\\\?\\Volume\{[0-9a-f-]+\}\\?)') {
                $mountedEspGuid = $Matches[1].TrimEnd('\') + '\'
            }
        }
    }
    $roots = @(Get-GuUnlockRoots -MountedEspDrive $mountedTemp -MountedEspGuid $mountedEspGuid)
    if (-not $roots.Count) {
        Write-Host ''
        Write-Host "  $($T.none1)" -ForegroundColor Yellow
        Write-Host "  $($T.none2)"
        Write-Host ''
        $null = Read-Host "  $($T.bye)"
        exit 1
    }

    while ($true) {
        Clear-Host
        Write-Host '====================================================================' -ForegroundColor DarkGray
        Write-Host "  $($T.title)" -ForegroundColor White
        Write-Host '====================================================================' -ForegroundColor DarkGray
        Write-Host ''
        for ($i = 0; $i -lt $roots.Count; $i++) {
            $p = $roots[$i].Path
            $dis = [IO.File]::Exists($p.TrimEnd('\') + '\DISABLE.FLG')
            $cntFile = $p.TrimEnd('\') + '\DXE_PEND.CNT'
            $cnt = if ([IO.File]::Exists($cntFile)) {
                try {
                    $raw = [IO.File]::ReadAllText($cntFile, [Text.Encoding]::ASCII)
                    if ($null -ne $raw -and $raw.Trim()) { $raw.Trim() } else { '0' }
                } catch { '0' }
            } else { '0' }
            $display = if ($roots[$i].IsHidden) { "$($roots[$i].Source) -> $p" } else { "$p [$($roots[$i].Source)]" }
            Write-Host ('  [{0}] {1}' -f ($i + 1), $display) -ForegroundColor Cyan
            Write-Host ('      DISABLE.FLG : {0}' -f $(if ($dis) { $T.flag_on } else { $T.flag_off })) -ForegroundColor $(if ($dis) { 'Yellow' } else { 'Green' })
            Write-Host ('      DXE_PEND.CNT: {0}' -f $cnt)
        }
        Write-Host ''
        Write-Host "  [1] $($T.m1)"
        Write-Host "  [2] $($T.m2)"
        Write-Host "  [3] $($T.m3)"
        Write-Host "  [Q] $($T.mq)"
        Write-Host ''
        $choice = (Read-Host "  $($T.ask)").Trim()
        if ($choice -match '^[qQ]') { break }
        if ($choice -notin '1', '2', '3') { continue }

        $target = $roots[0]
        if ($roots.Count -gt 1) {
            $idxRaw = (Read-Host ('  ' + ($T.which -f $roots.Count))).Trim()
            if ($idxRaw -notmatch '^\d+$' -or [int]$idxRaw -lt 1 -or [int]$idxRaw -gt $roots.Count) { continue }
            $target = $roots[[int]$idxRaw - 1]
        }
        $flagPath = $target.Path.TrimEnd('\') + '\DISABLE.FLG'
        $cntPath = $target.Path.TrimEnd('\') + '\DXE_PEND.CNT'
        switch ($choice) {
            '1' {
                [IO.File]::WriteAllText($flagPath, "GPU_UNLOCK_DISABLED`r`n", [Text.Encoding]::ASCII)
                Write-Host ('  ' + ($T.did_on -f $target.Path)) -ForegroundColor Yellow
                Start-Sleep -Seconds 1
            }
            '2' {
                if ([IO.File]::Exists($flagPath)) { [IO.File]::Delete($flagPath) }
                Write-Host ('  ' + ($T.did_off -f $target.Path)) -ForegroundColor Green
                Start-Sleep -Seconds 1
            }
            '3' {
                if ([IO.File]::Exists($cntPath)) { [IO.File]::Delete($cntPath) }
                Write-Host ('  ' + ($T.did_clr -f $target.Path)) -ForegroundColor Green
                Start-Sleep -Seconds 1
            }
        }
    }
} finally {
    if ($mountedTemp) {
        $null = & mountvol.exe $mountedTemp /D 2>$null
    }
}
