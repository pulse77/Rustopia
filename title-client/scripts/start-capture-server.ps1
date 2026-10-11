param(
    [int]$Port = 17091,
    [int]$HttpPort = 80,
    [switch]$Rebuild,
    [switch]$Stop
)
$ErrorActionPreference = 'Stop'
$clientRoot = Split-Path $PSScriptRoot -Parent
$workspaceRoot = Split-Path $clientRoot -Parent
$serverRoot = Join-Path $workspaceRoot 'GrowtopiaServer\server'
$exe = Join-Path $serverRoot 'login-listener-capture.exe'
$logs = Join-Path $serverRoot 'logs'
$bound = @(Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue)
if ($bound.Count) {
    $owners = @($bound | Select-Object -ExpandProperty OwningProcess -Unique)
    if ($owners.Count -ne 1) { throw "UDP port $Port has multiple owners" }
    $process = Get-CimInstance Win32_Process -Filter "ProcessId=$($owners[0])"
    if ($process.ExecutablePath -ine $exe) { throw "UDP port $Port is occupied by another server/process; no process stopped" }
    $session = Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.ProcessId+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    if (!$session) { throw 'Cannot locate this running capture server session' }
    if ($Stop) {
        New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
        $owned = Get-Process -Id $process.ProcessId
        if (!$owned.WaitForExit(10000)) { throw 'Capture server has not completed shutdown; inspect its session logs' }
        Write-Output "Stopped capture server; saved $($session.FullName)"
    } elseif ($Rebuild) { throw 'Stop the running capture server before rebuilding it' }
    else { Write-Output "Capture server already running PID $($process.ProcessId); logs $($session.FullName)" }
    return
}
if ($Stop) { Write-Output "No capture server running on UDP $Port"; return }
if ($Port -lt 1 -or $Port -gt 65535 -or $HttpPort -lt 0 -or $HttpPort -gt 65535) { throw 'Invalid port' }
if ($HttpPort -and (Get-NetTCPConnection -LocalPort $HttpPort -State Listen -ErrorAction SilentlyContinue)) {
    throw "TCP port $HttpPort is occupied; no listener replaced"
}
& (Join-Path $PSScriptRoot 'apply-traffic-capture-server.ps1')
$sources = @('main.cpp','session.hpp','protocol.hpp','gameplay.hpp','items.hpp','traffic_log.hpp','build.ps1')
$stale = !(Test-Path -LiteralPath $exe)
if (!$stale) {
    $built = (Get-Item -LiteralPath $exe).LastWriteTimeUtc
    $stale = @($sources | Where-Object { (Get-Item -LiteralPath (Join-Path $serverRoot $_)).LastWriteTimeUtc -gt $built }).Count -gt 0
}
if ($Rebuild -or $stale) { & (Join-Path $serverRoot 'build.ps1') -OutputPath $exe }
New-Item -ItemType Directory -Force -Path $logs | Out-Null
$launch = Join-Path $logs ('launch-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $launch | Out-Null
$assets = Join-Path $workspaceRoot 'Growtopia v2-994'
$arguments = @('--port', "$Port", '--http-port', "$HttpPort", '--gameDir', ('"'+$assets+'"'), '--capture-dir', ('"'+$logs+'"'))
$process = Start-Process -FilePath $exe -WorkingDirectory $serverRoot -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $launch 'stdout.txt') -RedirectStandardError (Join-Path $launch 'stderr.txt')
$deadline = [DateTime]::UtcNow.AddSeconds(10)
do {
    if ($process.HasExited) { throw "Capture server exited: $(Get-Content -LiteralPath (Join-Path $launch 'stdout.txt'),(Join-Path $launch 'stderr.txt') -Raw)" }
    $session = Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.Id+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    $ready = $session -and (Select-String -LiteralPath (Join-Path $session.FullName 'server.log') -SimpleMatch 'Ready.' -Quiet -ErrorAction SilentlyContinue)
    if (!$ready) { Start-Sleep -Milliseconds 100 }
} while (!$ready -and [DateTime]::UtcNow -lt $deadline)
if (!$ready) { throw "Capture server readiness timed out; inspect $launch" }
$manifest = [ordered]@{
    utc = [DateTime]::UtcNow.ToString('o')
    pid = $process.Id
    port = $Port
    http_port = $HttpPort
    inputs = @($exe, (Join-Path $assets 'items.dat')) + @($sources | ForEach-Object { Join-Path $serverRoot $_ }) | ForEach-Object {
        $file = Get-Item -LiteralPath $_
        [ordered]@{ path = $file.FullName; bytes = $file.Length; sha256 = (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash }
    }
}
$manifest | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $session.FullName 'inputs.json') -Encoding utf8
Write-Output "Capture server PID $($process.Id); UDP 127.0.0.1:$Port; HTTP $HttpPort"
Write-Output "Session: $($session.FullName)"
Write-Output "Packet log: $(Join-Path $session.FullName 'traffic.jsonl')"
