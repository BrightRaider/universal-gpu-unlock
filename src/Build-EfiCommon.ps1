# SPDX-License-Identifier: GPL-2.0-only
# Shared MSVC build of BOOTX64.EFI (Build-Experimental-MSVC.ps1) and
# AdaUnlockDxe.efi (Build-Dxe-Driver.ps1). Both link the same sources; only the
# entry file, the EFI subsystem and the output name differ.
. (Join-Path $PSScriptRoot 'Find-VcVars.ps1')

$GuEfiSharedSources = @(
    'driver_nvram.c',
    's3_resume.c',
    's3_facs.c',
    'boot_io.c',
    'unlock_release.c',
    'port.c',
    'compat.c',
    'checks.c',
    'gpu_inventory.c',
    'gpu_discovery.c',
    'profile.c',
    'multi_gpu.c',
    'sha256.c',
    'runtime.c',
    'format.c',
    'vendor\unlock_610.c',
    'vendor\prep_610.c',
    'vendor\layout_610.c',
    'vendor\vbios_610.c',
    'vendor\gfw_eval.c'
)

function Build-EfiImage {
    [CmdletBinding()]
    param(
        [string]$VcVars,
        # C file with the entry point, e.g. 'app.c'.
        [Parameter(Mandatory = $true)][string]$EntrySource,
        [Parameter(Mandatory = $true)][string]$EntryPoint,
        [Parameter(Mandatory = $true)][string]$Subsystem,
        # Folder below src\ for the object files.
        [Parameter(Mandatory = $true)][string]$BuildDirName,
        [Parameter(Mandatory = $true)][string]$BatchName,
        [Parameter(Mandatory = $true)][string]$OutputName,
        # File name of the signed copy in bin\.
        [Parameter(Mandatory = $true)][string]$PublishName
    )

    $VcVars = Find-VcVars $VcVars
    Push-Location -LiteralPath $PSScriptRoot
    try {
        $buildDir = Join-Path $PSScriptRoot $BuildDirName
        New-Item -ItemType Directory -Path $buildDir -Force | Out-Null

        $objFiles = @()
        $compileCmds = @(
            '@echo off',
            "call `"$VcVars`" >nul",
            'if errorlevel 1 exit /b 1',
            "cd /d `"$PSScriptRoot`""
        )
        $clFlags = '/nologo /O2 /Oi /GS- /Gs65536 /Zl /c /TC /D__KERNEL__ /DGU_UEFI_PORT /DGU_AD104_TRANSACTION /DGU_ENTRY_LATCHED_SS1_FULL /D_CRT_SECURE_NO_WARNINGS /I. /Icompat /Ivendor /Ivendor\edk2\Include /Ivendor\edk2\Include\X64'

        foreach ($src in @($EntrySource) + $GuEfiSharedSources) {
            $base = [System.IO.Path]::GetFileNameWithoutExtension($src)
            if ($src -like 'vendor\*') { $base = 'vendor_' + $base }
            $obj = "$BuildDirName\$base.obj"
            $objFiles += $obj
            # runtime.c defines memcpy/memset itself, so intrinsics must stay off there.
            $flags = if ($src -eq 'runtime.c') { $clFlags.Replace('/Oi', '/Oi-') } else { $clFlags }
            $compileCmds += "cl $flags /Fo$obj $src"
            $compileCmds += 'if errorlevel 1 exit /b 1'
        }
        $compileCmds += "link /nologo /subsystem:$Subsystem /entry:$EntryPoint /machine:x64 /nodefaultlib /incremental:no /fixed:no /dynamicbase:no /nxcompat:no /out:$BuildDirName\$OutputName $($objFiles -join ' ')"
        $compileCmds += 'if errorlevel 1 exit /b 1'

        $batchFile = Join-Path $buildDir $BatchName
        Set-Content -LiteralPath $batchFile -Value $compileCmds -Encoding ascii
        & $env:ComSpec /d /c $batchFile
        if ($LASTEXITCODE -ne 0) { throw "Compilation of $OutputName failed" }
        Write-Output "Successfully compiled: $BuildDirName\$OutputName"

        Publish-SignedEfi (Join-Path $buildDir $OutputName) $PublishName
    } finally {
        Pop-Location
    }
}
