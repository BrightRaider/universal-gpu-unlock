@echo off
setlocal
title Universal GPU Unlock - Restore USB Stick
color 0F

set "PS_SCRIPT=%~dp0Restore-USB-Stick.ps1"
if not exist "%PS_SCRIPT%" (
    echo [ERROR] Restore-USB-Stick.ps1 not found next to this script.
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
    set "ARGS=%*"
    powershell.exe -NoProfile -Command "if ($env:ARGS) { Start-Process -FilePath $env:SELF -ArgumentList $env:ARGS -Verb RunAs } else { Start-Process -FilePath $env:SELF -Verb RunAs }"
    endlocal
    exit /b
)

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%PS_SCRIPT%" %*
exit /b %ERRORLEVEL%
