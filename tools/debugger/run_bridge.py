"""Enable SeDebugPrivilege and run the local GhidraMCP dbgeng/WinDbg bridge.

Usage:
    python tools/debugger/run_bridge.py <bridge-root> [--port 8099]

This is launched by tools/debugger/bridge.ps1 through the bridge repository's
virtual environment. It leaves the executable/image files untouched.
"""
from __future__ import annotations

import ctypes
from ctypes import wintypes
import os
import sys


def enable_sedebug_privilege() -> tuple[bool, str]:
    advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

    class Luid(ctypes.Structure):
        _fields_ = [("LowPart", wintypes.DWORD), ("HighPart", wintypes.LONG)]

    class LuidAndAttributes(ctypes.Structure):
        _fields_ = [("Luid", Luid), ("Attributes", wintypes.DWORD)]

    class TokenPrivileges(ctypes.Structure):
        _fields_ = [("PrivilegeCount", wintypes.DWORD), ("Privileges", LuidAndAttributes * 1)]

    token_adjust_privileges = 0x0020
    token_query = 0x0008
    se_privilege_enabled = 0x00000002
    error_success = 0
    error_not_all_assigned = 1300

    kernel32.GetCurrentProcess.restype = wintypes.HANDLE
    advapi32.OpenProcessToken.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.POINTER(wintypes.HANDLE)]
    advapi32.OpenProcessToken.restype = wintypes.BOOL
    advapi32.LookupPrivilegeValueW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR, ctypes.POINTER(Luid)]
    advapi32.LookupPrivilegeValueW.restype = wintypes.BOOL
    advapi32.AdjustTokenPrivileges.argtypes = [
        wintypes.HANDLE,
        wintypes.BOOL,
        ctypes.POINTER(TokenPrivileges),
        wintypes.DWORD,
        ctypes.c_void_p,
        ctypes.c_void_p,
    ]
    advapi32.AdjustTokenPrivileges.restype = wintypes.BOOL
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL

    token = wintypes.HANDLE()
    if not advapi32.OpenProcessToken(
        kernel32.GetCurrentProcess(), token_adjust_privileges | token_query, ctypes.byref(token)
    ):
        return False, f"OpenProcessToken failed error={ctypes.get_last_error()}"

    try:
        luid = Luid()
        if not advapi32.LookupPrivilegeValueW(None, "SeDebugPrivilege", ctypes.byref(luid)):
            return False, f"LookupPrivilegeValueW(SeDebugPrivilege) failed error={ctypes.get_last_error()}"
        privileges = TokenPrivileges()
        privileges.PrivilegeCount = 1
        privileges.Privileges[0].Luid = luid
        privileges.Privileges[0].Attributes = se_privilege_enabled
        if not advapi32.AdjustTokenPrivileges(
            token, False, ctypes.byref(privileges), 0, None, None
        ):
            return False, f"AdjustTokenPrivileges failed error={ctypes.get_last_error()}"
        last_error = ctypes.get_last_error()
        if last_error == error_not_all_assigned:
            return False, "SeDebugPrivilege is not present in this token (elevation required)"
        if last_error != error_success:
            return False, f"AdjustTokenPrivileges returned error={last_error}"
        return True, "SeDebugPrivilege enabled"
    finally:
        kernel32.CloseHandle(token)


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: run_bridge.py <bridge-root> [--port 8099]", file=sys.stderr)
        return 2
    bridge_root = os.path.abspath(sys.argv[1])
    port = "8099"
    remaining = sys.argv[2:]
    if "--port" in remaining:
        index = remaining.index("--port")
        if index + 1 >= len(remaining):
            print("--port requires a value", file=sys.stderr)
            return 2
        port = remaining[index + 1]

    ok, detail = enable_sedebug_privilege()
    print(f"[bridge] {detail}", file=sys.stderr, flush=True)
    if not ok:
        print("[bridge] continuing without SeDebugPrivilege; elevated launch is required for protected targets", file=sys.stderr, flush=True)

    os.chdir(bridge_root)
    sys.path.insert(0, bridge_root)
    sys.argv = [sys.argv[0], "--port", port]
    try:
        from debugger.server import main as server_main
    except Exception as exc:  # noqa: BLE001 - report startup failure clearly
        print(f"[bridge] failed to import debugger.server from {bridge_root}: {exc}", file=sys.stderr, flush=True)
        return 1
    server_main()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())