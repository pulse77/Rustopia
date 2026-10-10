param([int]$Port=17330,[int]$HttpPort=17331)
$ErrorActionPreference='Stop'
$clientRoot=Split-Path $PSScriptRoot -Parent
$workspaceRoot=Split-Path $clientRoot -Parent
$serverRoot=Join-Path $workspaceRoot 'GrowtopiaServer\server'
$exe=Join-Path $serverRoot 'login-listener-hazards.exe'
$assets=Join-Path $workspaceRoot 'Growtopia v2-994'
& (Join-Path $PSScriptRoot 'apply-hazard-server.ps1')
$bound=Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue
if ($bound) {
    $process=Get-Process -Id $bound.OwningProcess
    if ($process.Path -ieq $exe) { Write-Output "Hazard server already running on 127.0.0.1:$Port"; return }
    throw "UDP port $Port is occupied by another process"
}
if (!(Test-Path -LiteralPath $exe)) { & (Join-Path $serverRoot 'build.ps1') -OutputPath $exe }
$logs=Join-Path $clientRoot ('validation\hazard-server-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $logs | Out-Null
$process=Start-Process -FilePath $exe -WorkingDirectory $logs -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+$assets+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $logs 'stdout.txt') -RedirectStandardError (Join-Path $logs 'stderr.txt')
Write-Output "Started hazard server PID $($process.Id); endpoint 127.0.0.1:$Port; logs $logs"
