# SPDX-License-Identifier: GPL-2.0-only
# Trilingual (EN/DE/ZH) wrapper for Start Menu Sleep Button toggle.
$ErrorActionPreference = 'Stop'

$Texts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK - Start Menu Sleep Button Toggle'
        desc = 'Prevents accidental Sleep when using one-shot [U] mode instead of [P].'
        note = 'Does not change power plans, timeouts, or background tasks.'
        missing = 'bin\gpu-unlock.exe not found at {0}.'
        m1 = 'Hide Sleep button    (remove Sleep from Start menu)'
        m2 = 'Restore Sleep button (show Sleep in Start menu again)'
        mq = 'Quit'
        ask = 'Select an option [1-2, Q]'
        err = 'Command failed.'
        restart = 'Restart Windows Explorer in Task Manager (or sign out and back in) to apply immediately.'
        done = 'Done. Press Enter to return to menu...'
        bye = 'Press Enter to exit'
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK - Standby-Schaltfläche im Startmenü'
        desc = 'Verhindert versehentlichen Standby im Einmal-Modus [U] (statt [P]).'
        note = 'Energiesparpläne, Timeouts und Hintergrundaufgaben bleiben unverändert.'
        missing = 'bin\gpu-unlock.exe wurde unter {0} nicht gefunden.'
        m1 = 'Standby ausblenden (im Startmenü verstecken)'
        m2 = 'Standby einblenden (im Startmenü wieder anzeigen)'
        mq = 'Beenden'
        ask = 'Auswahl [1-2, Q]'
        err = 'Das hat nicht geklappt.'
        restart = 'Starte den Windows-Explorer im Task-Manager neu (oder melde dich ab und wieder an), damit es sofort greift.'
        done = 'Fertig. Drücke Enter für das Menü...'
        bye = 'Drücke Enter zum Beenden'
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK - 开始菜单睡眠按钮开关'
        desc = '使用单次模式 [U]（而非 [P]）时，防止误点睡眠导致解锁失效。'
        note = '不会修改电源计划、超时设置或后台任务。'
        missing = '未在 {0} 找到 bin\gpu-unlock.exe。'
        m1 = '隐藏睡眠按钮（从开始菜单移除）'
        m2 = '恢复睡眠按钮（在开始菜单重新显示）'
        mq = '退出'
        ask = '请选择 [1-2, Q]'
        err = '操作失败。'
        restart = '请在任务管理器中重启 Windows 资源管理器（或注销后重新登录）以立即生效。'
        done = '完成。按 Enter 返回菜单...'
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
    & $cli tweak sleep-button status | ForEach-Object { Write-Host "  $_" }
    Write-Host '--------------------------------------------------------------------' -ForegroundColor DarkGray
    Write-Host "  [1] $($T.m1)"
    Write-Host "  [2] $($T.m2)"
    Write-Host "  [Q] $($T.mq)"
    Write-Host ''
    $choice = (Read-Host "  $($T.ask)").Trim()
    if ($choice -match '^[qQ]') { break }
    switch ($choice) {
        '1' {
            & $cli tweak sleep-button hide
            if ($LASTEXITCODE -ne 0) { Write-Host "  $($T.err)" -ForegroundColor Red }
            else { Write-Host "  $($T.restart)" -ForegroundColor Yellow }
            $null = Read-Host "  $($T.done)"
        }
        '2' {
            & $cli tweak sleep-button show
            if ($LASTEXITCODE -ne 0) { Write-Host "  $($T.err)" -ForegroundColor Red }
            else { Write-Host "  $($T.restart)" -ForegroundColor Yellow }
            $null = Read-Host "  $($T.done)"
        }
    }
}
