@echo off
setlocal EnableDelayedExpansion
title Fast-Resume Setup (Instant GPU Unlock Preservation)
color 0F
cls

set "CLI_EXE=%~dp0..\bin\gpu-unlock.exe"
if not exist "%CLI_EXE%" set "CLI_EXE=%~dp0bin\gpu-unlock.exe"
if not exist "%CLI_EXE%" (
    echo [ERROR] gpu-unlock.exe not found at %CLI_EXE%.
    pause
    exit /b 1
)

if /i "%~1"=="--revert" goto :RevertSettings

echo ====================================================================
echo      FAST-RESUME CONFIGURATOR FOR UNIVERSAL GPU UNLOCK
echo ====================================================================
echo.
echo  This tool configures Windows Hibernation and creates a 1-click
echo  desktop shortcut to sleep your PC while keeping the GPU rate-limiter
echo  bypass permanently active across sessions.
echo.
echo --------------------------------------------------------------------
echo  [1/2] Enabling Windows Hibernation ^& Desktop Shortcut...

net session >nul 2>&1
if %ERRORLEVEL% equ 0 (
    "%CLI_EXE%" tweak hibernate enable --shortcut
    set "RC1=!ERRORLEVEL!"
) else (
    powershell.exe -NoProfile -Command "$p = Start-Process -FilePath $env:CLI_EXE -ArgumentList 'tweak','hibernate','enable','--shortcut' -Verb RunAs -PassThru -Wait; if ($null -eq $p) { exit 1 } else { exit $p.ExitCode }"
    set "RC1=!ERRORLEVEL!"
)
if not "!RC1!"=="0" echo   [!] Hibernation or shortcut update returned an error (code !RC1!).

echo.
echo --------------------------------------------------------------------
echo  [2/2] Idle Relock Guard (PCIe ASPM, RTD3 ^& Laptop Root-Port D3cold Protection)...
echo.
echo  In laptops (Optimus/hybrid) and multi-GPU setups without attached
echo  monitors, Windows may power-gate the GPU or its parent PCIe Root Port
echo  into D3cold, which resets the rate-limiter unlock while idle.
echo.
echo  POWER NOTE: S4 Hibernate above uses 0 W when asleep. Idle Guard keeps the
echo  dGPU awake out of 0 W D3cold on BOTH AC and battery power, which increases
echo  idle battery drain when unplugged. Turn it off via --revert or Dashboard
echo  whenever running on battery for maximum runtime.
echo.

set "APPLY_GUARD="
if /i "%~1"=="--yes" set "APPLY_GUARD=Y"
if /i "%~1"=="-y" set "APPLY_GUARD=Y"

if not defined APPLY_GUARD (
    set /p "APPLY_GUARD=  Enable Idle Relock Guard (PCIe ASPM Off + RTD3 / D3cold Guard) [Y/N]? "
)

if /i "%APPLY_GUARD%"=="Y" (
    net session >nul 2>&1
    if !ERRORLEVEL! equ 0 (
        "%CLI_EXE%" tweak idle-guard enable
        set "RC2=!ERRORLEVEL!"
    ) else (
        powershell.exe -NoProfile -Command "$p = Start-Process -FilePath $env:CLI_EXE -ArgumentList 'tweak','idle-guard','enable' -Verb RunAs -PassThru -Wait; if ($null -eq $p) { exit 1 } else { exit $p.ExitCode }"
        set "RC2=!ERRORLEVEL!"
    )
    if not "!RC2!"=="0" echo   [!] Idle Relock Guard returned an error (code !RC2!).
) else (
    echo   - Idle Relock Guard: Skipped (default Windows power management preserved).
)

echo.
echo ====================================================================
echo   SETUP COMPLETE!
echo   To revert Idle Relock Guard at any time, run: Setup-FastResume.bat --revert
echo ====================================================================
echo.
if /i not "%~1"=="--no-pause" if /i not "%~2"=="--no-pause" pause
exit /b 0

:RevertSettings
echo ====================================================================
echo   REVERTING IDLE RELOCK GUARD (PCIe ASPM, RTD3 ^& D3cold)
echo ====================================================================
echo  Note: Windows Hibernation and the desktop shortcut are kept.
echo.
net session >nul 2>&1
if %ERRORLEVEL% equ 0 (
    "%CLI_EXE%" tweak idle-guard disable
    set "RCR=!ERRORLEVEL!"
) else (
    powershell.exe -NoProfile -Command "$p = Start-Process -FilePath $env:CLI_EXE -ArgumentList 'tweak','idle-guard','disable' -Verb RunAs -PassThru -Wait; if ($null -eq $p) { exit 1 } else { exit $p.ExitCode }"
    set "RCR=!ERRORLEVEL!"
)
if not "!RCR!"=="0" echo   [!] Idle Relock Guard revert returned an error (code !RCR!).
echo.
if /i not "%~2"=="--no-pause" pause
exit /b !RCR!
