@echo off
setlocal
title Universal GPU Unlock - Start Menu Sleep Button Toggle
color 0F

set "PS_SCRIPT=%~dp0Toggle-Sleep-Button.ps1"
if not exist "%PS_SCRIPT%" (
    echo [ERROR] Toggle-Sleep-Button.ps1 not found next to this script.
    pause
    exit /b 1
)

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

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%PS_SCRIPT%"
exit /b %ERRORLEVEL%
