param(
    [int]$Port = 17194,
    [int]$HttpPort = 17195,
    [switch]$WindowSmoke,
    [string]$ClientExecutable
)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$clientExe = Join-Path $clientRoot 'target\debug\growtopia-rs.exe'
if ($ClientExecutable) { $clientExe = [System.IO.Path]::GetFullPath($ClientExecutable) }
$serverExe = Join-Path $workspaceRoot 'GrowtopiaServer\server\login-listener-items.exe'
$originalAssets = Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
$itemsFixture = Join-Path $originalAssets 'items.dat'
$serverAssets = $originalAssets
foreach ($inputFile in @($clientExe, $serverExe, $itemsFixture)) {
    if (!(Test-Path -LiteralPath $inputFile -PathType Leaf)) { throw "Missing input: $inputFile" }
}
if ($Port -lt 1 -or $Port -gt 65535) { throw 'Port must be 1..65535' }
if ($HttpPort -lt 1 -or $HttpPort -gt 65535) { throw 'HttpPort must be 1..65535' }
$tcpCheck = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $HttpPort)
try { $tcpCheck.Start() } finally { $tcpCheck.Stop() }
# Refuse an occupied port without stopping any existing process.
$portCheck = [System.Net.Sockets.UdpClient]::new()
try {
    $portCheck.Client.ExclusiveAddressUse = $true
    $portCheck.Client.Bind([System.Net.IPEndPoint]::new([System.Net.IPAddress]::Loopback, $Port))
} finally { $portCheck.Dispose() }
$outputDir = Join-Path $clientRoot ('validation\network-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $outputDir | Out-Null
$ownedServerExe = Join-Path $outputDir 'listener.exe'
Copy-Item -LiteralPath $serverExe -Destination $ownedServerExe
$listener = $null
try {
    $listener = Start-Process -FilePath $ownedServerExe -ArgumentList @('--http-port', "$HttpPort", '--port', "$Port", '--items', ('"' + $itemsFixture + '"'), '--assets', ('"' + $serverAssets + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'server-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'server-stderr.txt')
    $readyDeadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        if ($listener.HasExited) { throw "Validation server exited: $($listener.ExitCode)" }
        $ready = Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Where-Object OwningProcess -eq $listener.Id
        if (!$ready) { Start-Sleep -Milliseconds 50 }
    } while (!$ready -and [DateTime]::UtcNow -lt $readyDeadline)
    if (!$ready) { throw 'Validation server did not bind its UDP port' }
    $probe = Start-Process -FilePath $clientExe -ArgumentList @('--network-probe', '--server', "127.0.0.1:$Port") -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'probe-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'probe-stderr.txt')
    if (!$probe.WaitForExit(55000)) { $probe.Kill(); throw 'Network probe exceeded 55 seconds' }
    if ($probe.ExitCode -ne 0) { throw "Network probe failed: $($probe.ExitCode); logs: $outputDir" }
    if (!(Select-String -LiteralPath (Join-Path $outputDir 'probe-stdout.txt') -SimpleMatch 'items-validated' -Quiet)) { throw 'Probe did not report item validation' }
    if (!(Select-String -LiteralPath (Join-Path $outputDir 'probe-stdout.txt') -SimpleMatch 'source=Downloaded' -Quiet)) { throw 'Probe did not validate a downloaded database' }
    $cacheProbe = Start-Process -FilePath $clientExe -ArgumentList @('--network-probe', '--server', "127.0.0.1:$Port", '--items', ('"' + $itemsFixture + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'cache-probe-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'cache-probe-stderr.txt')
    if (!$cacheProbe.WaitForExit(20000)) { $cacheProbe.Kill(); throw 'Cached-item probe exceeded 20 seconds' }
    if ($cacheProbe.ExitCode -ne 0) { throw "Cached-item probe failed: $($cacheProbe.ExitCode); logs: $outputDir" }
    # The listener adapts modern offline records to its v3 wire payload in memory.
    # The supplied modern source therefore is not a matching wire cache. Require
    # refresh/download instead of incorrectly asserting byte/hash equivalence.
    if (!(Select-String -LiteralPath (Join-Path $outputDir 'cache-probe-stdout.txt') -SimpleMatch 'source=Downloaded' -Quiet)) { throw 'Modern input probe did not refresh the distinct server wire payload' }
    $mediaCache = Join-Path $outputDir 'media-cache'
    $firstMediaFiles = $null
    foreach ($mode in @('media-first', 'media-cached')) {
        $mediaProbe = Start-Process -FilePath $clientExe -ArgumentList @('--world-select-probe', '--server', "127.0.0.1:$Port", '--assets', ('"' + $originalAssets + '"'), '--media-cache', ('"' + $mediaCache + '"'), '--items', ('"' + $itemsFixture + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir "$mode-stdout.txt") -RedirectStandardError (Join-Path $outputDir "$mode-stderr.txt")
        if (!$mediaProbe.WaitForExit(55000)) { $mediaProbe.Kill(); throw 'Media probe exceeded 55 seconds' }
        if ($mediaProbe.ExitCode -ne 0) { throw "Media probe failed: $($mediaProbe.ExitCode); logs: $outputDir" }
        if (!(Select-String -LiteralPath (Join-Path $outputDir "$mode-stdout.txt") -SimpleMatch 'world-select-ready' -Quiet)) { throw 'Media probe did not receive world selection' }
        $mediaText = Get-Content -LiteralPath (Join-Path $outputDir "$mode-stdout.txt") -Raw
        $mediaResult = [regex]::Match($mediaText, 'media: validated files=(\d+) downloaded=(\d+)')
        if (!$mediaResult.Success) { throw "Missing media validation counts for $mode" }
        $mediaFiles = [int]$mediaResult.Groups[1].Value
        $mediaDownloaded = [int]$mediaResult.Groups[2].Value
        if ($mediaFiles -lt 1 -or $mediaDownloaded -gt $mediaFiles) { throw 'Invalid media validation counts' }
        if ($mode -eq 'media-first') {
            $firstMediaFiles = $mediaFiles
        } else {
            if ($mediaFiles -ne $firstMediaFiles -or $mediaDownloaded -ne 0) { throw 'Cached media pass must validate the same catalog with zero downloads' }
        }
    }
    if ($WindowSmoke) {
        # A visible window is intentional for the requested window validation.
        $window = Start-Process -FilePath $clientExe -WorkingDirectory $clientRoot -ArgumentList @('--smoke-test', '--server', "127.0.0.1:$Port", '--assets', ('"' + $originalAssets + '"'), '--items', ('"' + $itemsFixture + '"'), '--media-cache', ('"' + $mediaCache + '"'), '--save', ('"' + (Join-Path $outputDir 'absent-save.dat') + '"')) -PassThru -RedirectStandardOutput (Join-Path $outputDir 'window-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'window-stderr.txt')
        if (!$window.WaitForExit(45000)) { $window.Kill(); throw 'Window smoke exceeded 45 seconds' }
        if ($window.ExitCode -ne 0) { throw "Window smoke failed: $($window.ExitCode); logs: $outputDir" }
        if (!(Select-String -LiteralPath (Join-Path $outputDir 'window-stdout.txt') -SimpleMatch 'Connect reached private-server world selection' -Quiet)) { throw 'Window smoke did not report world selection' }
        foreach ($expected in @('Enter World reached loaded TEST map', 'world HUD menu, inventory toggle and Options return preserved connection', 'held keyboard input moved the local avatar', 'inventory selection and break/pickup/place loop passed', 'loaded world returned to selector')) {
            if (!(Select-String -LiteralPath (Join-Path $outputDir 'window-stdout.txt') -SimpleMatch $expected -Quiet)) {throw "Missing Bevy world flow evidence: $expected"}
        }
    }
    Write-Output "Private-server item/media validation and world-select response PASS; logs: $outputDir"
} finally {
    if ($null -ne $listener -and !$listener.HasExited) { Stop-Process -Id $listener.Id }
}
