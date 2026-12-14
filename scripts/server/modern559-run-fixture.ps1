param([Parameter(Mandatory)][string]$FixtureDirectory,[switch]$Stop,[string]$Items,[string]$Assets,[ValidateRange(1024,65534)][int]$GamePort=17236)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$fixtureRoot=[IO.Path]::GetFullPath($FixtureDirectory)
$validationRoot=[IO.Path]::GetFullPath((Join-Path $clientRoot 'validation'))
if(!$fixtureRoot.StartsWith($validationRoot+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or $fixtureRoot -notmatch 'modern559'){throw 'Expected modern559 fixture below validation'}
$exe=Join-Path $fixtureRoot 'modern559-listener.exe'
$pidPath=Join-Path $fixtureRoot 'modern559-owned-process.json'
if($Stop){
 if(!(Test-Path -LiteralPath $pidPath)){return}
 $owned=Get-Content -LiteralPath $pidPath -Raw | ConvertFrom-Json
 $process=Get-CimInstance Win32_Process -Filter "ProcessId = $($owned.pid)"
 if($process -and ![String]::Equals($process.ExecutablePath,$exe,[StringComparison]::OrdinalIgnoreCase)){throw 'PID identity changed; will not terminate unrelated process'}
 if($process){
  $session=Get-ChildItem -LiteralPath (Join-Path $fixtureRoot 'modern559-logs') -Directory | Sort-Object LastWriteTime -Descending | Select-Object -First 1
  if($session){New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null}
  if(!(Wait-Process -Id $owned.pid -Timeout 8 -ErrorAction SilentlyContinue)){if(Get-Process -Id $owned.pid -ErrorAction SilentlyContinue){Stop-Process -Id $owned.pid}}
 }
 return
}
if(!(Test-Path -LiteralPath $exe)){throw 'Build fixture first'}
$httpPort=$GamePort+1
foreach($port in @($GamePort,$httpPort)){
 if(Get-NetUDPEndpoint -LocalPort $port -ErrorAction SilentlyContinue){throw "UDP $port is occupied"}
 if(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue){throw "TCP $port is occupied"}
}
if (!$Items) { $Items = Join-Path $workspaceRoot 'GrowtopiaServer/GrowtopiaGame/items.dat' }
if (!$Assets) { $Assets = Join-Path $workspaceRoot 'GrowtopiaServer/GrowtopiaGame' }
$itemsPath = (Get-Item -LiteralPath $Items).FullName
$assetsPath = (Get-Item -LiteralPath $Assets).FullName.TrimEnd('\','/')
$arguments=@('--port',[string]$GamePort,'--http-port',[string]$httpPort,'--items',('"'+$itemsPath+'"'),'--assets',('"'+$assetsPath+'"'),'--capture-dir',('"'+(Join-Path $fixtureRoot 'modern559-logs')+'"'))
$process=Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $fixtureRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $fixtureRoot 'modern559-listener.stdout.log') -RedirectStandardError (Join-Path $fixtureRoot 'modern559-listener.stderr.log')
@{pid=$process.Id;executable=$exe;udp_port=$GamePort;http_port=$httpPort;synthetic=$true} | ConvertTo-Json | Set-Content -LiteralPath $pidPath
$process | Select-Object Id,ProcessName
