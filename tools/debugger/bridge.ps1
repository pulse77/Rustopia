# SPDX-License-Identifier: MIT
<#
.SYNOPSIS
    Start, stop, or inspect the local elevated GhidraMCP dbgeng/WinDbg bridge.

.DESCRIPTION
    The GhidraMCP debugger proxy talks to a standalone dbgeng HTTP server on
    http://127.0.0.1:8099. This script runs that server from the sibling
    d2-game-exe-recovered repository's debugger package using its own venv,
    after enabling SeDebugPrivilege and self-elevating when necessary.
#>
[CmdletBinding()]
param(
    [ValidateSet('Start','Stop','Status')][string]$Action = 'Start',
    [int]$Port = 8099,
    [string]$BridgeRoot = '',
    [switch]$ElevatedChild
)
$ErrorActionPreference = 'Stop'

$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
if (-not $BridgeRoot) {
    $BridgeRoot = Join-Path (Split-Path $workspaceRoot -Parent) 'd2-game-exe-recovered'
}
$url = "http://127.0.0.1:$Port"

function Test-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    (New-Object Security.Principal.WindowsPrincipal $identity).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Invoke-SelfElevated {
    param([switch]$WaitForExit)
    $argList = @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $PSCommandPath + '"'),
        '-Action', $Action, '-Port', $Port, '-BridgeRoot', ('"' + $BridgeRoot + '"'), '-ElevatedChild'
    )
    $powershell = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
    try {
        if ($WaitForExit) {
            $process = Start-Process -FilePath $powershell -ArgumentList $argList -Verb RunAs -PassThru -Wait
            exit $process.ExitCode
        } else {
            Start-Process -FilePath $powershell -ArgumentList $argList -Verb RunAs | Out-Null
            # Wait in this ordinary process for the elevated child to bring the HTTP endpoint up.
            for ($i = 0; $i -lt 150; $i++) {
                Start-Sleep -Milliseconds 100
                $status = Get-Status
                if ($status) {
                    $owner = Get-PortOwner
                    Write-Output ("Debugger bridge started on $url (PID " + $owner + ").")
                    $status | ConvertTo-Json -Depth 5
                    exit 0
                }
            }
            Write-Error "Elevated bridge launcher did not bring $url up within 15 seconds."
            exit 1
        }
    } catch {
        Write-Error ('Elevation was not started: ' + $_.Exception.Message)
        exit 1
    }
}

function Get-Status {
    try {
        $status = Invoke-RestMethod -Uri "$url/debugger/status" -TimeoutSec 5
        return $status
    } catch {
        return $null
    }
}

function Get-PortOwner {
    $listeners = @(Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue)
    if ($listeners.Count -eq 0) { return $null }
    return ($listeners | Select-Object -First 1).OwningProcess
}

if ($Action -eq 'Status') {
    $owner = Get-PortOwner
    if (-not $owner) {
        Write-Output "Debugger bridge is NOT listening on $url"
        exit 1
    }
    $status = Get-Status
    if (-not $status) {
        Write-Output "Port $Port is owned by PID $owner but $url/debugger/status did not answer."
        exit 1
    }
    Write-Output ("Debugger bridge listener PID: " + $owner)
    $status | ConvertTo-Json -Depth 5
    exit 0
}

if ($Action -in @('Start','Stop') -and -not (Test-Admin)) {
    if (-not (Test-Path -LiteralPath $BridgeRoot)) {
        Write-Error "Bridge repository not found: $BridgeRoot. Pass -BridgeRoot explicitly."
        exit 1
    }
    if ($Action -eq 'Start') {
        Invoke-SelfElevated
    } else {
        Invoke-SelfElevated -WaitForExit
    }
}

if ($Action -eq 'Stop') {
    $owner = Get-PortOwner
    if (-not $owner) {
        Write-Output "Debugger bridge is not running on port $Port."
        exit 0
    }
    $processInfo = Get-CimInstance Win32_Process -Filter ("ProcessId=" + [int]$owner) -ErrorAction SilentlyContinue
    if (-not $processInfo) {
        Write-Output "Listener PID $owner could not be inspected."
        exit 1
    }
    $commandLine = [string]$processInfo.CommandLine
    if ($commandLine -notmatch 'debugger|run_bridge\.py') {
        Write-Error "PID $owner owns port $Port but does not look like the debugger bridge: $commandLine"
        exit 1
    }
    Stop-Process -Id $owner -Force
    for ($i = 0; $i -lt 50; $i++) {
        if (-not (Get-PortOwner)) {
            Write-Output "Stopped debugger bridge PID $owner."
            exit 0
        }
        Start-Sleep -Milliseconds 100
    }
    Write-Error "Port $Port is still owned after stopping PID $owner."
    exit 1
}

if (-not (Test-Path -LiteralPath $BridgeRoot)) {
    Write-Error "Bridge repository not found: $BridgeRoot. Pass -BridgeRoot explicitly."
    exit 1
}
$python = Join-Path $BridgeRoot '.venv\Scripts\python.exe'
if (-not (Test-Path -LiteralPath $python)) {
    Write-Error "Bridge venv python not found: $python"
    exit 1
}
$runner = Join-Path $PSScriptRoot 'run_bridge.py'
if (-not (Test-Path -LiteralPath $runner)) {
    Write-Error "Bridge launcher missing: $runner"
    exit 1
}

$owner = Get-PortOwner
if ($owner) {
    $status = Get-Status
    if ($status) {
        Write-Output "Debugger bridge already listening on $url (PID $owner)."
        exit 0
    }
    Write-Error "Port $Port is owned by PID $owner but the debugger status endpoint does not answer. Use -Action Stop or inspect that process."
    exit 1
}

$logFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\debugger-bridge'
[IO.Directory]::CreateDirectory($logFolder) | Out-Null
$stamp = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')
$stdoutLog = Join-Path $logFolder ("bridge-$stamp.out.log")
$stderrLog = Join-Path $logFolder ("bridge-$stamp.err.log")
$arguments = '"{0}" "{1}" --port {2}' -f $runner, $BridgeRoot, $Port
$process = Start-Process -FilePath $python -ArgumentList $arguments `
    -WorkingDirectory $BridgeRoot -WindowStyle Hidden `
    -RedirectStandardOutput $stdoutLog -RedirectStandardError $stderrLog -PassThru

for ($i = 0; $i -lt 100; $i++) {
    Start-Sleep -Milliseconds 100
    if ($process.HasExited) { break }
    $status = Get-Status
    if ($status) {
        Write-Output ("Debugger bridge started on $url (PID " + $process.Id + ").")
        Write-Output ("Logs: " + $stderrLog)
        $status | ConvertTo-Json -Depth 5
        exit 0
    }
}
Write-Output ("Bridge output: " + $stdoutLog)
if (Test-Path -LiteralPath $stderrLog) { Get-Content -LiteralPath $stderrLog -Tail 40 }
if ($process.HasExited) { Write-Error ("Bridge exited with code " + $process.ExitCode + " before becoming ready.") }
else { Write-Error "Bridge did not become ready on $url within 10 seconds." }
exit 1