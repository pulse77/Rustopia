# SPDX-License-Identifier: MIT
# Capture the already-running, hash-verified client. Does not launch the game.
[CmdletBinding()]
param(
    [string]$ProcDumpPath = '%USERPROFILE%\Downloads\Procdump\procdump64.exe',
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Stop'
$expectedPath = '%LOCALAPPDATA%\Growtopia\Growtopia.exe'
$expectedHash = 'FF625E60B9EF38D9C56B3D7BDC0D83A3560341627EA67B7CC0B482855D1544EA'
$signature = Get-AuthenticodeSignature -LiteralPath $ProcDumpPath
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'CN=Microsoft Corporation,') {
    throw 'ProcDump must have a valid Microsoft signature.'
}
$actualHash = (Get-FileHash -LiteralPath $expectedPath -Algorithm SHA256).Hash
if ($actualHash -ne $expectedHash) {
    throw 'The executable has changed since static analysis. Reverify it before capture.'
}
$targetProcesses = @(Get-CimInstance Win32_Process -Filter "Name='Growtopia.exe'" |
    Where-Object { $_.ExecutablePath -eq $expectedPath })
if ($targetProcesses.Count -ne 1) {
    throw 'Expected exactly one matching client with a readable executable path. Run this script in Administrator PowerShell with one 5.59 client open.'
}
$targetProcess = $targetProcesses[0]
Write-Output ('Verified client PID: ' + $targetProcess.ProcessId)
Write-Output ('Executable SHA256: ' + $actualHash)
if ($CheckOnly) { return }

$captureFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\5.59-runtime'
New-Item -ItemType Directory -Path $captureFolder -Force | Out-Null
$captureStamp = (Get-Date).ToUniversalTime().ToString('yyyyMMddTHHmmssfffZ')
$captureFile = Join-Path $captureFolder ('growtopia-5.59-' + $captureStamp + '.dmp')
$manifestFile = Join-Path $captureFolder ('growtopia-5.59-' + $captureStamp + '.json')
if (Test-Path -LiteralPath $captureFile) { throw 'Capture filename already exists.' }
@{
    captured_at_utc = $captureStamp
    pid = $targetProcess.ProcessId
    process_created_at = $targetProcess.CreationDate.ToString('o')
    executable = $expectedPath
    executable_sha256 = $actualHash
    procdump = $ProcDumpPath
    procdump_sha256 = (Get-FileHash -LiteralPath $ProcDumpPath -Algorithm SHA256).Hash
    dump_type = 'Full (-ma)'
    dump_path = $captureFile
    scene = 'User-prepared; confirm main menu before capture'
} | ConvertTo-Json | Set-Content -LiteralPath $manifestFile -Encoding UTF8

& $ProcDumpPath -accepteula -ma $targetProcess.ProcessId $captureFile
$captureExit = $LASTEXITCODE
if ($captureExit -ne 0 -or !(Test-Path -LiteralPath $captureFile)) {
    throw ('Capture failed; ProcDump exit code ' + $captureExit + '. No successful dump established.')
}
$dump = Get-Item -LiteralPath $captureFile
if ($dump.Length -eq 0) { throw 'Dump is empty.' }
Write-Output ('Capture saved: ' + $dump.FullName)
Write-Output ('Bytes: ' + $dump.Length)
Write-Output ('Manifest: ' + $manifestFile)
