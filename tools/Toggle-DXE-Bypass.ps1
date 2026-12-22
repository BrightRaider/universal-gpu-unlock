# SPDX-License-Identifier: GPL-2.0-only
# Trilingual (EN/DE/ZH) toggle for \GPU-UNLOCK\DISABLE.FLG and DXE_PEND.CNT.
$ErrorActionPreference = 'Stop'

$Texts = @{
    en = @{
        title = 'PAUSE THE AUTOMATIC UNLOCK'
        none1 = 'I found no automatic unlock on this PC, so there is nothing to pause.'
        none2 = 'Does it start from your USB stick? Then plug it in and open this window again.'
        bye = 'Press Enter to close this window'
        now_on = 'Right now: ON. Your card is unlocked at every start.'
        now_off = 'Right now: PAUSED. Your card starts without the unlock, as from the factory.'
        stick = 'The automatic unlock is not installed on this PC. The pause only counts if it starts from the USB stick.'
        m1 = 'Pause'
        m2 = 'Switch on again'
        m3 = 'Reset the counter for interrupted starts ({0} of 3)'
        mq = 'Close, change nothing'
        ask = 'Your choice'
        did_on = 'DONE. From the next start, the unlock is paused. Everything stays installed.'
        did_off = 'DONE. From the next start, your card is unlocked again.'
        did_clr = 'DONE. The counter is back to 0.'
        failed = 'That did not work: {0}'
        restart = 'Save your work first. Restart now? (y/N)'
    }
    de = @{
        title = 'AUTOMATISCHE ENTSPERRUNG PAUSIEREN'
        none1 = 'Auf diesem PC ist keine automatische Entsperrung. Es gibt also nichts zu pausieren.'
        none2 = 'Startet sie von deinem USB-Stick? Dann stecke ihn ein und öffne dieses Fenster noch einmal.'
        bye = 'Drücke Enter, um das Fenster zu schließen'
        now_on = 'Zurzeit: AN. Deine Karte wird bei jedem Start entsperrt.'
        now_off = 'Zurzeit: PAUSIERT. Deine Karte startet ohne Entsperrung, wie ab Werk.'
        stick = 'Auf diesem PC ist die automatische Entsperrung nicht eingerichtet. Die Pause zählt nur, wenn sie vom USB-Stick startet.'
        m1 = 'Pausieren'
        m2 = 'Wieder einschalten'
        m3 = 'Zähler für abgebrochene Starts zurücksetzen ({0} von 3)'
        mq = 'Schließen, nichts ändern'
        ask = 'Deine Wahl'
        did_on = 'FERTIG. Ab dem nächsten Start ist die Entsperrung pausiert. Eingerichtet bleibt alles.'
        did_off = 'FERTIG. Ab dem nächsten Start wird deine Karte wieder entsperrt.'
        did_clr = 'FERTIG. Der Zähler steht wieder auf 0.'
        failed = 'Das hat nicht geklappt: {0}'
        restart = 'Speichere vorher deine Arbeit. Jetzt neu starten? (j/N)'
    }
    zh = @{
        title = '暂停自动解锁'
        none1 = '这台电脑上没有自动解锁，所以没有什么可以暂停。'
        none2 = '它是从 U 盘启动的吗？请插入 U 盘，然后重新打开此窗口。'
        bye = '按 Enter 关闭窗口'
        now_on = '当前：已开启。每次启动都会解锁显卡。'
        now_off = '当前：已暂停。显卡启动时不解锁，与出厂状态相同。'
        stick = '这台电脑上没有安装自动解锁。只有从 U 盘启动时，暂停才有效。'
        m1 = '暂停'
        m2 = '重新开启'
        m3 = '重置未完成启动的计数（{0}/3）'
        mq = '关闭，不做更改'
        ask = '请选择'
        did_on = '完成。从下次启动起，解锁会暂停。已安装的内容不变。'
        did_off = '完成。从下次启动起，会重新解锁显卡。'
        did_clr = '完成。计数已归零。'
        failed = '没有成功：{0}'
        restart = '请先保存工作。现在重启吗？(y/N)'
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

# The driver only looks at the drive it starts from. That is the one with the driver in EFI\Drivers.
# Without one, it can only start from the USB stick.
function Get-GuPauseTargets($Roots) {
    $installed = @($Roots | Where-Object {
        $drivers = $_.Path.Substring(0, $_.Path.TrimEnd('\').LastIndexOf('\')) + '\EFI\Drivers'
        [IO.Directory]::Exists($drivers) -and [IO.Directory]::GetFiles($drivers, 'AdaUnlockDx*.efi').Count
    })
    [pscustomobject]@{ Installed = [bool]$installed.Count; Roots = $(if ($installed.Count) { $installed } else { @($Roots) }) }
}

function Get-GuPauseState($Roots) {
    $starts = 0
    foreach ($root in $Roots) {
        $file = $root.Path.TrimEnd('\') + '\DXE_PEND.CNT'
        $number = 0
        if ([IO.File]::Exists($file) -and [int]::TryParse([IO.File]::ReadAllText($file).Trim(), [ref]$number)) { $starts = [Math]::Max($starts, $number) }
    }
    [pscustomobject]@{
        Paused = [bool]@($Roots | Where-Object { [IO.File]::Exists($_.Path.TrimEnd('\') + '\DISABLE.FLG') }).Count
        Starts = $starts
    }
}

function Remove-GuUnlockFile($Roots, [string]$Name) {
    foreach ($root in $Roots) {
        $file = $root.Path.TrimEnd('\') + '\' + $Name
        if ([IO.File]::Exists($file)) { [IO.File]::Delete($file) }
    }
}

# Returns $true if the PC should restart.
function Show-GuPauseMenu($Roots) {
    $target = Get-GuPauseTargets $Roots
    while ($true) {
        $state = Get-GuPauseState $target.Roots
        Clear-Host
        Write-Host ('=' * 74) -ForegroundColor DarkGray
        Write-Host "  $($T.title)" -ForegroundColor White
        Write-Host ('=' * 74) -ForegroundColor DarkGray
        Write-Host ''
        if ($state.Paused) { Write-Host "  $($T.now_off)" -ForegroundColor Yellow } else { Write-Host "  $($T.now_on)" -ForegroundColor Green }
        if (-not $target.Installed) { Write-Host "  $($T.stick)" -ForegroundColor Yellow }
        Write-Host ''
        # Only what makes sense now. Both numbers always work.
        if ($state.Paused) { Write-Host "  [2] $($T.m2)" } else { Write-Host "  [1] $($T.m1)" }
        if ($state.Starts) { Write-Host "  [3] $($T.m3 -f $state.Starts)" }
        Write-Host "  [Q] $($T.mq)"
        Write-Host ''
        Write-Host "  DISABLE.FLG: $(($target.Roots | ForEach-Object { $_.Source }) -join ', ')" -ForegroundColor DarkGray
        Write-Host ''
        $choice = "$(Read-Host "  $($T.ask)")".Trim()
        if (-not $choice -or $choice -match '^[qQ]') { return $false }
        if ($choice -notin '1', '2', '3') { continue }
        Write-Host ''
        try {
            switch ($choice) {
                '1' { foreach ($root in $target.Roots) { [IO.File]::WriteAllText($root.Path.TrimEnd('\') + '\DISABLE.FLG', "GPU_UNLOCK_DISABLED`r`n", [Text.Encoding]::ASCII) } }
                # Every drive, so that no forgotten pause is left on a stick.
                '2' { Remove-GuUnlockFile $Roots 'DISABLE.FLG' }
                '3' { Remove-GuUnlockFile $Roots 'DXE_PEND.CNT' }
            }
        } catch {
            Write-Host "  $($T.failed -f $_.Exception.Message)" -ForegroundColor Red
            $null = Read-Host "  $($T.bye)"
            return $false
        }
        Write-Host "  $($T[@{ '1' = 'did_on'; '2' = 'did_off'; '3' = 'did_clr' }[$choice]])" -ForegroundColor Green
        Write-Host ''
        if ($choice -eq '3') { $null = Read-Host "  $($T.bye)"; return $false }
        return "$(Read-Host "  $($T.restart)")" -match '^\s*[yYjJ]'
    }
}

if ($args -contains '-LoadOnly') { return }

$restart = $false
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

    $restart = Show-GuPauseMenu $roots
} finally {
    if ($mountedTemp) {
        $null = & mountvol.exe $mountedTemp /D 2>$null
    }
}
if ($restart) { & "$env:SystemRoot\System32\shutdown.exe" /r /t 3 }
