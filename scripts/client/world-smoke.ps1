param(
    [int]$Port = 17196,
    [int]$HttpPort = 17197,
    [switch]$ValidationFixture,
    [switch]$MovementProbe,
    [switch]$InteractionProbe,
    [string]$ClientExecutable
)
$ErrorActionPreference = 'Stop'
if ($MovementProbe -and $InteractionProbe) { throw 'Choose either -MovementProbe or -InteractionProbe' }
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$clientExe = Join-Path $clientRoot 'target\debug\growtopia-rs.exe'
if ($ClientExecutable) { $clientExe = [System.IO.Path]::GetFullPath($ClientExecutable) }
$serverRoot = Join-Path $workspaceRoot 'GrowtopiaServer\server'
$serverExe = Join-Path $serverRoot 'login-listener-items.exe'
$originalAssets = Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
$itemsFixture = Join-Path $originalAssets 'items.dat'
$serverAssets = $originalAssets
foreach ($inputFile in @($clientExe, $serverExe, $itemsFixture)) {
    if (!(Test-Path -LiteralPath $inputFile -PathType Leaf)) { throw "Missing input: $inputFile" }
}
if ($Port -lt 1 -or $Port -gt 65535 -or $HttpPort -lt 1 -or $HttpPort -gt 65535) { throw 'Ports must be 1..65535' }
$tcpCheck = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $HttpPort)
try { $tcpCheck.Start() } finally { $tcpCheck.Stop() }
$udpCheck = [System.Net.Sockets.UdpClient]::new()
try {
    $udpCheck.Client.ExclusiveAddressUse = $true
    $udpCheck.Client.Bind([System.Net.IPEndPoint]::new([System.Net.IPAddress]::Loopback, $Port))
} finally { $udpCheck.Dispose() }
$outputDir = Join-Path $clientRoot ('validation\world-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $outputDir | Out-Null
$ownedServerExe = Join-Path $outputDir 'listener.exe'
if ($ValidationFixture) {
    # Extend an isolated source copy only. This exercises the recovered validation
    # callback contract; it is a synthetic fixture, not native-runtime evidence.
    & (Join-Path $PSScriptRoot 'build-world-fixture.ps1') -OutputDirectory $outputDir
    if ($LASTEXITCODE -ne 0) { throw 'World validation fixture build failed' }
} else {
    Copy-Item -LiteralPath $serverExe -Destination $ownedServerExe
}
$listener = $null
$probe = $null
try {
    # The copied executable writes its diagnostic logs beside itself, keeping
    # supplied server source, executable, assets, and existing logs untouched.
    $listener = Start-Process -FilePath $ownedServerExe -WorkingDirectory $outputDir -ArgumentList @('--http-port', "$HttpPort", '--port', "$Port", '--join-stage', $(if ($MovementProbe -or $InteractionProbe) {'all'} else {'map'}), '--items', ('"' + $itemsFixture + '"'), '--assets', ('"' + $serverAssets + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'server-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'server-stderr.txt')
    $readyDeadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        if ($listener.HasExited) { throw "Validation server exited: $($listener.ExitCode)" }
        $ready = Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Where-Object OwningProcess -eq $listener.Id
        if (!$ready) { Start-Sleep -Milliseconds 50 }
    } while (!$ready -and [DateTime]::UtcNow -lt $readyDeadline)
    if (!$ready) { throw 'Validation server did not bind its UDP port' }
    $capture = Join-Path $outputDir 'world.png'
    $probeFlag = if ($InteractionProbe) { '--interaction-probe' } elseif ($MovementProbe) { '--movement-probe' } else { '--world-load-probe' }
    $probe = Start-Process -FilePath $clientExe -WorkingDirectory $clientRoot -ArgumentList @($probeFlag, 'TEST', '--server', "127.0.0.1:$Port", '--assets', ('"' + $originalAssets + '"'), '--media-cache', ('"' + (Join-Path $outputDir 'media-cache') + '"'), '--items', ('"' + $itemsFixture + '"'), '--world-capture', ('"' + $capture + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'probe-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'probe-stderr.txt')
    if (!$probe.WaitForExit(55000)) { $probe.Kill(); throw 'World probe exceeded 55 seconds' }
    if ($probe.ExitCode -ne 0) { throw "World probe failed: $($probe.ExitCode); logs: $outputDir" }
    $stdout = Join-Path $outputDir 'probe-stdout.txt'
    if (!(Select-String -LiteralPath $stdout -SimpleMatch 'world-loaded name=TEST width=100 height=60 tiles=6000' -Quiet)) { throw 'Probe did not report complete TEST map decoding' }
    if (!(Test-Path -LiteralPath $capture -PathType Leaf)) { throw 'World capture was not generated' }
    if ($MovementProbe -and !(Select-String -LiteralPath $stdout -SimpleMatch 'avatar-movement PASS' -Quiet)) {throw 'Movement probe did not walk/jump/land'}
    if ($InteractionProbe -and !(Select-String -LiteralPath $stdout -SimpleMatch 'interaction-loop PASS' -Quiet)) { throw 'Interaction probe did not break/pick up/place' }
    $serverLog = Join-Path $outputDir 'login-listener.log'
    foreach ($expected in @('validate_world', 'join_request', 'TX type=4 subtype=4 world=TEST')) {
        if (!(Select-String -LiteralPath $serverLog -SimpleMatch $expected -Quiet)) { throw "Missing server evidence: $expected" }
    }
    if ($InteractionProbe) {
        foreach ($expected in @('BREAK item=', 'PICKUP UID=', 'PLACE item=')) {
            if (!(Select-String -LiteralPath $serverLog -SimpleMatch $expected -Quiet)) { throw "Missing interaction server evidence: $expected" }
        }
    }
    if ($ValidationFixture -and !(Select-String -LiteralPath $serverLog -SimpleMatch 'WORLD_VALIDATED name=TEST available=0' -Quiet)) { throw 'Synthetic validation reply was not sent' }
    if ($ValidationFixture -and !(Select-String -LiteralPath $stdout -SimpleMatch 'world-validated available=0' -Quiet)) {throw 'Client did not decode the synthetic validation reply'}
    $kind = if ($ValidationFixture) { 'isolated synthetic validation fixture' } else { 'supplied server (validation reply unsupported)' }
    $scope = if ($InteractionProbe) { 'World loading, inventory and break/pickup/place' } elseif ($MovementProbe) { 'World loading and avatar movement' } else { 'World loading' }
    Write-Output "$scope PASS against $kind; native parity requires separate verification; logs and capture: $outputDir"
} finally {
    if ($null -ne $probe -and !$probe.HasExited) { Stop-Process -Id $probe.Id }
    if ($null -ne $listener -and !$listener.HasExited) { Stop-Process -Id $listener.Id }
}
