@echo off
setlocal EnableDelayedExpansion
title Universal GPU Unlock - Turing GSP Firmware Mode Toggle
color 0F

:: Check Administrator Privileges
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo ====================================================================
    echo   Requesting Administrator privileges...
    echo ====================================================================
    setlocal DisableDelayedExpansion
    set "SELF=%~f0"
    powershell.exe -NoProfile -Command "Start-Process -FilePath $env:SELF -Verb RunAs"
    endlocal
    exit /b
)

set "CLI_EXE=%~dp0..\bin\gpu-unlock.exe"
if not exist "%CLI_EXE%" set "CLI_EXE=%~dp0bin\gpu-unlock.exe"
if not exist "%CLI_EXE%" (
    echo [ERROR] gpu-unlock.exe not found at %CLI_EXE%.
    pause
    exit /b 1
)

:menu
cls
echo ====================================================================
echo   UNIVERSAL GPU UNLOCK - Turing (RTX 20 Series) GSP Firmware Toggle
echo ====================================================================
echo   Configures official NVIDIA Windows driver (nvlddmkm.sys) to bind to
echo   unlocked GSP firmware instead of falling back to CPU-RM mode.
echo.
echo   * Ada (RTX 40) and Ampere (RTX 30) run GSP-RM mode automatically.
echo   * Turing (RTX 20 / TITAN RTX) requires EnableGpuFirmware = 1 in Windows
echo     to activate unlocked compute (85-105+ TFLOPS vs 45-55 TFLOPS stock).
echo --------------------------------------------------------------------

for /f "usebackq delims=" %%A in (`""%CLI_EXE%" tweak gsp status"`) do (
    echo   %%A
)

echo --------------------------------------------------------------------
echo   [1] ENABLE GSP Firmware Mode    (EnableGpuFirmware = 1 for Turing Unlock)
echo   [2] RESTORE Factory CPU-RM Mode (Revert to default NVIDIA Windows driver)
echo   [3] RUN Compute Benchmark       (Launch Check-GPU-Unlock.bat)
echo   [4] Exit
echo ====================================================================
set "CHOICE="
set /p "CHOICE=Select an option [1-4]: "

if "%CHOICE%"=="1" goto :enable_gsp
if "%CHOICE%"=="2" goto :disable_gsp
if "%CHOICE%"=="3" goto :run_benchmark
if "%CHOICE%"=="4" exit /b 0
goto :menu

:enable_gsp
echo.
"%CLI_EXE%" tweak gsp enable
if errorlevel 1 (
    echo [ERROR] Failed to enable GSP Firmware Mode.
) else (
    echo.
    echo ====================================================================
    echo   Next steps:
    echo   1. Reboot your PC and boot via USB [U] (or via internal ESP [I]).
    echo   2. Run Check-GPU-Unlock.bat to verify 85-105+ TFLOPS throughput.
    echo ====================================================================
)
echo.
pause
goto :menu

:disable_gsp
echo.
"%CLI_EXE%" tweak gsp disable
if errorlevel 1 echo [ERROR] Failed to restore factory CPU-RM mode.
echo.
pause
goto :menu

:run_benchmark
cls
if exist "%~dp0Check-GPU-Unlock.bat" (
    call "%~dp0Check-GPU-Unlock.bat"
) else if exist "%~dp0..\Check-GPU-Unlock.bat" (
    call "%~dp0..\Check-GPU-Unlock.bat"
) else (
    echo Check-GPU-Unlock.bat not found in current or parent directory.
    pause
)
goto :menu
