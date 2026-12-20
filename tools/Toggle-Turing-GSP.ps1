# SPDX-License-Identifier: GPL-2.0-only
# Trilingual (EN/DE/ZH) wrapper for Turing EnableGpuFirmware=1 toggle.
$ErrorActionPreference = 'Stop'

$Texts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK - RTX 20 (Turing) GSP Firmware Toggle'
        desc = 'Sets EnableGpuFirmware=1 so RTX 20 cards work cleanly with the unlock in Windows.'
        note = 'RTX 30 and RTX 40 already use GSP mode automatically.'
        missing = 'bin\gpu-unlock.exe not found at {0}.'
        m1 = 'Enable GSP mode  (EnableGpuFirmware = 1, needed for RTX 20)'
        m2 = 'Restore default  (CPU-RM mode)'
        m3 = 'Run check        (Check-GPU-Unlock.bat)'
        mq = 'Quit'
        ask = 'Select an option [1-3, Q]'
        err = 'Command failed.'
        done = 'Done. Restart Windows for the change to take effect. Press Enter...'
        bye = 'Press Enter to exit'
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK - RTX 20 (Turing) GSP-Modus'
        desc = 'Setzt EnableGpuFirmware=1, damit RTX-20-Karten unter Windows sauber mit dem Unlock laufen.'
        note = 'RTX 30 und RTX 40 nutzen den GSP-Modus schon automatisch.'
        missing = 'bin\gpu-unlock.exe wurde unter {0} nicht gefunden.'
        m1 = 'GSP-Modus einschalten    (EnableGpuFirmware = 1, nötig für RTX 20)'
        m2 = 'Standard wiederherstellen (CPU-RM-Modus)'
        m3 = 'Prüfung starten          (Check-GPU-Unlock.bat)'
        mq = 'Beenden'
        ask = 'Auswahl [1-3, Q]'
        err = 'Das hat nicht geklappt.'
        done = 'Fertig. Starte Windows neu, damit die Änderung greift. Drücke Enter...'
        bye = 'Drücke Enter zum Beenden'
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK - RTX 20 (Turing) GSP 模式开关'
        desc = '设置 EnableGpuFirmware=1，让 RTX 20 显卡在 Windows 下正常使用解锁。'
        note = 'RTX 30 和 RTX 40 已自动使用 GSP 模式。'
        missing = '未在 {0} 找到 bin\gpu-unlock.exe。'
        m1 = '开启 GSP 模式（EnableGpuFirmware = 1，RTX 20 必需）'
        m2 = '恢复默认设置（CPU-RM 模式）'
        m3 = '运行检查（Check-GPU-Unlock.bat）'
        mq = '退出'
        ask = '请选择 [1-3, Q]'
        err = '操作失败。'
        done = '完成。请重启 Windows 使更改生效。按 Enter 继续...'
        bye = '按 Enter 退出'
    }
}
$two = [Globalization.CultureInfo]::CurrentUICulture.Name.Split('-')[0].ToLowerInvariant()
$T = $Texts[$(if ($Texts.ContainsKey($two)) { $two } else { 'en' })]

$toolsDir = Split-Path -Parent $PSCommandPath
$repoRoot = Split-Path -Parent $toolsDir
$cli = @((Join-Path $repoRoot 'bin\gpu-unlock.exe'), (Join-Path $toolsDir 'bin\gpu-unlock.exe')) |
    Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $cli) {
    Write-Host ($T.missing -f (Join-Path $repoRoot 'bin\gpu-unlock.exe')) -ForegroundColor Red
    $null = Read-Host $T.bye
    exit 1
}

while ($true) {
    Clear-Host
    Write-Host '====================================================================' -ForegroundColor DarkGray
    Write-Host "  $($T.title)" -ForegroundColor White
    Write-Host '====================================================================' -ForegroundColor DarkGray
    Write-Host "  $($T.desc)"
    Write-Host "  $($T.note)" -ForegroundColor DarkGray
    Write-Host '--------------------------------------------------------------------' -ForegroundColor DarkGray
    & $cli tweak gsp status | ForEach-Object { Write-Host "  $_" }
    Write-Host '--------------------------------------------------------------------' -ForegroundColor DarkGray
    Write-Host "  [1] $($T.m1)"
    Write-Host "  [2] $($T.m2)"
    Write-Host "  [3] $($T.m3)"
    Write-Host "  [Q] $($T.mq)"
    Write-Host ''
    $choice = (Read-Host "  $($T.ask)").Trim()
    if ($choice -match '^[qQ]') { break }
    switch ($choice) {
        '1' {
            & $cli tweak gsp enable
            if ($LASTEXITCODE -ne 0) { Write-Host "  $($T.err)" -ForegroundColor Red }
            $null = Read-Host "  $($T.done)"
        }
        '2' {
            & $cli tweak gsp disable
            if ($LASTEXITCODE -ne 0) { Write-Host "  $($T.err)" -ForegroundColor Red }
            $null = Read-Host "  $($T.done)"
        }
        '3' {
            $chk = Join-Path $repoRoot 'Check-GPU-Unlock.bat'
            if (Test-Path -LiteralPath $chk) { Start-Process -FilePath $chk }
        }
    }
}
