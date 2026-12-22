# SPDX-License-Identifier: GPL-2.0-only
# Trilingual (EN/DE/ZH) helper that restores a split/modified USB stick back to one full-size exFAT partition.
param(
    [int]$DiskNumber = -1,
    [switch]$DryRun,
    [switch]$LoadOnly
)
$ErrorActionPreference = 'Stop'

$Texts = @{
    en = @{
        title = 'UNIVERSAL GPU UNLOCK - Restore USB Stick to Full Size'
        desc = 'Removes all partitions on a USB stick and creates ONE full-size exFAT drive.'
        none = 'No writable removable USB sticks found.'
        pick = 'Which USB stick should be restored? Enter number (or Q to quit)'
        same = 'This script is running from that USB stick. Copy this folder to your PC first and run it there.'
        warn = 'WARNING: ALL files and partitions on Disk #{0} ({1}, {2} GB, {3}) will be PERMANENTLY ERASED!'
        plan = 'New layout: 1 x {0} partition ({1}, {2} GB, style {3}).'
        ask = 'Type DELETE to restore this stick, or press Enter to cancel'
        word = 'DELETE'
        stopped = 'Cancelled. Nothing was changed.'
        running = 'Restoring USB stick to one full-size exFAT partition...'
        done = 'DONE. Your USB stick is back to one full-size exFAT drive ({0}).'
        failed = 'Restore failed: {0}'
        dry = 'DRY RUN: No changes were made to the disk.'
        bye = 'Press Enter to exit'
    }
    de = @{
        title = 'UNIVERSAL GPU UNLOCK - USB-Stick zurückstellen'
        desc = 'Entfernt alle Partitionen auf einem USB-Stick und legt EINE volle exFAT-Partition an.'
        none = 'Kein beschreibbarer USB-Stick gefunden.'
        pick = 'Welcher USB-Stick soll zurückgestellt werden? Nummer eingeben (oder Q zum Beenden)'
        same = 'Dieses Skript läuft gerade von diesem USB-Stick. Kopiere den Ordner erst auf den PC und starte es dort.'
        warn = 'WARNUNG: ALLE Dateien und Partitionen auf Datenträger #{0} ({1}, {2} GB, {3}) werden DAUERHAFT GELÖSCHT!'
        plan = 'Neues Layout: 1 x {0}-Partition ({1}, {2} GB, Stil {3}).'
        ask = 'Tippe LÖSCHEN zum Zurückstellen oder drücke Enter zum Abbrechen'
        word = 'LÖSCHEN'
        stopped = 'Abgebrochen. Es wurde nichts geändert.'
        running = 'Stelle den USB-Stick auf eine volle exFAT-Partition zurück...'
        done = 'FERTIG. Dein USB-Stick ist wieder ein einziges volles exFAT-Laufwerk ({0}).'
        failed = 'Zurückstellen fehlgeschlagen: {0}'
        dry = 'TROCKENLAUF: Am Datenträger wurde nichts geändert.'
        bye = 'Drücke Enter zum Beenden'
    }
    zh = @{
        title = 'UNIVERSAL GPU UNLOCK - 恢复 U 盘完整容量'
        desc = '清除 U 盘上的所有分区，并重新创建一个完整容量的 exFAT 分区。'
        none = '未找到可写的移动 U 盘。'
        pick = '要恢复哪个 U 盘？请输入编号（或输入 Q 退出）'
        same = '此脚本正在从该 U 盘运行。请先把文件夹复制到电脑上再运行。'
        warn = '警告：磁盘 #{0}（{1}，{2} GB，{3}）上的所有文件和分区都会被永久清除！'
        plan = '新布局：1 个 {0} 分区（{1}，{2} GB，{3}）。'
        ask = '输入 DELETE 确认恢复，或直接按 Enter 取消'
        word = 'DELETE'
        stopped = '已取消，未做任何更改。'
        running = '正在将 U 盘恢复为单个完整容量的 exFAT 分区...'
        done = '完成！U 盘已恢复为单个完整容量的 exFAT 分区（{0}）。'
        failed = '恢复失败：{0}'
        dry = '演练模式：未对磁盘做任何更改。'
        bye = '按 Enter 退出'
    }
}

function Get-GuRestoreLang {
    try {
        $cfgPath = Join-Path $env:LOCALAPPDATA 'UniversalGpuUnlock\config.json'
        if (Test-Path -LiteralPath $cfgPath) {
            $cfg = Get-Content -LiteralPath $cfgPath -Raw -Encoding UTF8 | ConvertFrom-Json
            $raw = ([string]$cfg.ui.language).Trim().ToLowerInvariant()
            if ($raw -match '^de') { return 'de' }
            if ($raw -match '^zh') { return 'zh' }
            if ($raw -match '^en') { return 'en' }
        }
    } catch { }
    try {
        $lcid = [System.Globalization.CultureInfo]::CurrentUICulture.LCID -band 0x3ff
        if ($lcid -eq 0x07) { return 'de' }
        if ($lcid -eq 0x04) { return 'zh' }
    } catch { }
    return 'en'
}

$script:GuLang = Get-GuRestoreLang
function Get-GuRText([string]$Key, [object[]]$FmtArgs = @()) {
    $t = $Texts[$script:GuLang][$Key]
    if (-not $t) { $t = $Texts['en'][$Key] }
    if ($FmtArgs.Count) { return ($t -f $FmtArgs) }
    return $t
}

