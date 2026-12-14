# SPDX-License-Identifier: MIT
# Self-elevating one-shot capture session for the exact verified Growtopia build.
[CmdletBinding()]
param()

$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$toolRoot = Join-Path $workspaceRoot 'tools\packet-capture'
$ErrorActionPreference = 'Stop'
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
$isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (!$isAdmin) {
    $powerShell = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
    if (![Environment]::Is64BitProcess) {
        $powerShell = Join-Path $env:WINDIR 'Sysnative\WindowsPowerShell\v1.0\powershell.exe'
    }
    try {
        $arguments = '-NoProfile -ExecutionPolicy Bypass -File "{0}"' -f $PSCommandPath
        Start-Process -FilePath $powerShell -Verb RunAs -ArgumentList $arguments `
            -WorkingDirectory $toolRoot | Out-Null
        Write-Host 'Administrator capture window requested. Approve the Windows UAC prompt to continue.'
    } catch {
        Write-Error ('Elevation was not started: ' + $_.Exception.Message)
    }
    return
}

if (![Environment]::Is64BitProcess) { throw 'Use 64-bit PowerShell.' }

$folder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\5.59-admin'
[IO.Directory]::CreateDirectory($folder) | Out-Null
$transcriptPath = Join-Path $folder ('one-shot-' + [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ') + '.txt')
$controller = Join-Path $PSScriptRoot 'capture.ps1'
$captureStarted = $false
$stopAttempted = $false
$failed = $false

Start-Transcript -LiteralPath $transcriptPath | Out-Null
try {
    Write-Host 'Step 1/2: verifying the client, DLL, module and original hook bytes...' -ForegroundColor Cyan
    & $controller -Action Check

    Write-Host 'Step 2/2: injecting the logger and starting capture...' -ForegroundColor Cyan
    & $controller -Action Start
    $captureStarted = $true

    Write-Host ''
    Write-Host 'CAPTURE IS LIVE. Use the separate packet logger console for live RX/TX previews.' -ForegroundColor Green
    Write-Host 'Keep this administrator window open while capturing.'
    Write-Host 'Do not close the packet logger console with its X button; that can terminate Growtopia.' -ForegroundColor Yellow
    Write-Host 'Full captures: %LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets'
    Write-Host ''
    [void](Read-Host 'Press Enter in THIS administrator window to stop capture and restore the hooks')

    $stopAttempted = $true
    & $controller -Action Stop
    Write-Host 'Capture stopped and all original hook fingerprints were restored.' -ForegroundColor Green
    Write-Host 'The DLL remains resident until Growtopia exits; use a fresh client for another capture.'
} catch {
    $failed = $true
    Write-Host ''
    Write-Host ($_ | Out-String) -ForegroundColor Red
} finally {
    # If the session started but input was interrupted before Stop was attempted,
    # make one orderly Stop attempt. Never retry a failed controller operation.
    if ($captureStarted -and !$stopAttempted) {
        $stopAttempted = $true
        Write-Host 'Attempting to stop the active capture before closing...' -ForegroundColor Yellow
        try {
            & $controller -Action Stop
            Write-Host 'Capture stopped and all original hook fingerprints were restored.' -ForegroundColor Green
        } catch {
            $failed = $true
            Write-Host ($_ | Out-String) -ForegroundColor Red
            Write-Host 'Automatic Stop failed. Preserve the client and logs; do not unload the DLL or retry blindly.' -ForegroundColor Yellow
        }
    }
    Stop-Transcript | Out-Null
}

Write-Host ('Controller transcript: ' + $transcriptPath)
if ($failed) {
    [void](Read-Host 'Capture did not complete cleanly. Review the error above, then press Enter to close')
    exit 1
}

[void](Read-Host 'Press Enter to close this administrator window')
