# Universal GPU Unlock - Undo everything on this PC
# Author: BrightRaider
# SPDX-License-Identifier: GPL-2.0-only
#
# Removes the automatic unlock and its Windows settings, then deletes the extra partition
# GPU_UNLOCK and gives its space back to the drive before it.
# -DryRun only shows what would happen.

[CmdletBinding()]
param([switch]$DryRun, [switch]$FunctionsOnly)

# All texts are in Setup-AdaUnlock.ps1 (English, German, Chinese).
. (Join-Path $PSScriptRoot 'Setup-AdaUnlock.ps1') -LoadOnly

$GuBasicData = '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}'

# Names in the main folder and in EFI that this project or Windows itself creates there.
function Get-GuForeignEntries([string[]]$Entries) {
    $own = 'EFI', 'GPU-UNLOCK', 'AD102-UNLOCK', 'AD102-ASSETS', 'GA102-ASSETS', 'TU102-ASSETS',
        'System Volume Information', '$RECYCLE.BIN', 'EFI\BOOT', 'EFI\Drivers', 'EFI\GPU-UNLOCK'
    @($Entries | Where-Object { $_ -and $own -notcontains $_ })
}

# What happens with the extra partition. Action: 'none' (there is none), 'keep' (it must stay,
# Reason says why) or 'delete'. Grow is the drive that gets the space back, if there is one.
# $Found comes from Get-GuUnlockPartition, $OnDisk are all partitions of the same disk.
function Get-GuUndoPlan($Found, $OnDisk, [string[]]$Entries) {
    function New-Plan([string]$Action, [string]$Reason = '', $Target = $null, $Grow = $null, [long]$GrowTo = 0) {
        [pscustomobject]@{ Action = $Action; Reason = $Reason; Target = $Target; Grow = $Grow; GrowTo = $GrowTo }
    }
    $found = @($Found | Where-Object { $_ })
    if (-not $found.Count) { return New-Plan 'none' }
    if ($found.Count -gt 1) { return New-Plan 'keep' 'undo_many' }
    $target = $found[0].Partition
    if ($target.IsBoot -or $target.IsSystem -or $target.GptType -ne $GuBasicData -or $target.Size -gt 2GB -or -not $target.Guid) {
        return New-Plan 'keep' 'undo_strange'
    }
    if (@(Get-GuForeignEntries $Entries).Count) { return New-Plan 'keep' 'undo_foreign' }
    # Only the drive directly before it can grow into the space.
    $before = @($OnDisk | Where-Object { $_.Offset -lt $target.Offset } | Sort-Object Offset)[-1]
    $gap = if ($before) { $target.Offset - ($before.Offset + $before.Size) } else { -1 }
    if ($before -and $before.DriveLetter -and $before.GptType -eq $GuBasicData -and $gap -ge 0 -and $gap -lt 2MB) {
        return New-Plan 'delete' '' $target $before ($target.Offset + $target.Size - $before.Offset)
    }
    New-Plan 'delete' '' $target
}

# Deletes the partition of $Plan and lets the drive before it grow. $Now is a second look at the
# drives right before the change: it must still be the same partition with the same neighbor.
function Remove-GuExtraPartition($Plan, $Now) {
    if ($Now.Action -ne 'delete' -or $Now.Target.Guid -ne $Plan.Target.Guid -or $Now.Target.Offset -ne $Plan.Target.Offset -or
        $Now.Target.Size -ne $Plan.Target.Size -or $Now.Target.DiskNumber -ne $Plan.Target.DiskNumber -or
        "$($Now.Grow.Guid)" -ne "$($Plan.Grow.Guid)") {
        throw 'The drives have changed.'
    }
    Remove-Partition -InputObject $Now.Target -Confirm:$false -ErrorAction Stop
    Write-Host "  [OK] $(Get-GuText 'undo_ok2')" -ForegroundColor Green
    if (-not $Now.Grow) { return }
    try {
        $grow = Get-Partition -DiskNumber $Now.Grow.DiskNumber -PartitionNumber $Now.Grow.PartitionNumber -ErrorAction Stop
        if ($grow.Guid -ne $Now.Grow.Guid) { throw 'The drives have changed.' }
        $size = [math]::Min($Now.GrowTo, (Get-PartitionSupportedSize -InputObject $grow -ErrorAction Stop).SizeMax)
        if ($size -gt $grow.Size) { Resize-Partition -InputObject $grow -Size $size -ErrorAction Stop }
        Write-Host "  [OK] $(Get-GuText 'undo_ok3' $Now.Grow.DriveLetter)" -ForegroundColor Green
    } catch {
        Write-Host "  $(Get-GuText 'undo_free')" -ForegroundColor Yellow
        throw
    }
}

