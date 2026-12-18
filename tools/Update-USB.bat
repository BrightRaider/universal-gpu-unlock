@echo off
setlocal EnableDelayedExpansion
title Universal GPU Unlock - USB Updater
:: Usage: Update-USB.bat            guided, in the language of Windows
::        Update-USB.bat F: [--no-pause]
if "%~1"=="" (
    set "SETUP_PS1=%~dp0Setup-AdaUnlock.ps1"
    if not exist "!SETUP_PS1!" set "SETUP_PS1=%~dp0tools\Setup-AdaUnlock.ps1"
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "!SETUP_PS1!" -Update
    exit /b !ERRORLEVEL!
)

color 0F
cls

echo ====================================================================
echo      UNIVERSAL GPU UNLOCK - USB STICK UPDATER
echo ====================================================================
echo.

set "TARGET_DRIVE=%~1"
set "DL_CHAR=%TARGET_DRIVE:~0,1%"
echo(!DL_CHAR!| findstr /R /I "^[A-Z]$" >nul
if errorlevel 1 (
    echo [ERROR] Invalid target drive: %TARGET_DRIVE%
    if /i not "%~2"=="--no-pause" pause
    exit /b 1
)
set "CLEAN_DRIVE=!DL_CHAR!:"

set "REPO_ROOT=%~dp0.."
set "CLI_EXE=%~dp0..\bin\gpu-unlock.exe"
if not exist "%CLI_EXE%" (
    set "REPO_ROOT=%~dp0."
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
        if errorlevel 1 (
            echo [ERROR] Failed to stage updater binary to !TMP_CLI!.
            if /i not "%~2"=="--no-pause" pause
            exit /b 1
        )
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
