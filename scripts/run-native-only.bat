@echo off
setlocal
set "GAME_DIR=%~dp0..\gameFiles\patched\Growtopia-v2.994-debuggable"
set "GAME_EXE=%GAME_DIR%\Growtopia.debuggable.exe"
if not exist "%GAME_EXE%" (
    echo Patched native client not found: "%GAME_EXE%"
    pause
    exit /b 1
)
rem Keep at most one reference-game instance running.
powershell.exe -NoProfile -Command "if (Get-Process -Name 'Growtopia','Growtopia.debuggable' -ErrorAction SilentlyContinue) { exit 2 }"
if errorlevel 2 (
    echo A Growtopia instance is already running.
    exit /b 0
)
start "Growtopia 2.994" /D "%GAME_DIR%" "%GAME_EXE%" %*
endlocal