if ($FunctionsOnly) { return }

$repoRoot = Split-Path -Parent $PSScriptRoot
$cli = Join-Path $repoRoot 'bin\gpu-unlock.exe'

function Stop-GuUndo([string]$Text, [int]$Code, [string]$Number = '') {
    Write-Host ''
    Write-Host "  $Text" -ForegroundColor $(if ($Code) { 'Red' } else { 'Yellow' })
    if ($Number) { Write-Host "  $(Get-GuText 'help_nr' $Number)" -ForegroundColor Cyan }
    Write-Host ''
    if (-not $DryRun) { $null = Read-Host "  $(Get-GuText 'bye')" }
    exit $Code
}

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin -and -not $DryRun) {
    Write-Host "  $(Get-GuText 'admin')" -ForegroundColor Cyan
    try { Start-Process powershell.exe -Verb RunAs -ErrorAction Stop -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`"" }
    catch { Stop-GuUndo (Get-GuText 'stopped') 0 }
    exit 0
}

function Get-GuCurrentUndoPlan {
    $found = @(Get-GuUnlockPartition)
    $entries = @()
    $onDisk = @()
    if ($found.Count -eq 1) {
        $root = ([string]$found[0].Volume.Path).TrimEnd('\') + '\'
        # A folder that cannot be read counts as foreign, so the partition stays.
        try {
            $entries = @([IO.Directory]::GetFileSystemEntries($root) | ForEach-Object { [IO.Path]::GetFileName($_) })
            if ($entries -contains 'EFI') { $entries += [IO.Directory]::GetFileSystemEntries("${root}EFI") | ForEach-Object { 'EFI\' + [IO.Path]::GetFileName($_) } }
        } catch { $entries = @('?') }
        $onDisk = @(Get-Partition -DiskNumber $found[0].Partition.DiskNumber -ErrorAction SilentlyContinue)
    }
    Get-GuUndoPlan $found $onDisk $entries
}

if (-not $DryRun) { Clear-Host }
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host "  $(Get-GuText 'undo_title')" -ForegroundColor White
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host ''
if (-not (Test-Path -LiteralPath $cli)) { Stop-GuUndo (Get-GuText 'cli_missing') 1 'E15' }

$plan = Get-GuCurrentUndoPlan
Write-Host "  $(Get-GuText 'undo_what')" -ForegroundColor Cyan
Write-Host "  - $(Get-GuText 'undo_unlock')"
Write-Host "  - $(Get-GuText 'undo_windows')"
if ($plan.Action -eq 'delete') {
    Write-Host "  - $(Get-GuText 'undo_part' ([math]::Round($plan.Target.Size / 1MB)))"
    if ($plan.Grow) { Write-Host "  - $(Get-GuText 'undo_grow' $plan.Grow.DriveLetter)" }
    else { Write-Host "  - $(Get-GuText 'undo_free')" }
} elseif ($plan.Action -eq 'keep') {
    Write-Host "  - $(Get-GuText $plan.Reason)" -ForegroundColor Yellow
}
Write-Host ''
Write-Host "  $(Get-GuText 'undo_files')"
Write-Host ''
if ($DryRun) { exit 0 }
if ((Read-Host "  $(Get-GuText 'undo_ask')").Trim() -ne (Get-GuText 'fmt_word')) { Stop-GuUndo (Get-GuText 'stopped') 0 }
Write-Host ''

$output = @(& $cli uninstall --include-esp --clean-windows 2>&1 | ForEach-Object { "$_" })
if ($LASTEXITCODE -ne 0) { Stop-GuUndo (Get-GuText 'failed' ($output -join ' ')) 1 'E22' }
Write-Host "  [OK] $(Get-GuText 'undo_ok1')" -ForegroundColor Green

if ($plan.Action -eq 'delete') {
    try { Remove-GuExtraPartition $plan (Get-GuCurrentUndoPlan) }
    catch { Stop-GuUndo (Get-GuText 'failed' $_.Exception.Message) 1 'E22' }
}
Write-Host ''
Write-Host "  $(Get-GuText 'undo_done')" -ForegroundColor Green
Write-Host "  $(Get-GuText 'undo_key')"
Write-Host ''
$null = Read-Host "  $(Get-GuText 'bye')"
exit 0
