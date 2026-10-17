@echo off
setlocal
set "ROOT=%~dp0"
set "CLIENT_EXE=%ROOT%title-client\dist\growtopia-rs.exe"
if not exist "%CLIENT_EXE%" (
    echo Rust client not found. Build it with title-client\package.ps1.
    pause
    exit /b 1
)
start "Growtopia: Rust" /D "%ROOT%title-client" "%CLIENT_EXE%" --assets "%ROOT%Growtopia v2-994" %*
endlocal
