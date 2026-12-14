@echo off
setlocal

set "ROOT=%~dp0..\"
rem The gameplay launcher starts/checks the current fixture and uses its endpoint.
call "%ROOT%scripts\client\run-hazard-test.cmd"

endlocal
