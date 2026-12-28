# SPDX-License-Identifier: MIT
<#
.SYNOPSIS
    Register the on-demand GrowtopiaRewriteDebugger scheduled task once.

.DESCRIPTION
    Creates a no-trigger task that runs the fixed elevated-runner.ps1 action as
    the interactive user with RunLevel Highest. After this one UAC approval,
    tools\debugger\run-elevated.ps1 can start/stop the bridge, capture, close
    the client, and run elevated attach diagnostics without further prompts.
#>
[CmdletBinding()]
param(
    [string]$TaskName = 'GrowtopiaRewriteDebugger',
    [switch]$Remove
)
$ErrorActionPreference = 'Stop'

function Test-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    (New-Object Security.Principal.WindowsPrincipal $identity).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator)
}

if (-not (Test-Admin)) {
    $argList = @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $PSCommandPath + '"'),
        '-TaskName', ('"' + $TaskName + '"')
    )
    if ($Remove) { $argList += '-Remove' }
    $powershell = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $process = Start-Process -FilePath $powershell -ArgumentList $argList -Verb RunAs -PassThru -Wait
    exit $process.ExitCode
}

if ($Remove) {
    if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
        Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
        Write-Output "Removed scheduled task '$TaskName'."
    } else {
        Write-Output "Scheduled task '$TaskName' does not exist."
    }
    exit 0
}

$runner = Join-Path $PSScriptRoot 'elevated-runner.ps1'
if (-not (Test-Path -LiteralPath $runner)) { throw "Runner script missing: $runner" }
$identityName = "$env:USERDOMAIN\$env:USERNAME"
$arguments = '-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "{0}"' -f $runner
$action = New-ScheduledTaskAction -Execute (Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe') `
    -Argument $arguments -WorkingDirectory $PSScriptRoot
$principal = New-ScheduledTaskPrincipal -UserId $identityName -LogonType Interactive -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
    -ExecutionTimeLimit (New-TimeSpan -Seconds 0) -MultipleInstances IgnoreNew
if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
    Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
}
Register-ScheduledTask -TaskName $TaskName -Action $action -Principal $principal -Settings $settings `
    -Description 'On-demand elevated helper for GrowtopiaRewrite debugger/capture actions. No triggers.' | Out-Null
Write-Output "Registered scheduled task '$TaskName' (no trigger; run via tools\debugger\run-elevated.ps1)."
$task = Get-ScheduledTask -TaskName $TaskName
Write-Output ("State=" + $task.State + "; RunLevel=" + $task.Principal.RunLevel + "; LogonType=" + $task.Principal.LogonType)
exit 0