param([int]$Port=17350,[int]$HttpPort=17351)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$serverRoot=Join-Path $workspaceRoot 'GrowtopiaServer/server'
$exe=Join-Path $serverRoot 'login-listener-recipes.exe'
& (Join-Path $PSScriptRoot 'apply-wiki-recipes-server.ps1')
$stale=!(Test-Path -LiteralPath $exe)
if (!$stale) {
    $built=(Get-Item -LiteralPath $exe).LastWriteTimeUtc
    $stale=@('main.cpp','session.hpp','gameplay.hpp','protocol.hpp','items.hpp','self_test.hpp','splice-recipes.hpp' | Where-Object { (Get-Item -LiteralPath (Join-Path $serverRoot $_)).LastWriteTimeUtc -gt $built }).Count -gt 0
}
$bound=Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue
if ($bound) {
    $process=Get-Process -Id $bound.OwningProcess
    if ($process.Path -ine $exe) { throw "UDP port $Port is occupied by another process" }
    if ($stale) { throw "Splicing server on $Port has in-memory state and an older build. Choose another -Port and -HttpPort to preserve it." }
    Write-Output "Splicing server already running on 127.0.0.1:$Port"; return
}
# Never replace an executable used by a listener on another port.
if ($stale -and (Get-Process -Name 'login-listener-recipes' -ErrorAction SilentlyContinue)) { throw 'An older recipe build is running. Preserve that session before replacing its executable.' }
if ($stale) { & (Join-Path $serverRoot 'build.ps1') -OutputPath $exe }
& $exe --self-test
if ($LASTEXITCODE -ne 0) { throw 'Splicing server self-test failed' }
$logs=Join-Path $clientRoot ('validation/splicing-server-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $logs | Out-Null
$process=Start-Process -FilePath $exe -WorkingDirectory $logs -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+(Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994')+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $logs 'stdout.txt') -RedirectStandardError (Join-Path $logs 'stderr.txt')
$deadline=[DateTime]::UtcNow.AddSeconds(15)
do {
    if ($process.HasExited) { throw "Splicing listener exited; logs: $logs" }
    if (Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Where-Object OwningProcess -eq $process.Id) {
        Write-Output "Started splicing server PID $($process.Id); endpoint 127.0.0.1:$Port; logs $logs"; return
    }
    Start-Sleep -Milliseconds 100
} while ([DateTime]::UtcNow -lt $deadline)
throw "Listener startup timed out; logs: $logs"
