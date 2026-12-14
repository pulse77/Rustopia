param([int]$Port=17206,[int]$HttpPort=17207,[string]$ClientExecutable,[string]$ServerExecutable)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$clientExe=Join-Path $clientRoot 'target\debug\growtopia-rs.exe'
if ($ClientExecutable) { $clientExe=[IO.Path]::GetFullPath($ClientExecutable) }
$assets=Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
$items=Join-Path $assets 'items.dat'
foreach ($path in @($clientExe,$items)) { if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing input: $path" } }
if ($Port -lt 1 -or $Port -gt 65535 -or $HttpPort -lt 1 -or $HttpPort -gt 65535) { throw 'Ports must be 1..65535' }
$tcp=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,$HttpPort)
try { $tcp.Start() } finally { $tcp.Stop() }
$udp=[Net.Sockets.UdpClient]::new()
try { $udp.Client.ExclusiveAddressUse=$true; $udp.Client.Bind([Net.IPEndPoint]::new([Net.IPAddress]::Loopback,$Port)) } finally { $udp.Dispose() }
$outputDir=Join-Path $clientRoot ('validation\multiplayer-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $outputDir | Out-Null
# Compile a copied fixture so smoke edits and diagnostic logs never touch existing data.
if ($ServerExecutable) {
    Copy-Item -LiteralPath ([IO.Path]::GetFullPath($ServerExecutable)) -Destination (Join-Path $outputDir 'listener.exe')
} else {
    & (Join-Path $PSScriptRoot 'build-world-fixture.ps1') -OutputDirectory $outputDir
    if ($LASTEXITCODE -ne 0) { throw 'Multiplayer fixture build failed' }
}
$server=$null; $probe=$null
try {
    $server=Start-Process -FilePath (Join-Path $outputDir 'listener.exe') -WorkingDirectory $outputDir -ArgumentList @('--http-port',"$HttpPort",'--port',"$Port",'--items',('"'+$items+'"'),'--assets',('"'+$assets+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'server-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'server-stderr.txt')
    $deadline=[DateTime]::UtcNow.AddSeconds(5)
    do {
        if ($server.HasExited) { throw "Server exited: $($server.ExitCode)" }
        $ready=Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Where-Object OwningProcess -eq $server.Id
        if (!$ready) { Start-Sleep -Milliseconds 50 }
    } while (!$ready -and [DateTime]::UtcNow -lt $deadline)
    if (!$ready) { throw 'Server did not bind' }
    $capture=Join-Path $outputDir 'multiplayer.png'
    $probe=Start-Process -FilePath $clientExe -WorkingDirectory $clientRoot -ArgumentList @('--multiplayer-probe','--server',"127.0.0.1:$Port",'--assets',('"'+$assets+'"'),'--items',('"'+$items+'"'),'--media-cache',('"'+(Join-Path $outputDir 'media-cache')+'"'),'--world-capture',('"'+$capture+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'probe-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'probe-stderr.txt')
    # Poll with a bounded deadline; no UI/startup visual checks in this focused smoke.
    $deadline=[DateTime]::UtcNow.AddSeconds(55)
    while (!$probe.HasExited -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 100 }
    if (!$probe.HasExited) { throw "Multiplayer probe exceeded 55s; logs: $outputDir" }
    if ($probe.ExitCode -ne 0) { throw "Multiplayer probe failed: $($probe.ExitCode); logs: $outputDir" }
    foreach ($expected in @('multiplayer roster/movement/chat PASS','multiplayer interactions PASS','multiplayer-smoke PASS')) {
        if (!(Select-String -LiteralPath (Join-Path $outputDir 'probe-stdout.txt') -SimpleMatch $expected -Quiet)) { throw "Missing result: $expected" }
    }
    if (!(Test-Path -LiteralPath $capture -PathType Leaf)) { throw 'Missing multiplayer render capture' }
    Write-Output "Multiplayer smoke PASS; three live clients; menu UI skipped; logs/capture: $outputDir"
} finally {
    if ($null -ne $probe -and !$probe.HasExited) { Stop-Process -Id $probe.Id }
    if ($null -ne $server -and !$server.HasExited) { Stop-Process -Id $server.Id }
}