$toolsDir = Split-Path -Parent $PSCommandPath
$repoRoot = if ((Split-Path -Leaf $toolsDir) -eq 'tools') { Split-Path -Parent $toolsDir } else { $toolsDir }
$deployModule = @((Join-Path $toolsDir 'Deploy-UsbCommon.ps1'), (Join-Path $repoRoot 'tools\Deploy-UsbCommon.ps1')) |
    Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $deployModule) { throw 'Deploy-UsbCommon.ps1 not found.' }
. $deployModule

if ($LoadOnly) { return }

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin -and -not $DryRun) {
    try { Start-Process powershell.exe -Verb RunAs -ErrorAction Stop -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -DiskNumber $DiskNumber" }
    catch { Write-Host "  $(Get-GuRText 'stopped')" -ForegroundColor Yellow; exit 1 }
    exit 0
}

Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host "  $(Get-GuRText 'title')" -ForegroundColor White
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host "  $(Get-GuRText 'desc')"
Write-Host ''

$disks = @(Get-Disk | Where-Object { Test-GuSafeRemovableDisk $_ } | Sort-Object Number)
if ($DiskNumber -ge 0) {
    $disks = @($disks | Where-Object { $_.Number -eq $DiskNumber })
}
if (-not $disks.Count) {
    Write-Host "  $(Get-GuRText 'none')" -ForegroundColor Yellow
    if (-not $DryRun) { $null = Read-Host "  $(Get-GuRText 'bye')" }
    exit $(if ($DryRun) { 0 } else { 1 })
}

$selfRoot = ([System.IO.Path]::GetPathRoot($PSCommandPath) | ForEach-Object { $_.TrimEnd('\').ToUpperInvariant() })
$entries = foreach ($d in $disks) {
    $letters = @(Get-Partition -DiskNumber $d.Number -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object { "$($_.DriveLetter):" })
    $sizeGB = [math]::Round($d.Size / 1GB, 1)
    [pscustomobject]@{
        Disk    = $d
        Letters = if ($letters.Count) { $letters -join ', ' } else { '-' }
        LetterArr = $letters
        SizeGB  = $sizeGB
        Model   = if ($d.FriendlyName) { $d.FriendlyName } else { 'USB Drive' }
    }
}

$selected = $entries[0]
if ($entries.Count -gt 1 -and $DiskNumber -lt 0) {
    for ($i = 0; $i -lt $entries.Count; $i++) {
        $e = $entries[$i]
        Write-Host "  [$($i + 1)] Disk #$($e.Disk.Number) - $($e.Model) - $($e.SizeGB) GB ($($e.Letters))"
    }
    Write-Host ''
    do {
        $ans = (Read-Host "  $(Get-GuRText 'pick')").Trim()
        if ($ans -match '^[qQ]') { Write-Host "  $(Get-GuRText 'stopped')"; exit 0 }
    } until ($ans -match '^\d{1,2}$' -and [int]$ans -ge 1 -and [int]$ans -le $entries.Count)
    $selected = $entries[[int]$ans - 1]
}

if ($selected.LetterArr -contains $selfRoot) {
    Write-Host "  $(Get-GuRText 'same')" -ForegroundColor Red
    if (-not $DryRun) { $null = Read-Host "  $(Get-GuRText 'bye')" }
    exit 1
}

$plan = Get-GuUsbRestorePlan -Disk $selected.Disk
Write-Host "  $(Get-GuRText 'warn' @($plan.DiskNumber, $selected.Model, $plan.TotalGB, $selected.Letters))" -ForegroundColor Red
Write-Host "  $(Get-GuRText 'plan' @($plan.FileSystem, $plan.Label, $plan.TotalGB, $plan.PartitionStyle))" -ForegroundColor Cyan
Write-Host ''

if ($DryRun) {
    Write-Host "  $(Get-GuRText 'dry')" -ForegroundColor Green
    exit 0
}

if ((Read-Host "  $(Get-GuRText 'ask')").Trim() -ne (Get-GuRText 'word')) {
    Write-Host "  $(Get-GuRText 'stopped')" -ForegroundColor Yellow
    $null = Read-Host "  $(Get-GuRText 'bye')"
    exit 0
}

Write-Host "  $(Get-GuRText 'running')" -ForegroundColor Cyan
try {
    $freshDisk = Get-Disk -Number $plan.DiskNumber -ErrorAction Stop
    $freshId = if ($freshDisk.UniqueId) { [string]$freshDisk.UniqueId } else { [string]$freshDisk.Path }
    if ($freshId -ne $plan.DiskIdentity -or -not (Test-GuSafeRemovableDisk $freshDisk)) {
        throw 'The selected USB stick changed.'
    }
    if ($freshDisk.PartitionStyle -ne 'RAW') {
        Clear-Disk -Number $plan.DiskNumber -RemoveData -RemoveOEM -Confirm:$false -ErrorAction Stop
    }
    Initialize-Disk -Number $plan.DiskNumber -PartitionStyle $plan.PartitionStyle -ErrorAction Stop
    $newPart = New-Partition -DiskNumber $plan.DiskNumber -UseMaximumSize -AssignDriveLetter -ErrorAction Stop
    $null = Format-Volume -Partition $newPart -FileSystem $plan.FileSystem -NewFileSystemLabel $plan.Label -Confirm:$false -ErrorAction Stop
    $letter = if ($newPart.DriveLetter) { "$($newPart.DriveLetter):\" } else { "Disk #$($plan.DiskNumber)" }
    Write-Host "  $(Get-GuRText 'done' @($letter))" -ForegroundColor Green
} catch {
    Write-Host "  $(Get-GuRText 'failed' @($_.Exception.Message))" -ForegroundColor Red
    $null = Read-Host "  $(Get-GuRText 'bye')"
    exit 1
}
Write-Host ''
$null = Read-Host "  $(Get-GuRText 'bye')"
