@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\scripts\server\start-capture-server.ps1" %*
if errorlevel 1 (
    echo Server could not start. See the error above.
    pause
    exit /b 1
)
endlocal
