@echo off
setlocal
title Universal GPU Unlock - Is my card unlocked?
color 0F
cls

set "CLI_EXE="
if exist "%~dp0bin\gpu-unlock.exe" set "CLI_EXE=%~dp0bin\gpu-unlock.exe"
if not defined CLI_EXE if exist "%~dp0gpu-unlock.exe" set "CLI_EXE=%~dp0gpu-unlock.exe"

set "QUICK_CHECK="
if exist "%~dp0tools\quick_check.py" set "QUICK_CHECK=%~dp0tools\quick_check.py"
if not defined QUICK_CHECK if exist "%~dp0quick_check.py" set "QUICK_CHECK=%~dp0quick_check.py"

:: Python is optional: it is only needed to measure the speed.
set "PYTHON_EXE="
if not defined QUICK_CHECK goto :NoPython
call :TryPython "%USERPROFILE%\.unsloth\studio\unsloth_studio\Scripts\python.exe"
if not defined PYTHON_EXE if defined CONDA_PREFIX call :TryPython "%CONDA_PREFIX%\python.exe"
if not defined PYTHON_EXE call :TryPython python.exe
if not defined PYTHON_EXE call :TryPython py.exe
if not defined PYTHON_EXE goto :NoPython

"%PYTHON_EXE%" "%QUICK_CHECK%"
set "RC=%ERRORLEVEL%"
if "%RC%"=="0" (color 0A) else (color 0C)
goto :Done

:NoPython
if not defined CLI_EXE goto :NoCli
"%CLI_EXE%" verify --no-bench
set "RC=%ERRORLEVEL%"
echo.
echo   The line RESULT above tells you if your card is unlocked.
echo   To measure the speed as well, install Python and PyTorch. You do not need them
echo   for the unlock itself.
goto :Done

:NoCli
echo ====================================================================
echo   [ERROR] bin\gpu-unlock.exe is missing. Your antivirus may have
echo   removed it. Please extract the ZIP again.
echo ====================================================================
set "RC=1"

:Done
echo.
if not "%~1"=="--no-pause" pause
exit /b %RC%

:: Accept only a Python that really runs. A new Windows has a python.exe that
:: just opens the Microsoft Store.
:TryPython
"%~1" -c "import sys" >nul 2>&1
if not errorlevel 1 set "PYTHON_EXE=%~1"
exit /b 0
