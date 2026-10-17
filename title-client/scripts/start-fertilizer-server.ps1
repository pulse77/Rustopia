param([int]$Port=17360,[int]$HttpPort=17361)
$ErrorActionPreference='Stop'
$clientRoot=Split-Path $PSScriptRoot -Parent
$workspaceRoot=Split-Path $clientRoot -Parent
$serverRoot=Join-Path $workspaceRoot 'GrowtopiaServer/server'
$exe=Join-Path $serverRoot 'login-listener-fertilizer.exe'
& (Join-Path $PSScriptRoot 'apply-fertilizer-server.ps1')
$stale=!(Test-Path -LiteralPath $exe)
if (!$stale) {
    $built=(Get-Item -LiteralPath $exe).LastWriteTimeUtc
    $stale=@('main.cpp','session.hpp','gameplay.hpp','protocol.hpp','items.hpp','self_test.hpp','splice-recipes.hpp' | Where-Object { (Get-Item -LiteralPath (Join-Path $serverRoot $_)).LastWriteTimeUtc -gt $built }).Count -gt 0
}
$bound=Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue
if ($bound) {
    $process=Get-Process -Id $bound.OwningProcess
    if ($process.Path -ine $exe) { throw "UDP port $Port is occupied by another process" }
    if ($stale) { throw "Fertilizer server on $Port has in-memory state and an older build. Choose another -Port and -HttpPort to preserve it." }
    Write-Output "Fertilizer server already running on 127.0.0.1:$Port"; return
}
# Never replace an executable used by a listener on another port.
if ($stale -and (Get-Process -Name 'login-listener-fertilizer' -ErrorAction SilentlyContinue)) { throw 'An older fertilizer build is running. Preserve that session before replacing its executable.' }
if ($stale) { & (Join-Path $serverRoot 'build.ps1') -OutputPath $exe }
& $exe --self-test
if ($LASTEXITCODE -ne 0) { throw 'Fertilizer server self-test failed' }
$logs=Join-Path $clientRoot ('validation/fertilizer-server-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $logs | Out-Null
$process=Start-Process -FilePath $exe -WorkingDirectory $logs -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+(Join-Path $workspaceRoot 'Growtopia v2-994')+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $logs 'stdout.txt') -RedirectStandardError (Join-Path $logs 'stderr.txt')
$deadline=[DateTime]::UtcNow.AddSeconds(15)
do {
    if ($process.HasExited) { throw "Fertilizer listener exited; logs: $logs" }
    if (Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Where-Object OwningProcess -eq $process.Id) {
        Write-Output "Started fertilizer server PID $($process.Id); endpoint 127.0.0.1:$Port; logs $logs"; return
    }
    Start-Sleep -Milliseconds 100
} while ([DateTime]::UtcNow -lt $deadline)
throw "Listener startup timed out; logs: $logs"
