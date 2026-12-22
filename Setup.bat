@echo off
setlocal
cd /d "%~dp0"
title Universal GPU Unlock by BrightRaider - Setup

:: Warn if started directly inside a Windows Explorer ZIP preview folder.
echo(%~dp0| findstr /I "\\Temp\\Temp.*\.zip\\" >nul
if not errorlevel 1 (
    echo ====================================================================
    echo   Please extract the ZIP file first!
    echo   Right-click the downloaded ZIP -^> "Extract All", then run Setup.bat
    echo   from the extracted folder.
    echo ====================================================================
    pause
    exit /b 1
)

:: The menu and all texts are in Setup-AdaUnlock.ps1 (English, German, Chinese).
set "SETUP_PS1=%~dp0tools\Setup-AdaUnlock.ps1"
if not exist "%SETUP_PS1%" set "SETUP_PS1=%~dp0Setup-AdaUnlock.ps1"
set "PS=powershell.exe -NoProfile -ExecutionPolicy Bypass -File"

if /i "%~1"=="--new" goto :new_usb
if /i "%~1"=="--update" goto :update_usb
if /i "%~1"=="--partition" goto :create_part
if /i "%~1"=="--export-log" goto :export_log
if /i "%~1"=="--uninstall" goto :uninstall
if /i "%~1"=="--undo" goto :undo_all
if /i "%~1"=="--settings" goto :settings
if /i "%~1"=="--dashboard" goto :dashboard
if /i "%~1"=="--check" goto :check

%PS% "%SETUP_PS1%" -Menu
set "CHOICE=%ERRORLEVEL%"
if "%CHOICE%"=="10" exit /b 0
if "%CHOICE%"=="11" goto :new_usb
if "%CHOICE%"=="12" goto :update_usb
if "%CHOICE%"=="13" goto :create_part
if "%CHOICE%"=="14" goto :settings
if "%CHOICE%"=="15" goto :save_log
if "%CHOICE%"=="16" goto :restore_stick
if "%CHOICE%"=="17" goto :undo_all
if "%CHOICE%"=="18" goto :bios
if "%CHOICE%"=="19" goto :new_version
if "%CHOICE%"=="0" exit /b 0
echo.
echo [ERROR] Setup menu exited unexpectedly (code %CHOICE%).
pause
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
%PS% "%SETUP_PS1%" -Dashboard
exit /b %ERRORLEVEL%

:settings
%PS% "%SETUP_PS1%" -Settings
exit /b %ERRORLEVEL%

:: The exit code is 0 if the card is unlocked.
:check
%PS% "%SETUP_PS1%" -Check
exit /b %ERRORLEVEL%

:restore_stick
%PS% "%~dp0tools\Restore-USB-Stick.ps1"
exit /b %ERRORLEVEL%

:undo_all
%PS% "%~dp0tools\Undo-Everything.ps1"
exit /b %ERRORLEVEL%

:bios
%PS% "%SETUP_PS1%" -Bios
exit /b %ERRORLEVEL%

:new_version
%PS% "%~dp0tools\Update-Release.ps1"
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
setlocal EnableDelayedExpansion
set "U_A2=%~2"
set "U_A3=%~3"
if defined U_A2 if defined U_A3 (
    "%~dp0bin\gpu-unlock.exe" uninstall --include-esp "!U_A2!" "!U_A3!"
) else if defined U_A2 (
    "%~dp0bin\gpu-unlock.exe" uninstall --include-esp "!U_A2!"
) else (
    "%~dp0bin\gpu-unlock.exe" uninstall --include-esp
)
set "U_RC=!ERRORLEVEL!"
endlocal & set "U_RC=%U_RC%"
if not "%U_RC%"=="0" pause
exit /b %U_RC%
