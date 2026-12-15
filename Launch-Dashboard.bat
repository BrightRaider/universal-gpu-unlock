@echo off
setlocal
title Universal GPU Unlock - Dashboard

set "DASHBOARD_SCRIPT=%~dp0tools\gpu_dashboard.py"
if not exist "%DASHBOARD_SCRIPT%" (
    echo ====================================================================
    echo   [ERROR] tools\gpu_dashboard.py is missing. Please extract the ZIP again.
    echo ====================================================================
    pause
    exit /b 1
)

:: Prefer pythonw.exe, so no console window stays open.
set "PYTHON_EXE="
call :TryPython "%USERPROFILE%\.unsloth\studio\unsloth_studio\Scripts\pythonw.exe"
if not defined PYTHON_EXE call :TryPython "%USERPROFILE%\.unsloth\studio\unsloth_studio\Scripts\python.exe"
if not defined PYTHON_EXE if defined CONDA_PREFIX call :TryPython "%CONDA_PREFIX%\pythonw.exe"
if not defined PYTHON_EXE if defined CONDA_PREFIX call :TryPython "%CONDA_PREFIX%\python.exe"
if not defined PYTHON_EXE call :TryPython pythonw.exe
if not defined PYTHON_EXE call :TryPython pyw.exe
if not defined PYTHON_EXE call :TryPython python.exe
if not defined PYTHON_EXE goto :NoPython

start "" "%PYTHON_EXE%" "%DASHBOARD_SCRIPT%"
exit /b 0

:NoPython
echo ====================================================================
echo   The Dashboard needs Python, and it was not found on this PC.
echo   Get it here: https://www.python.org/downloads/
echo   In the installer, tick "Add python.exe to PATH".
echo.
echo   You do not need Python for the unlock itself.
echo   Press a key to check now if your card is unlocked.
echo ====================================================================
pause
call "%~dp0Check-GPU-Unlock.bat"
exit /b 1

:: Accept only a Python that really runs and can open windows. A new Windows has
:: a python.exe that just opens the Microsoft Store.
:TryPython
"%~1" -c "import tkinter" >nul 2>&1
if not errorlevel 1 set "PYTHON_EXE=%~1"
exit /b 0
