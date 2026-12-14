@echo off
setlocal

set "ROOT=%~dp0..\"
set "SERVER_DIR=%ROOT%GrowtopiaServer\server"
set "GAME_DIR=%ROOT%gameFiles\patched\Growtopia-v2.994-debuggable"
set "GAME_EXE=%GAME_DIR%\Growtopia.debuggable.exe"

rem Start or reuse the instrumented server; every run gets its own logs directory.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%ROOT%scripts\server\start-capture-server.ps1"
if errorlevel 1 (
    echo Capture server could not start. See the error above.
    pause
    exit /b 1
)

rem Give the listener a moment to bind TCP 80 and UDP 17091 before launching the client.
timeout /t 2 /nobreak >nul

rem Reuse any reference-game instance instead of launching a second one.
powershell.exe -NoProfile -Command "if (Get-Process -Name 'Growtopia','Growtopia.debuggable' -ErrorAction SilentlyContinue) { exit 2 }"
if errorlevel 2 (
    echo A Growtopia instance is already running. Reusing it.
    exit /b 0
)

rem Launch the approved debuggable 2.994 client; its copied assets live beside the EXE.
start "Growtopia 2.994" /D "%GAME_DIR%" "%GAME_EXE%"

endlocal
