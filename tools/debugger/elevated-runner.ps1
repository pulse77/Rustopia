# SPDX-License-Identifier: MIT
# Fixed action for the on-demand GrowtopiaRewriteDebugger scheduled task.
# Reads a whitelisted request written by run-elevated.ps1 and returns a result.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'

$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$requestFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\debugger-bridge\elevated'
$requestPath = Join-Path $requestFolder 'request.json'
$resultPath = Join-Path $requestFolder 'result.json'

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$isAdmin = (New-Object Security.Principal.WindowsPrincipal $identity).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Output 'GrowtopiaRewriteDebugger task is not running elevated.'
    exit 1
}
if (-not (Test-Path -LiteralPath $requestPath)) {
    Write-Output 'No request file present.'
    exit 0
}

function Write-Result([string]$id, [string]$action, [int]$code, [string]$text) {
    $value = [ordered]@{
        id = $id
        action = $action
        exit_code = $code
        completed_utc = [DateTime]::UtcNow.ToString('o')
        output = $text
    }
    $json = $value | ConvertTo-Json -Depth 5
    $temporary = $resultPath + '.tmp'
    [IO.File]::WriteAllText($temporary, $json, (New-Object Text.UTF8Encoding($false)))
    Move-Item -LiteralPath $temporary -Destination $resultPath -Force
}

function Invoke-ChildPowerShell([string[]]$arguments, [string]$logBase) {
    $stdout = $logBase + '.out.log'
    $stderr = $logBase + '.err.log'
    $powershell = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $process = Start-Process -FilePath $powershell -ArgumentList $arguments -PassThru -WindowStyle Hidden `
        -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    $process.WaitForExit()
    $text = ''
    if (Test-Path -LiteralPath $stdout) { $text += (Get-Content -LiteralPath $stdout -Raw -ErrorAction SilentlyContinue) }
    if (Test-Path -LiteralPath $stderr) {
        $errorText = Get-Content -LiteralPath $stderr -Raw -ErrorAction SilentlyContinue
        if ($errorText) { $text += "`n" + $errorText }
    }
    return @{ code = $process.ExitCode; text = $text }
}

$request = Get-Content -LiteralPath $requestPath -Raw | ConvertFrom-Json
$id = [string]$request.id
$action = [string]$request.action
$exitCode = 0
$output = ''
try {
    Remove-Item -LiteralPath $requestPath -Force -ErrorAction SilentlyContinue
    if (-not $id -or -not $action) { throw 'Request is missing id or action.' }
    $logBase = Join-Path $requestFolder ('action-' + $id)

    switch ($action) {
        'bridge-start' {
            $child = Invoke-ChildPowerShell @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File',
                ('"' + (Join-Path $PSScriptRoot 'bridge.ps1') + '"'), '-Action', 'Start'
            ) $logBase
            $exitCode = [int]$child.code; $output = [string]$child.text
        }
        'bridge-stop' {
            $child = Invoke-ChildPowerShell @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File',
                ('"' + (Join-Path $PSScriptRoot 'bridge.ps1') + '"'), '-Action', 'Stop'
            ) $logBase
            $exitCode = [int]$child.code; $output = [string]$child.text
        }
        'capture-start' {
            $dllPath = [string]$request.dll_path
            if (-not $dllPath) { $dllPath = Join-Path $workspaceRoot 'tools\packet-capture\build-filter\gt562_logger.dll' }
            $resolved = [IO.Path]::GetFullPath($dllPath)
            $allowedRoot = [IO.Path]::GetFullPath((Join-Path $workspaceRoot 'tools\packet-capture'))
            if (-not $resolved.StartsWith($allowedRoot, [StringComparison]::OrdinalIgnoreCase) -or
                [IO.Path]::GetFileName($resolved) -ne 'gt562_logger.dll') {
                throw 'capture-start DLL path must be a gt562_logger.dll under tools\packet-capture.'
            }
            $child = Invoke-ChildPowerShell @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File',
                ('"' + (Join-Path $workspaceRoot 'scripts\capture\admin-capture.ps1') + '"'),
                '-Action', 'Start', '-DllPath', ('"' + $resolved + '"')
            ) $logBase
            $exitCode = [int]$child.code; $output = [string]$child.text
        }
        'capture-stop' {
            $dllPath = [string]$request.dll_path
            $captureArgs = @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File',
                ('"' + (Join-Path $workspaceRoot 'scripts\capture\admin-capture.ps1') + '"'), '-Action', 'Stop'
            )
            if ($dllPath) {
                $captureArgs += @('-DllPath', ('"' + [IO.Path]::GetFullPath($dllPath) + '"'))
            }
            $child = Invoke-ChildPowerShell $captureArgs $logBase
            $exitCode = [int]$child.code; $output = [string]$child.text
        }
        'stop-client' {
            $expected = Join-Path $env:LOCALAPPDATA 'Growtopia\Growtopia.exe'
            $targetPid = [int]$request.process_id
            if ($targetPid -gt 0) {
                $target = Get-CimInstance Win32_Process -Filter ("ProcessId=" + $targetPid) -ErrorAction SilentlyContinue
                if ($target) {
                    if ($target.Name -ne 'Growtopia.exe' -or $target.ExecutablePath -ne $expected) {
                        throw "PID $targetPid is not the installed Growtopia client."
                    }
                    Stop-Process -Id $targetPid -Force -ErrorAction SilentlyContinue
                    $output = "Closed Growtopia PID $targetPid."
                } else {
                    $output = "Growtopia PID $targetPid was not running."
                }
            } else {
                $clients = @(Get-CimInstance Win32_Process -Filter "Name='Growtopia.exe'" |
                    Where-Object { $_.ExecutablePath -eq $expected })
                foreach ($client in $clients) {
                    Stop-Process -Id $client.ProcessId -Force -ErrorAction SilentlyContinue
                }
                $output = "Closed " + $clients.Count + " Growtopia client process(es)."
            }
        }
        'attach-check' {
            $argsList = @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File',
                ('"' + (Join-Path $PSScriptRoot 'attach-check.ps1') + '"')
            )
            if ([int]$request.process_id -gt 0) { $argsList += @('-ProcessId', [string][int]$request.process_id) }
            if ($request.attach) { $argsList += '-Attach' }
            if ($request.keep_attached) { $argsList += '-KeepAttached' }
            if ($request.allow_any_process) { $argsList += '-AllowAnyProcess' }
            if ([string]$request.bridge_url) { $argsList += @('-BridgeUrl', ('"' + [string]$request.bridge_url + '"')) }
            $child = Invoke-ChildPowerShell $argsList $logBase
            $exitCode = [int]$child.code; $output = [string]$child.text
        }
        'run-command' {
            $commandText = [string]$request.command
            if (-not $commandText) { throw 'run-command requires a non-empty command.' }
            $child = Invoke-ChildPowerShell @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', $commandText
            ) $logBase
            $exitCode = [int]$child.code; $output = [string]$child.text
        }
        default { throw "Unsupported elevated action: $action" }
    }
} catch {
    $exitCode = 1
    if ($output) { $output += "`n" }
    $output += ($_ | Out-String)
}
if ($id) { Write-Result $id $action $exitCode $output }
exit $exitCode