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
    format=1
    executable_sha256='04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321'
    dll_sha256=(Get-FileHash -LiteralPath $dll -Algorithm SHA256).Hash.ToLowerInvariant()
    minhook_commit='c3fcafdc10146beb5919319d0683e44e3c30d537'
    suppress_app_integrity_fail=$true
    packet_destroy=@{rva='12fb560';prefix_hex='4885c97434534883ec20488b4120488bd94885c07402ffd0f6430804750e488b'}
    hooks=@(
      @{name='enet_peer_send';rva='12fc720';prefix_hex='48895c241055565741544155415641574883ec6083793805498bd8440fb6e248'},
      @{name='enet_host_service';rva='12fcd10';prefix_hex='48895c240848896c2418488974242057415641574883ec30458bf0488bfa488b'},
      @{name='enet_host_check_events';rva='12fccc0';prefix_hex='4885d27506b8ffffffffc333c089024889420848894218e9640a0000cccccccc'}
    )
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $buildFolder 'capture-profile.json') -Encoding UTF8
Write-Output ('Built observer and capture profile: '+$buildFolder)
