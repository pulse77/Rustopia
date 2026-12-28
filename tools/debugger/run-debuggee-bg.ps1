# SPDX-License-Identifier: MIT
<#
.SYNOPSIS
    Keep a dbgeng-attached target running via /debugger/go_wait until it stops
    inside the main game module (or exits/timeouts). Writes every stop to a JSON log.
#>
[CmdletBinding()]
param(
    [string]$BridgeUrl = 'http://127.0.0.1:8099',
    [int]$TargetPid = 0,
    [string]$MainModuleStart = '0x140000000',
    [string]$MainModuleEnd = '0x143924000',
    [string]$ResultPath = '',
    [int]$TimeoutMs = 600000
)
$ErrorActionPreference = 'Stop'
if (-not $ResultPath) {
    $ResultPath = Join-Path $env:LOCALAPPDATA 'Temp\opencode\go-loop-result.json'
}
$start = [Convert]::ToUInt64($MainModuleStart, 16)
$end = [Convert]::ToUInt64($MainModuleEnd, 16)
$events = New-Object 'Collections.Generic.List[object]'
if (-not $TargetPid) {
    try { $TargetPid = [int](Invoke-RestMethod -Uri ($BridgeUrl.TrimEnd('/') + '/debugger/status') -TimeoutSec 5).target_pid } catch { }
}
while ($true) {
    if ($TargetPid -gt 0 -and -not (Get-Process -Id $TargetPid -ErrorAction SilentlyContinue)) {
        $events.Add([ordered]@{ utc = [DateTime]::UtcNow.ToString('o'); event = 'process_exited' })
        break
    }
    try {
        $result = Invoke-RestMethod -Uri ($BridgeUrl.TrimEnd('/') + '/debugger/go_wait') -Method Post `
            -ContentType 'application/json' -Body (@{ timeout_ms = $TimeoutMs } | ConvertTo-Json -Compress) -TimeoutSec ([Math]::Max(15, [int]($TimeoutMs / 1000) + 10))
    } catch {
        $events.Add([ordered]@{ utc = [DateTime]::UtcNow.ToString('o'); event = 'request_error'; message = $_.Exception.Message })
        break
    }
    $entry = [ordered]@{ utc = [DateTime]::UtcNow.ToString('o'); state = [string]$result.state; timeout = [bool]$result.timeout; pc = [string]$result.pc }
    $events.Add($entry)
    if ($result.timeout) { break }
    $pcText = ([string]$result.pc) -replace '^0x', ''
    $pc = [UInt64]0
    if ($pcText) {
        try { $pc = [Convert]::ToUInt64($pcText, 16) } catch { $pc = [UInt64]0 }
    }
    if ($pc -ge $start -and $pc -lt $end) { break }
    if ($pc -eq 0 -and -not (Get-Process -Id $TargetPid -ErrorAction SilentlyContinue)) { break }
}
[ordered]@{
    completed_utc = [DateTime]::UtcNow.ToString('o')
    target_pid = $TargetPid
    event_count = $events.Count
    events = $events
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $ResultPath -Encoding UTF8