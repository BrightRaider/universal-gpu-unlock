@echo off
setlocal EnableDelayedExpansion
title Universal GPU Unlock - Start Menu Sleep Button Toggle
color 0F

:: Check Administrator Privileges
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo ====================================================================
    echo   Requesting Administrator privileges...
    echo ====================================================================
    set "SELF=%~f0"
    powershell.exe -NoProfile -Command "Start-Process -FilePath $env:SELF -Verb RunAs"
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
echo   UNIVERSAL GPU UNLOCK - Start Menu Sleep Button Toggle
echo ====================================================================
echo   Prevents accidental S3 Sleep when using Cold-Boot [U] mode (instead of [P]).
echo   Does NOT modify power plans, timeouts, or system background tasks.
echo --------------------------------------------------------------------

for /f "usebackq delims=" %%A in (`""%CLI_EXE%" tweak sleep-button status"`) do (
    echo   %%A
)

echo --------------------------------------------------------------------
echo   [1] HIDE Sleep Button    (Disable "Sleep" in Start/Power Menu)
echo   [2] RESTORE Sleep Button (Show "Sleep" in Start/Power Menu)
echo   [3] Exit
echo ====================================================================
set "CHOICE="
set /p "CHOICE=Select an option [1-3]: "

if "%CHOICE%"=="1" goto :hide
if "%CHOICE%"=="2" goto :restore
if "%CHOICE%"=="3" exit /b 0
goto :menu

:hide
echo.
"%CLI_EXE%" tweak sleep-button hide
if errorlevel 1 (
    echo [ERROR] Failed to hide Sleep button.
    pause
    goto :menu
)
goto :restart_explorer

:restore
echo.
"%CLI_EXE%" tweak sleep-button show
if errorlevel 1 (
    echo [ERROR] Failed to restore Sleep button.
    pause
    goto :menu
)
goto :restart_explorer

:restart_explorer
echo.
set "RESTART_EXP="
set /p "RESTART_EXP=Restart Windows Explorer now to apply immediately? [Y/N] (Default: Y): "
if /i "%RESTART_EXP%"=="n" goto :done
echo Please restart Windows Explorer from Task Manager (or sign out and back in) to apply immediately.

:done
echo.
echo Done. Press any key to return to menu...
pause >nul
goto :menu
