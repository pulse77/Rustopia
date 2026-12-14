@echo off
setlocal
set "ROOT=%~dp0..\"
set "CLIENT_EXE=%ROOT%client\dist\growtopia-rs.exe"
if not exist "%CLIENT_EXE%" (
    echo Rust client not found. Build it with scripts\release\package.ps1.
    pause
    exit /b 1
)
start "Growtopia: Rust" /D "%ROOT%client" "%CLIENT_EXE%" --assets "%ROOT%gameFiles\Growtopia v2-994" %*
endlocal
