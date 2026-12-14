@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\server\start-fertilizer-server.ps1"
if errorlevel 1 (
    echo Could not start the gameplay server. See the error above.
    pause
    exit /b 1
)
"%~dp0..\..\client\dist\growtopia-rs.exe" --server 127.0.0.1:17360 --assets "%~dp0..\..\gameFiles\Growtopia v2-994" --items "%~dp0..\..\gameFiles\Growtopia v2-994\items.dat"
endlocal
