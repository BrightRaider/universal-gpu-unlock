# SPDX-License-Identifier: GPL-2.0-only
# Builds and signs the DXE driver bin\AdaUnlockDxe.efi.
param(
    [string]$VcVars
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'Build-EfiCommon.ps1')

Build-EfiImage -VcVars $VcVars `
    -EntrySource 'dxe_main.c' -EntryPoint 'AdaUnlockDriverEntryPoint' -Subsystem 'efi_boot_service_driver' `
    -BuildDirName 'build_dxe' -BatchName 'build-dxe.cmd' `
    -OutputName 'AdaUnlockDxe.efi' -PublishName 'AdaUnlockDxe.efi'
