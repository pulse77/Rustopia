@echo off
setlocal
if not exist "%~dp0..\GrowtopiaLauncher.exe" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\tools\launcher\build.ps1"
    if errorlevel 1 (
        pause
        exit /b 1
    )
)
start "Growtopia Launcher" /D "%~dp0.." "%~dp0..\GrowtopiaLauncher.exe"
endlocal
