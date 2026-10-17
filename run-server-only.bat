@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0title-client\scripts\start-capture-server.ps1" %*
if errorlevel 1 (
    echo Server could not start. See the error above.
    pause
    exit /b 1
)
endlocal
