param([int]$Port=17380,[int]$HttpPort=17381)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$workspace=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$serverRoot=Join-Path $workspace 'GrowtopiaServer\server'
$client=Join-Path $clientRoot 'target\release\growtopia-rs.exe'
if (!(Test-Path -LiteralPath $client)) {throw 'Build the release client first'}
if (Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue) {throw 'Validation UDP port occupied'}
if (Get-NetTCPConnection -LocalPort $HttpPort -State Listen -ErrorAction SilentlyContinue) {throw 'Validation HTTP port occupied'}
& (Join-Path (Split-Path $PSScriptRoot -Parent) 'server\apply-world-permissions-server.ps1')
$output=Join-Path $clientRoot ('validation\permissions-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $output | Out-Null
$server=Join-Path $output 'login-listener-permissions.exe'
& (Join-Path $serverRoot 'build.ps1') -OutputPath $server
& $server --self-test
if ($LASTEXITCODE -ne 0) {throw 'Server self-test failed'}
$test=Join-Path $output 'permissions-test.exe'
& g++ -std=c++17 -O2 -Wall -Wextra -I $serverRoot (Join-Path $workspaceRoot 'server\support\world_permissions_test.cpp') -o $test
if ($LASTEXITCODE -ne 0) {throw 'Permission test compilation failed'}
& $test
if ($LASTEXITCODE -ne 0) {throw 'Permission tests failed'}
$assets=Join-Path $workspace 'gameFiles/Growtopia v2-994'
$logs=Join-Path $output 'logs'
$listener=Start-Process -FilePath $server -WorkingDirectory $output -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+$assets+'"'),'--capture-dir',('"'+$logs+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $output 'server-stdout.txt') -RedirectStandardError (Join-Path $output 'server-stderr.txt')
try {
    $deadline=[DateTime]::UtcNow.AddSeconds(15)
    do {
        if ($listener.HasExited) {throw 'Permissions listener exited before ready'}
        $session=Get-ChildItem -LiteralPath $logs -Directory -ErrorAction SilentlyContinue | Where-Object Name -match ('-pid'+$listener.Id+'(-\d+)?$') | Select-Object -First 1
        $ready=$session -and (Select-String -LiteralPath (Join-Path $session.FullName 'server.log') -SimpleMatch 'Ready.' -Quiet -ErrorAction SilentlyContinue)
        if (!$ready) {Start-Sleep -Milliseconds 100}
    } while (!$ready -and [DateTime]::UtcNow -lt $deadline)
    if (!$ready) {throw 'Permissions listener readiness timeout'}
    $stdout=Join-Path $output 'client-stdout.txt';$stderr=Join-Path $output 'client-stderr.txt'
    $args=@('--server',"127.0.0.1:$Port",'--permissions-probe','--assets',('"'+$assets+'"'),'--items',('"'+(Join-Path $assets 'items.dat')+'"'),'--media-cache',('"'+(Join-Path $output 'media')+'"'),'--no-audio')
    $probe=Start-Process -FilePath $client -ArgumentList $args -WorkingDirectory $workspace -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    Get-Content -LiteralPath $stdout
    Get-Content -LiteralPath $stderr
    if ($probe.ExitCode -ne 0 -or !(Select-String -LiteralPath $stdout -SimpleMatch 'world-permissions-network PASS' -Quiet)) {throw 'Permissions network probe failed'}
    [ordered]@{utc=[DateTime]::UtcNow.ToString('o');result='PASS';inputs=@($client,$server,(Join-Path $serverRoot 'gameplay.hpp'),(Join-Path $serverRoot 'session.hpp'),(Join-Path $assets 'items.dat')) | ForEach-Object {[ordered]@{path=$_;sha256=(Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash}}} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $output 'result.json') -Encoding utf8
    Write-Output "World permissions validation: $output"
} finally {
    if (!$listener.HasExited) {
        $session=Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$listener.Id+'(-\d+)?$') | Select-Object -First 1
        if ($session) {
            New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
            if (!$listener.WaitForExit(10000)) {throw 'Permissions listener shutdown timeout'}
        }
    }
}
