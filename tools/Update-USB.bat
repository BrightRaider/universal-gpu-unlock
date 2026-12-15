@echo off
setlocal EnableDelayedExpansion
title Universal GPU Unlock - USB Updater
color 0F
cls

echo ====================================================================
echo      UNIVERSAL GPU UNLOCK - USB STICK UPDATER
echo ====================================================================
echo.

:: Usage: Update-USB.bat [F:] [--no-pause]
set "TARGET_DRIVE=%~1"
set "ASK_CONFIRM="

if not defined TARGET_DRIVE (
    set "ASK_CONFIRM=1"
    echo  Removable drives found:
    for /f "usebackq delims=" %%A in (`powershell -NoProfile -Command "Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 2 } | ForEach-Object { '{0}  {1}  {2}' -f $_.DeviceID, $_.FileSystem, $_.VolumeName }"`) do (
        echo    %%A
        if not defined TARGET_DRIVE set "TARGET_DRIVE=%%A"
    )
    echo.
)

if not defined TARGET_DRIVE (
    echo [!] No removable USB drive detected automatically.
    set /p "TARGET_DRIVE=Please enter your USB drive letter (e.g. F:): "
)

if not defined TARGET_DRIVE (
    echo [ERROR] No drive specified. Exiting.
    if /i not "%~2"=="--no-pause" pause
    exit /b 1
)

set "CLEAN_DRIVE=%TARGET_DRIVE:~0,1%:"

if defined ASK_CONFIRM (
    set "ANSWER="
    set /p "ANSWER=Update drive !CLEAN_DRIVE!? Type Y to continue, or another letter to pick that drive: "
    if /i "!ANSWER!"=="Y" (
        rem keep the detected drive
    ) else if defined ANSWER (
        set "CLEAN_DRIVE=!ANSWER:~0,1!:"
        set "ANSWER="
        set /p "ANSWER=Update drive !CLEAN_DRIVE!? [Y/N]: "
        if /i not "!ANSWER!"=="Y" goto :cancelled
    ) else (
        goto :cancelled
    )
)

set "REPO_ROOT=%~dp0.."
set "CLI_EXE=%~dp0..\bin\gpu-unlock.exe"
if not exist "%CLI_EXE%" (
    set "REPO_ROOT=%~dp0"
    set "CLI_EXE=%~dp0bin\gpu-unlock.exe"
)

echo.
echo  Target USB drive: !CLEAN_DRIVE!
echo  Deploying latest binaries, assets, and tools...
echo.

set "TMP_CLI="
if exist "%CLI_EXE%" (
    if /i "%~d0"=="!CLEAN_DRIVE!" (
        set "TMP_CLI=%TEMP%\gpu-unlock-updater-%RANDOM%.exe"
        copy /y "%CLI_EXE%" "!TMP_CLI!" >nul
        set "RUN_CLI=!TMP_CLI!"
    ) else (
        set "RUN_CLI=%CLI_EXE%"
    )
    "!RUN_CLI!" install usb --drive "!CLEAN_DRIVE!" --repo "%REPO_ROOT%"
    set "RC=!ERRORLEVEL!"
    if defined TMP_CLI if exist "!TMP_CLI!" del /f /q "!TMP_CLI!" >nul 2>&1
) else (
    set "DEPLOY_PS1=%~dp0Deploy-UsbCommon.ps1"
    if not exist "!DEPLOY_PS1!" set "DEPLOY_PS1=%~dp0tools\Deploy-UsbCommon.ps1"
    powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "& { try { . $env:DEPLOY_PS1; Deploy-UniversalToUsb -Drive $env:CLEAN_DRIVE -RepoRoot $env:REPO_ROOT -OnLog { param($m, $c) if ($c) { Write-Host $m -ForegroundColor $c } else { Write-Host $m } }; Write-Host ''; Write-Host 'Pre-Flight Hardware Check (CSM & ReBAR):' -ForegroundColor Cyan; Show-GuCsmAndRebarPreFlight -OnLog { param($m, $c) if ($c) { Write-Host $m -ForegroundColor $c } else { Write-Host $m } } } catch { Write-Host ('[ERROR] ' + $_.Exception.Message) -ForegroundColor Red; exit 1 } }"
    set "RC=!ERRORLEVEL!"
)

echo.
echo ====================================================================
if "%RC%"=="0" (
    echo   [OK] Your stick !CLEAN_DRIVE! is up to date.
    echo.
    echo   Do you use the automatic unlock without the stick? Then start from
    echo   the stick once, press I and type INSTALL to update it as well.
) else (
    echo   [ERROR] The stick !CLEAN_DRIVE! could not be updated. See the message above.
)
echo ====================================================================

if /i not "%~2"=="--no-pause" pause
exit /b %RC%

:cancelled
echo Cancelled. Nothing was changed.
if /i not "%~2"=="--no-pause" pause
exit /b 1
