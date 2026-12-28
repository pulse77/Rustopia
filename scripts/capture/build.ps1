# SPDX-License-Identifier: MIT
[CmdletBinding()]
param([string]$BuildDirectory = '')
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$toolRoot = Join-Path $workspaceRoot 'tools\packet-capture'
$ErrorActionPreference='Stop'
if (!$BuildDirectory) { $BuildDirectory = Join-Path $toolRoot 'build-filter' }
$buildFolder=$BuildDirectory
& cmake -S $toolRoot -B $buildFolder -G Ninja -DCMAKE_BUILD_TYPE=Release `
    -DCMAKE_C_COMPILER=C:/msys64/ucrt64/bin/gcc.exe -DCMAKE_CXX_COMPILER=C:/msys64/ucrt64/bin/g++.exe
if($LASTEXITCODE -ne 0) { throw 'CMake configuration failed.' }
& cmake --build $buildFolder
if($LASTEXITCODE -ne 0) { throw 'Build failed.' }
$dll=Join-Path $buildFolder 'gt562_logger.dll'
@{
    format=2
    executable_sha256='a1cfae9542e76f3da536eaddd664a693f937c673b6129c74fd46bd75032d66b2'
    dll_sha256=(Get-FileHash -LiteralPath $dll -Algorithm SHA256).Hash.ToLowerInvariant()
    minhook_commit='c3fcafdc10146beb5919319d0683e44e3c30d537'
    suppress_app_integrity_fail=$true
    packet_destroy=@{rva='d43b10';prefix_hex='4885c97434534883ec20488b4120488bd94885c07402ffd0f6430804750e488b'}
    patches=@(
      @{name='error_49_mutex_bypass';rva='5629c4';context_hex='4c8d0565ab080133d2b90100000051e84b84e3014885c00f8485000000';write_offset=23;original_hex='0f8485000000';patched_hex='eb0490909090'},
      @{name='code_modified_guard_bypass';rva='5627a5';context_hex='833d4c235b01007572488b8328010000';write_offset=7;original_hex='7572';patched_hex='9090'},
      @{name='cheat_engine_tool_scan_bypass';rva='5059d2';context_hex='4885db745483be9002000000754bc786';write_offset=3;original_hex='7454';patched_hex='eb54'},
      @{name='veh_debugger_tool_scan_bypass';rva='505d8c';context_hex='83be9002000000754bc786900200000d';write_offset=0;original_hex='83be';patched_hex='eb52'},
      @{name='process_scanner_bypass';rva='9fc130';context_hex='48895c2408488974241048897c241855';write_offset=0;original_hex='48895c';patched_hex='31c0c3'}
    )
    anti_debug=@(
      'peb_being_debugged_cleared',
      'peb_nt_global_flag_cleared',
      'is_debugger_present_hook',
      'check_remote_debugger_present_hook',
      'nt_query_information_process_hook',
      'nt_set_information_thread_hook',
      'nt_query_system_information_hook',
      'dbg_ui_remote_breakin_restored'
    )
    anti_debug_hooks=@(
      @{module='kernel32.dll';export='IsDebuggerPresent'},
      @{module='kernel32.dll';export='CheckRemoteDebuggerPresent'},
      @{module='kernelbase.dll';export='IsDebuggerPresent'},
      @{module='kernelbase.dll';export='CheckRemoteDebuggerPresent'},
      @{module='ntdll.dll';export='NtQueryInformationProcess'},
      @{module='ntdll.dll';export='NtSetInformationThread'},
      @{module='ntdll.dll';export='NtQuerySystemInformation'}
    )
    anti_debug_restores=@(
      @{module='ntdll.dll';export='DbgUiRemoteBreakin'}
    )
    hooks=@(
      @{name='enet_peer_send';rva='d44cd0';prefix_hex='48895c241055565741544155415641574883ec6083793805498bd8440fb6e248'},
      @{name='enet_host_service';rva='d452c0';prefix_hex='48895c240848896c2418488974242057415641574883ec30458bf0488bfa488b'},
      @{name='enet_host_check_events';rva='d45270';prefix_hex='4885d27506b8ffffffffc333c089024889420848894218e9640a0000cccccccc'}
    )
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $buildFolder 'capture-profile.json') -Encoding UTF8
Write-Output ('Built observer and capture profile: '+$buildFolder)
