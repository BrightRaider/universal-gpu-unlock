# SPDX-License-Identifier: GPL-2.0-only
# Builds and signs the boot menu application bin\BOOTX64.EFI.
param(
    [string]$VcVars
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'Build-EfiCommon.ps1')

Build-EfiImage -VcVars $VcVars `
    -EntrySource 'app.c' -EntryPoint 'UefiMain' -Subsystem 'efi_application' `
    -BuildDirName 'build' -BatchName 'build-msvc.cmd' `
    -OutputName 'AD102-EXPERIMENTAL.EFI' -PublishName 'BOOTX64.EFI'
