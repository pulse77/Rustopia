# SPDX-License-Identifier: MIT
# One-shot UAC-elevated entry point, restricted to the capture controller.
[CmdletBinding()]
param([ValidateSet('Check','Start','Stop')][string]$Action = 'Check', [string]$DllPath = '')
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$toolRoot = Join-Path $workspaceRoot 'tools\packet-capture'
$ErrorActionPreference = 'Stop'
if (!$DllPath) { $DllPath = Join-Path $toolRoot 'build-filter\gt562_logger.dll' }
$folder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\5.59-admin'
[IO.Directory]::CreateDirectory($folder) | Out-Null
$log = Join-Path $folder ($Action+'-'+[DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')+'.txt')
Start-Transcript -LiteralPath $log | Out-Null
try {
    $principal = New-Object Security.Principal.WindowsPrincipal ([Security.Principal.WindowsIdentity]::GetCurrent())
    if (!$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Administrator token required.' }
    & (Join-Path $PSScriptRoot 'capture.ps1') -Action $Action -DllPath $DllPath
} catch { Write-Output ($_ | Out-String); exit 1 }
finally { Stop-Transcript | Out-Null }
