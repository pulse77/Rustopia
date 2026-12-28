# SPDX-License-Identifier: MIT
<#
.SYNOPSIS
    Run a whitelisted elevated debugger/capture action through the on-demand
    GrowtopiaRewriteDebugger scheduled task, without a UAC prompt.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)]
    [ValidateSet('bridge-start','bridge-stop','capture-start','capture-stop','stop-client','attach-check','run-command')]
    [string]$Action,
    [string]$DllPath = '',
    [int]$ProcessId = 0,
    [switch]$Attach,
    [switch]$KeepAttached,
    [switch]$AllowAnyProcess,
    [string]$BridgeUrl = 'http://127.0.0.1:8099',
    [string]$Command = '',
    [int]$TimeoutSeconds = 120
)
$ErrorActionPreference = 'Stop'
$taskName = 'GrowtopiaRewriteDebugger'
$requestFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\debugger-bridge\elevated'
$requestPath = Join-Path $requestFolder 'request.json'
$resultPath = Join-Path $requestFolder 'result.json'
[IO.Directory]::CreateDirectory($requestFolder) | Out-Null

$id = [guid]::NewGuid().ToString('N')
$request = [ordered]@{
    id = $id
    action = $Action
    dll_path = $DllPath
    process_id = $ProcessId
    attach = $Attach.IsPresent
    keep_attached = $KeepAttached.IsPresent
    allow_any_process = $AllowAnyProcess.IsPresent
    bridge_url = $BridgeUrl
    command = $Command
}
$json = $request | ConvertTo-Json -Depth 5
[IO.File]::WriteAllText($requestPath, $json, (New-Object Text.UTF8Encoding($false)))
Remove-Item -LiteralPath $resultPath -Force -ErrorAction SilentlyContinue

try {
    Start-ScheduledTask -TaskName $taskName -ErrorAction Stop
} catch {
    & schtasks.exe /run /tn $taskName | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "Scheduled task '$taskName' could not be started. Run tools\debugger\install-elevated-task.ps1 once."
    }
}

$deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
$result = $null
while ([DateTime]::UtcNow -lt $deadline) {
    if (Test-Path -LiteralPath $resultPath) {
        try { $candidate = Get-Content -LiteralPath $resultPath -Raw | ConvertFrom-Json } catch { $candidate = $null }
        if ($candidate -and $candidate.id -eq $id) { $result = $candidate; break }
    }
    Start-Sleep -Milliseconds 100
}
if (-not $result) {
    Remove-Item -LiteralPath $requestPath -Force -ErrorAction SilentlyContinue
    Write-Error "Elevated action '$Action' timed out after $TimeoutSeconds seconds."
    exit 1
}
Remove-Item -LiteralPath $resultPath -Force -ErrorAction SilentlyContinue
if ($result.output) { Write-Output ([string]$result.output) }
exit ([int]$result.exit_code)