# SPDX-License-Identifier: MIT
# Capture the already-running, hash-verified client. Does not launch the game.
[CmdletBinding()]
param(
    [string]$ProcDumpPath = (Join-Path $env:USERPROFILE 'Downloads\Procdump\procdump64.exe'),
    [switch]$CheckOnly,
    [string]$ValidateDump,
    # Build label used in output folder and file names. A new game build needs
    # its own -Version and -ExpectedHash; never relabel one build as another.
    [ValidatePattern('^\d+\.\d+$')]
    [string]$Version = '5.62',
    [ValidatePattern('^[0-9A-Fa-f]{64}$')]
    [string]$ExpectedHash = '04B009110C620DB5E935744DDB7B94834BD0683F1A2630D8F6FEE71817771321'
)

$ErrorActionPreference = 'Stop'

function Assert-FullMemoryDump([string]$Path) {
    $stream = [System.IO.File]::OpenRead($Path)
    $reader = New-Object System.IO.BinaryReader($stream)
    try {
        if ($stream.Length -lt 32 -or $reader.ReadUInt32() -ne 0x504D444D) {
            throw 'Invalid or truncated minidump header.'
        }
        $null = $reader.ReadUInt32()
        $streamCount = $reader.ReadUInt32()
        $directoryRva = $reader.ReadUInt32()
        $null = $reader.ReadUInt32()
        $null = $reader.ReadUInt32()
        $flags = $reader.ReadUInt64()
        if (($flags -band 2) -eq 0 -or $streamCount -gt 65536 -or
            ([uint64]$directoryRva + [uint64]$streamCount * 12) -gt $stream.Length) {
            throw 'Missing full-memory flag or invalid stream directory.'
        }
        $stream.Position = $directoryRva
        $memory64 = $null
        $hasModules = $false
        for ($i = 0; $i -lt $streamCount; $i++) {
            $type = $reader.ReadUInt32()
            $size = $reader.ReadUInt32()
            $rva = $reader.ReadUInt32()
            if (([uint64]$rva + $size) -gt $stream.Length) { throw 'Truncated dump stream.' }
            if ($type -eq 4) { $hasModules = $true }
            if ($type -eq 9) { $memory64 = @{ Size = $size; Rva = $rva } }
        }
        if (!$hasModules -or !$memory64 -or $memory64.Size -lt 16) {
            throw 'Dump lacks module metadata or the full-memory range list.'
        }
        $stream.Position = $memory64.Rva
        $rangeCount = $reader.ReadUInt64()
        $payloadEnd = $reader.ReadUInt64()
        if ($rangeCount -eq 0 -or $rangeCount -gt (($memory64.Size - 16) / 16)) {
            throw 'Invalid full-memory descriptor count.'
        }
        for ([uint64]$i = 0; $i -lt $rangeCount; $i++) {
            $null = $reader.ReadUInt64()
            $rangeSize = $reader.ReadUInt64()
            if ($payloadEnd -gt $stream.Length -or $rangeSize -gt ($stream.Length - $payloadEnd)) {
                throw 'Full-memory payload is truncated.'
            }
            $payloadEnd += $rangeSize
        }
        Write-Output ('Validated full-memory dump: ' + $Path)
        Write-Output ('Memory ranges: ' + $rangeCount + '; bytes: ' + $stream.Length)
    } finally {
        $reader.Dispose()
        $stream.Dispose()
    }
}

if ($ValidateDump) {
    Assert-FullMemoryDump $ValidateDump
    return
}

$expectedPath = Join-Path $env:LOCALAPPDATA 'Growtopia\Growtopia.exe'
$signature = Get-AuthenticodeSignature -LiteralPath $ProcDumpPath
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'CN=Microsoft Corporation,') {
    throw 'ProcDump must have a valid Microsoft signature.'
}
$actualHash = (Get-FileHash -LiteralPath $expectedPath -Algorithm SHA256).Hash
if ($actualHash -ne $ExpectedHash.ToUpperInvariant()) {
    throw ('The executable hash ' + $actualHash + ' does not match -ExpectedHash for ' + $Version + '. For a new build, pass its own -Version and -ExpectedHash.')
}
$targetProcesses = @(Get-CimInstance Win32_Process -Filter "Name='Growtopia.exe'" |
    Where-Object { $_.ExecutablePath -eq $expectedPath })
if ($targetProcesses.Count -ne 1) {
    throw ('Expected exactly one matching client with a readable executable path. Run this script in Administrator PowerShell with one ' + $Version + ' client open.')
}
$targetProcess = $targetProcesses[0]
Write-Output ('Verified client PID: ' + $targetProcess.ProcessId)
Write-Output ('Executable SHA256: ' + $actualHash)
if ($CheckOnly) { return }

$captureFolder = Join-Path $env:LOCALAPPDATA ('GrowtopiaRewrite\analysis\' + $Version + '-runtime')
New-Item -ItemType Directory -Path $captureFolder -Force | Out-Null
$captureStamp = (Get-Date).ToUniversalTime().ToString('yyyyMMddTHHmmssfffZ')
$captureFile = Join-Path $captureFolder ('growtopia-' + $Version + '-' + $captureStamp + '.dmp')
$manifestFile = Join-Path $captureFolder ('growtopia-' + $Version + '-' + $captureStamp + '.json')
if (Test-Path -LiteralPath $captureFile) { throw 'Capture filename already exists.' }
@{
    client_version = $Version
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
if (!(Test-Path -LiteralPath $captureFile)) {
    throw ('No dump created; ProcDump exit code ' + $captureExit + '.')
}
Assert-FullMemoryDump $captureFile
if ($captureExit -ne 0) {
    Write-Warning ('ProcDump returned ' + $captureExit + ', but the dump structure and full-memory payload validated. Preserve this file for analysis.')
}
$dump = Get-Item -LiteralPath $captureFile
Write-Output ('Capture saved: ' + $dump.FullName)
Write-Output ('Bytes: ' + $dump.Length)
Write-Output ('Manifest: ' + $manifestFile)
