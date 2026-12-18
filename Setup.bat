@echo off
setlocal
cd /d "%~dp0"
title Universal GPU Unlock - Setup

:: The menu and all texts are in Setup-AdaUnlock.ps1 (English, German, Chinese).
set "SETUP_PS1=%~dp0tools\Setup-AdaUnlock.ps1"
if not exist "%SETUP_PS1%" set "SETUP_PS1=%~dp0Setup-AdaUnlock.ps1"
set "PS=powershell.exe -NoProfile -ExecutionPolicy Bypass -File"

if /i "%~1"=="--new" goto :new_usb
if /i "%~1"=="--update" goto :update_usb
if /i "%~1"=="--partition" goto :create_part
if /i "%~1"=="--export-log" goto :export_log
if /i "%~1"=="--uninstall" goto :uninstall

%PS% "%SETUP_PS1%" -Menu
set "CHOICE=%ERRORLEVEL%"
if "%CHOICE%"=="10" exit /b 0
if "%CHOICE%"=="11" goto :new_usb
if "%CHOICE%"=="12" goto :update_usb
if "%CHOICE%"=="13" goto :create_part
if "%CHOICE%"=="14" goto :dashboard
if "%CHOICE%"=="15" goto :save_log
if "%CHOICE%"=="0" exit /b 0
if not "%CHOICE%"=="" exit /b %CHOICE%
exit /b 1

:new_usb
%PS% "%SETUP_PS1%"
if errorlevel 1 pause
exit /b %ERRORLEVEL%

:update_usb
%PS% "%SETUP_PS1%" -Update
exit /b %ERRORLEVEL%

:create_part
%PS% "%~dp0tools\Create-Unlock-Partition.ps1"
exit /b %ERRORLEVEL%

:dashboard
call "%~dp0Launch-Dashboard.bat"
exit /b %ERRORLEVEL%

:save_log
%PS% "%SETUP_PS1%" -SaveLog
exit /b %ERRORLEVEL%

:: Without questions, for scripts.
:export_log
if exist "%~dp0bin\gpu-unlock.exe" (
    "%~dp0bin\gpu-unlock.exe" logs export --dest "%~dp0Boot-Logs"
    if not errorlevel 1 exit /b 0
)
set "EXP_PS1=%~dp0tools\Export-Boot-Log.ps1"
if not exist "%EXP_PS1%" set "EXP_PS1=%~dp0Export-Boot-Log.ps1"
%PS% "%EXP_PS1%" -Destination "%~dp0Boot-Logs"
if errorlevel 1 pause
exit /b %ERRORLEVEL%

:uninstall
if not exist "%~dp0bin\gpu-unlock.exe" (
    echo [ERROR] bin\gpu-unlock.exe not found.
    pause
    exit /b 1
)
set "EXTRA_ARGS="
if not "%~2"=="" set "EXTRA_ARGS="%~2""
if not "%~3"=="" set "EXTRA_ARGS=%EXTRA_ARGS% "%~3""
"%~dp0bin\gpu-unlock.exe" uninstall --include-esp %EXTRA_ARGS%
if errorlevel 1 pause
exit /b %ERRORLEVEL%
