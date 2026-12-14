param([int]$Port=17360,[int]$HttpPort=17361,[string]$FixtureName='door-fixture')
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$workspace=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$exe=Join-Path $clientRoot 'target\release\growtopia-rs.exe'
$output=Join-Path $clientRoot 'target\door-validation'
if (!(Test-Path -LiteralPath $exe)) {throw 'Build the release client first'}
if (Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue) {throw 'Validation port occupied; no listener changed'}
New-Item -ItemType Directory -Path $output -Force | Out-Null
& (Join-Path $PSScriptRoot 'start-door-fixture.ps1') -Port $Port -HttpPort $HttpPort -FixtureName $FixtureName
try {
    $assets=Join-Path $workspace 'gameFiles/Growtopia v2-994'
    $stdout=Join-Path $output 'stdout.txt'
    $stderr=Join-Path $output 'stderr.txt'
    $args=@('--server',"127.0.0.1:$Port",'--door-probe','TEST','--assets',('"'+$assets+'"'),'--items',('"'+(Join-Path $assets 'items.dat')+'"'),'--media-cache',('"'+(Join-Path $output 'media')+'"'),'--no-audio')
    $process=Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory $workspace -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    Get-Content -LiteralPath $stdout
    Get-Content -LiteralPath $stderr
    if ($process.ExitCode -ne 0) {throw "Door probe failed with exit $($process.ExitCode)"}
    if (!(Select-String -LiteralPath $stdout -SimpleMatch 'door-probe PASS denied/owner/access/public/unowned' -Quiet)) {throw 'Probe did not report completion'}
    if (!(Select-String -LiteralPath $stdout -SimpleMatch 'door-wrench PASS' -Quiet)) {throw 'Wrench probe did not report completion'}
    [ordered]@{utc=[DateTime]::UtcNow.ToString('o');port=$Port;http_port=$HttpPort;exit_code=$process.ExitCode;client_sha256=(Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash;items_sha256=(Get-FileHash -LiteralPath (Join-Path $assets 'items.dat') -Algorithm SHA256).Hash} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $output 'result.json') -Encoding utf8
} finally {
    & (Join-Path $PSScriptRoot 'start-door-fixture.ps1') -Port $Port -HttpPort $HttpPort -FixtureName $FixtureName -Stop
}
