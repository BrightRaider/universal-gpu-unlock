# SPDX-License-Identifier: GPL-2.0-only
# Builds and runs the MSVC host tests for UEFI code paths that need EDK2 types
# (driver_nvram.c, boot_io.c). Firmware services are mocked; no hardware is used.
param(
    [string]$VcVars,
    [string]$OutDir
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
. (Join-Path $repo 'src\Find-VcVars.ps1')
$VcVars = Find-VcVars $VcVars
if (-not $OutDir) { $OutDir = Join-Path ([System.IO.Path]::GetTempPath()) 'gu-msvc-host-tests' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$src = Join-Path $repo 'src'
$includes = @('.', 'compat', 'vendor', 'vendor\edk2\Include', 'vendor\edk2\Include\X64') |
    ForEach-Object { '/I"' + (Join-Path $src $_) + '"' }
$flags = '/nologo /W3 /TC /D__KERNEL__ /DGU_UEFI_PORT /DGU_AD104_TRANSACTION /DGU_ENTRY_LATCHED_SS1_FULL /D_CRT_SECURE_NO_WARNINGS /DGU_S3_HOST_TEST=1 ' + ($includes -join ' ')

# Test name -> extra sources from src\ that the test links against.
$tests = [ordered]@{
    'test_driver_nvram'  = @()
    'test_app'           = @()
    'test_dxe_main'      = @()
    'test_boot_select'   = @('sha256.c')
    'test_csm_handover'  = @()
    'test_asset_load'    = @('sha256.c')
    'test_gpu_inventory' = @('gpu_inventory.c')
    'test_gpu_topology'  = @('gpu_topology.c', 'gpu_inventory.c')
    'test_gpu_discovery' = @('gpu_inventory.c')
    'test_turing_local'  = @()
    'test_s3_resume'     = @('s3_resume.c', 's3_facs.c', 'vendor\prep_610.c')
    'test_multi_gpu_second_preflight' = @()
    'test_already_unlocked' = @()
    'test_bar0_guard' = @('profile.c', 'port.c', 'compat.c', 'checks.c', 'sha256.c', 'vendor\vbios_610.c')
    'test_s3_non_identity' = @('port.c', 'compat.c', 'vendor\prep_610.c', 'vendor\layout_610.c', 'vendor\vbios_610.c', 'vendor\gfw_eval.c')
    'test_turing_dmactl_scrub' = @('port.c', 'compat.c', 'vendor\prep_610.c', 'vendor\layout_610.c', 'vendor\vbios_610.c', 'vendor\gfw_eval.c')
    'test_turing_unlock_path'  = @('profile.c', 'port.c', 'compat.c', 'checks.c', 'sha256.c', 'vendor\prep_610.c', 'vendor\layout_610.c', 'vendor\vbios_610.c', 'vendor\gfw_eval.c')
}
$lines = @('@echo off', "call `"$VcVars`" >nul", 'if errorlevel 1 exit /b 1', "set `"GU_REPO_ROOT=$repo`"", "cd /d `"$OutDir`"")
foreach ($test in $tests.Keys) {
    $source = Join-Path $PSScriptRoot "$test.c"
    $extra = ($tests[$test] | ForEach-Object { '"' + (Join-Path $src $_) + '"' }) -join ' '
    $lines += "cl $flags /Fe$test.exe `"$source`" $extra /link /subsystem:console"
    $lines += 'if errorlevel 1 exit /b 1'
    $lines += "`"$(Join-Path $OutDir "$test.exe")`""
    $lines += 'if %errorlevel% neq 0 exit /b 1'
}
$batch = Join-Path $OutDir 'run-msvc-host-tests.cmd'
Set-Content -LiteralPath $batch -Value $lines -Encoding ascii
& $env:ComSpec /d /c $batch
if ($LASTEXITCODE -ne 0) { throw "MSVC host tests failed (exit=$LASTEXITCODE)" }
Write-Output 'MSVC_HOST_TESTS=PASS'
