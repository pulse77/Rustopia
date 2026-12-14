param([int]$Port=17230,[int]$HttpPort=17231)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$serverRoot=Join-Path $workspaceRoot 'GrowtopiaServer\server'
$exe=Join-Path $serverRoot 'login-listener-seeds.exe'
$assets=Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
& (Join-Path $PSScriptRoot 'apply-seed-server.ps1')
$bound=Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue
if ($bound) {
    $process=Get-Process -Id $bound.OwningProcess
    if ($process.Path -ieq $exe) { Write-Output "Seed server already running on 127.0.0.1:$Port"; return }
    throw "UDP port $Port is occupied by another process"
}
if (!(Test-Path -LiteralPath $exe)) { & (Join-Path $serverRoot 'build.ps1') -OutputPath $exe }
$logs=Join-Path $clientRoot ('validation\seed-server-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $logs | Out-Null
$process=Start-Process -FilePath $exe -WorkingDirectory $logs -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+$assets+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $logs 'stdout.txt') -RedirectStandardError (Join-Path $logs 'stderr.txt')
Write-Output "Started seed server PID $($process.Id); endpoint 127.0.0.1:$Port; logs $logs"
