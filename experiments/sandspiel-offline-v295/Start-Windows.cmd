@echo off
setlocal
where py.exe >nul 2>&1
if not errorlevel 1 (
  py -3 "%~dp0run_offline.py"
) else (
  where python.exe >nul 2>&1
  if errorlevel 1 (
    echo Python 3 is required. See README.md.
    pause
    exit /b 1
  )
  python "%~dp0run_offline.py"
)
if errorlevel 1 pause
