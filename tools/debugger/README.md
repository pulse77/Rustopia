# Elevated debugger bridge and attach diagnostics

`bridge.ps1` starts the standalone GhidraMCP dbgeng/WinDbg HTTP server
(`python -m debugger` from the sibling `d2-game-exe-recovered` repository) on
`http://127.0.0.1:8099`, self-elevating through UAC when required and enabling
`SeDebugPrivilege` in the bridge process (`run_bridge.py`). The bridge uses the
Store WinDbg runtime cached by its own `windbg.py` under
`%LOCALAPPDATA%\ghidra_mcp_pybag_cache`; no SDK installation is required.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\debugger\bridge.ps1 -Action Start
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\debugger\bridge.ps1 -Action Status
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\debugger\bridge.ps1 -Action Stop
python -m tools.debugger.run_bridge --help  # bridge launcher details
```

Pass `-BridgeRoot <path>` if the bridge repository is not the sibling of this
workspace. Starting consumes one UAC prompt; the elevated server stays resident
until `-Action Stop` (also elevated) or Windows shutdown.

`attach-check.ps1` is a self-elevating, read-only diagnostic for a live client.
It enables `SeDebugPrivilege`, verifies the installed 5.63 executable identity,
records exact Win32 errors for each process access right, and with `-Attach`
asks the bridge to attach and detach (use `-KeepAttached` to leave it attached).

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\debugger\attach-check.ps1 -Attach
```

The client must already be running; start it normally or through the runtime
override launcher. The diagnostic never terminates the client. For a harmless
privilege self-test use `-ProcessName powershell.exe -AllowAnyProcess -Attach`.