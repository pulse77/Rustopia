param([int]$Port=17091,[int]$HttpPort=80,[switch]$Stop,[string]$FixtureName='door-fixture')
$ErrorActionPreference='Stop'
if ($FixtureName -notmatch '^door-fixture(?:-[a-z0-9-]+)?$') {throw 'Invalid fixture folder name'}
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$fixtureRoot=Join-Path (Join-Path $clientRoot 'target') $FixtureName
$exe=Join-Path $fixtureRoot 'login-listener-doors.exe'
$logs=Join-Path $fixtureRoot 'logs'
$owners=@(Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Select-Object -ExpandProperty OwningProcess -Unique)
if ($owners.Count) {
    if ($owners.Count -ne 1) {throw 'Multiple port owners; no process stopped'}
    $process=Get-CimInstance Win32_Process -Filter "ProcessId=$($owners[0])"
    if ($process.ExecutablePath -ine $exe) {throw 'Port belongs to another process; no process stopped'}
    $session=Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.ProcessId+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    if (!$session) {throw 'Cannot find this fixture session'}
    if ($Stop) {
        New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
        if (!(Get-Process -Id $process.ProcessId).WaitForExit(10000)) {throw 'Fixture shutdown timed out'}
        Write-Output "Stopped door fixture; logs $($session.FullName)"
    } else {Write-Output "Door fixture already running PID $($process.ProcessId); logs $($session.FullName)"}
    return
}
if ($Stop) {Write-Output 'No door fixture running';return}
if (!(Test-Path -LiteralPath $exe)) {throw 'Build the door fixture first'}
if ($HttpPort -and (Get-NetTCPConnection -LocalPort $HttpPort -State Listen -ErrorAction SilentlyContinue)) {throw 'HTTP port occupied; no listener replaced'}
New-Item -ItemType Directory -Force -Path $logs | Out-Null
$launch=Join-Path $logs ('launch-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $launch | Out-Null
$assets=Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
$process=Start-Process -FilePath $exe -WorkingDirectory $fixtureRoot -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+$assets+'"'),'--capture-dir',('"'+$logs+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $launch 'stdout.txt') -RedirectStandardError (Join-Path $launch 'stderr.txt')
$deadline=[DateTime]::UtcNow.AddSeconds(15)
do {
    if ($process.HasExited) {throw "Fixture exited; inspect $launch"}
    $session=Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.Id+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    $ready=$session -and (Select-String -LiteralPath (Join-Path $session.FullName 'server.log') -SimpleMatch 'Ready.' -Quiet -ErrorAction SilentlyContinue)
    if (!$ready) {Start-Sleep -Milliseconds 100}
} while (!$ready -and [DateTime]::UtcNow -lt $deadline)
if (!$ready) {throw "Fixture readiness timeout; inspect $launch"}
$manifest=[ordered]@{utc=[DateTime]::UtcNow.ToString('o');pid=$process.Id;port=$Port;http_port=$HttpPort;fixture='controlled door/access scene; default denied';inputs=@($exe,(Join-Path $assets 'items.dat'),(Join-Path $fixtureRoot 'main.cpp'),(Join-Path $fixtureRoot 'gameplay.hpp'),(Join-Path $fixtureRoot 'session.hpp'),(Join-Path $fixtureRoot 'door_fixture.hpp')) | ForEach-Object {[ordered]@{path=$_;sha256=(Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash}}}
$manifest | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $session.FullName 'inputs.json') -Encoding utf8
Write-Output "Door collision fixture PID $($process.Id); UDP $Port / HTTP $HttpPort; logs $($session.FullName)"
