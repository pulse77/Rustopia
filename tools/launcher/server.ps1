# GUI server backend, adapted from scripts/server/start-capture-server.ps1.
param(
    [ValidateSet('2.994','5.62')][string]$Protocol = '2.994',
    [int]$Port = 17091,
    [int]$HttpPort = 80,
    [switch]$Rebuild,
    [switch]$Stop,
    [string]$Assets,
    [string]$Items,
    [string]$CaptureDirectory
)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$clientRoot = Join-Path $workspaceRoot 'client'
$supportScripts = Join-Path $workspaceRoot 'scripts\server'
$serverRoot = Join-Path $workspaceRoot 'GrowtopiaServer\server'
$exe = Join-Path $serverRoot 'login-listener-capture.exe'
if (!$Assets) { $Assets = Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994' }
if (!$CaptureDirectory) { $CaptureDirectory = Join-Path $serverRoot 'logs' }
$logs = [IO.Path]::GetFullPath($CaptureDirectory)
$modern = $Protocol -eq '5.62'
$modernRoot = Join-Path $clientRoot 'validation\modern559-launcher562'
$modernExe = Join-Path $modernRoot 'modern559-listener.exe'
if ($modern) { $exe = $modernExe }
$bound = @(Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue)
if ($bound.Count) {
    $owners = @($bound | Select-Object -ExpandProperty OwningProcess -Unique)
    if ($owners.Count -ne 1) { throw "UDP port $Port has multiple owners" }
    $process = Get-CimInstance Win32_Process -Filter "ProcessId=$($owners[0])"
    if ($Stop -and $process.ExecutablePath -ieq $modernExe) { $exe = $modernExe }
    if ($process.ExecutablePath -ine $exe) { throw "UDP port $Port is occupied by another server/process; no process stopped" }
    $session = Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.ProcessId+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    if (!$session) { throw 'Cannot locate this running capture server session' }
    if ($Stop) {
        New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
        $owned = Get-Process -Id $process.ProcessId
        if (!$owned.WaitForExit(10000)) { throw 'Capture server has not completed shutdown; inspect its session logs' }
        Write-Output "Stopped capture server; saved $($session.FullName)"
    } elseif ($Rebuild) { throw 'Stop the running capture server before rebuilding it' }
    else { Write-Output "Capture server already running PID $($process.ProcessId); logs $($session.FullName). Existing settings retained; stop it before changing server options." }
    return
}
if ($Stop) { Write-Output "No capture server running on UDP $Port"; return }
if ($Port -lt 1 -or $Port -gt 65535 -or $HttpPort -lt 0 -or $HttpPort -gt 65535) { throw 'Invalid port' }
if ($HttpPort -and (Get-NetTCPConnection -LocalPort $HttpPort -State Listen -ErrorAction SilentlyContinue)) {
    throw "TCP port $HttpPort is occupied; no listener replaced"
}
$assets = [IO.Path]::GetFullPath($Assets)
if (!(Test-Path -LiteralPath $assets -PathType Container)) { throw "Server game folder does not exist: $assets" }
$itemSource = if ($Items) { [IO.Path]::GetFullPath($Items) } else { Join-Path $assets 'items.dat' }
if (!(Test-Path -LiteralPath $itemSource -PathType Leaf)) {
    throw "Items database not found at $itemSource. Set Items override or choose a server game folder containing items.dat."
}
$itemFile = [IO.File]::OpenRead($itemSource)
try {
    $low = $itemFile.ReadByte()
    $high = $itemFile.ReadByte()
} finally { $itemFile.Dispose() }
if ($high -lt 0) { throw "Items database header is truncated: $itemSource" }
$itemVersion = $low + 256 * $high
if ($modern) {
    if ($itemVersion -lt 11 -or $itemVersion -gt 27) { throw '5.62 requires a modern catalog (11-27)' }
    $sources = @('main.cpp','session.hpp','protocol.hpp','gameplay.hpp','items.hpp','items/modern.hpp','traffic_log.hpp')
    $builder = Join-Path $supportScripts 'modern559-build-fixture.ps1'
    $patcher = Join-Path $supportScripts 'modern559-patch-fixture.py'
    $inputs = @($builder, $patcher, (Join-Path $supportScripts 'modern_travel.py')) + @(Get-ChildItem (Join-Path $workspaceRoot 'server/support/modern_*.hpp') | ForEach-Object { $_.FullName }) + @($sources | ForEach-Object { Join-Path $serverRoot $_ })
    $built = if (Test-Path -LiteralPath $exe) { (Get-Item -LiteralPath $exe).LastWriteTimeUtc } else { [datetime]::MinValue }
    if ($Rebuild -or ($inputs | Where-Object { (Get-Item -LiteralPath $_).LastWriteTimeUtc -gt $built })) {
        $build = Join-Path $modernRoot ([guid]::NewGuid().ToString('N'))
        & $builder -OutputDirectory $build
        Copy-Item -LiteralPath (Join-Path $build 'modern559-listener.exe') -Destination $exe -Force
    }
    Write-Output "Using 5.62 test server with item version $itemVersion"
} else {
    if (($itemVersion -lt 1) -or ($itemVersion -gt 3 -and $itemVersion -lt 11) -or ($itemVersion -gt 26)) {
        throw "The bundled 2.994 server cannot load item database version $itemVersion. It accepts versions 1-3 and 11-26. Select 5.62 on the Rust client tab."
    }
    & (Join-Path $supportScripts 'apply-traffic-capture-server.ps1')
    $sources = @('main.cpp','session.hpp','protocol.hpp','gameplay.hpp','items.hpp','traffic_log.hpp','build.ps1')
    $stale = !(Test-Path -LiteralPath $exe)
    if (!$stale) {
        $built = (Get-Item -LiteralPath $exe).LastWriteTimeUtc
        $stale = @($sources | Where-Object { (Get-Item -LiteralPath (Join-Path $serverRoot $_)).LastWriteTimeUtc -gt $built }).Count -gt 0
    }
    $builder = Join-Path $supportScripts 'modern559-build-fixture.ps1'
    $patcher = Join-Path $supportScripts 'modern559-patch-fixture.py'
    if ($Rebuild -or $stale -or (Get-Item $patcher).LastWriteTimeUtc -gt $built -or (Get-Item $builder).LastWriteTimeUtc -gt $built) {
        $build = Join-Path $clientRoot ('validation/modern559-legacy-' + [guid]::NewGuid())
        & $builder -OutputDirectory $build -Legacy
        Copy-Item -LiteralPath (Join-Path $build 'modern559-listener.exe') -Destination $exe -Force
    }
}
New-Item -ItemType Directory -Force -Path $logs | Out-Null
function Quote-Path([string]$Value) {
    if ($Value.Contains('"')) { throw 'A path cannot contain a double quote' }
    return '"' + [regex]::Replace($Value, '(\\+)$', '$1$1') + '"'
}
$arguments = @('--port', "$Port", '--http-port', "$HttpPort", '--gameDir', (Quote-Path $assets), '--capture-dir', (Quote-Path $logs))
if ($Items) { $arguments += @('--items', (Quote-Path $itemSource)) }
$stamp = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')
$workingDirectory = if ($modern) { $modernRoot } else { $serverRoot }
$process = Start-Process -FilePath $exe -WorkingDirectory $workingDirectory -ArgumentList $arguments -WindowStyle Hidden -RedirectStandardOutput (Join-Path $logs "launcher-$stamp.stdout.log") -RedirectStandardError (Join-Path $logs "launcher-$stamp.stderr.log") -PassThru
$deadline = [DateTime]::UtcNow.AddSeconds(10)
do {
    if ($process.HasExited) { throw "Capture server exited during startup; inspect launcher logs under $logs" }
    $session = Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.Id+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    $ready = $session -and (Select-String -LiteralPath (Join-Path $session.FullName 'server.log') -SimpleMatch 'Ready.' -Quiet -ErrorAction SilentlyContinue)
    if (!$ready) { Start-Sleep -Milliseconds 100 }
} while (!$ready -and [DateTime]::UtcNow -lt $deadline)
if (!$ready) { throw "Capture server readiness timed out; inspect $logs" }
$manifest = [ordered]@{
    utc = [DateTime]::UtcNow.ToString('o')
    pid = $process.Id
    port = $Port
    http_port = $HttpPort
    inputs = @($exe, $itemSource) + @($sources | ForEach-Object { Join-Path $serverRoot $_ }) | ForEach-Object {
        $file = Get-Item -LiteralPath $_
        [ordered]@{ path = $file.FullName; bytes = $file.Length; sha256 = (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash }
    }
}
$manifest | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $session.FullName 'inputs.json') -Encoding utf8
Write-Output "Capture server PID $($process.Id); UDP 127.0.0.1:$Port; HTTP $HttpPort"
Write-Output "Session: $($session.FullName)"
Write-Output "Packet log: $(Join-Path $session.FullName 'traffic.jsonl')"
