param([switch]$Stop, [switch]$ReplaceCapture)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$fixtureRoot = Join-Path $clientRoot 'target\dialog-fixture'
$exe = Join-Path $fixtureRoot 'login-listener-dialogs.exe'
$logs = Join-Path $fixtureRoot 'logs'
if ($ReplaceCapture) {
    $current = @(Get-NetUDPEndpoint -LocalPort 17091 -ErrorAction SilentlyContinue | Select-Object -ExpandProperty OwningProcess -Unique)
    $alreadyDialog = $current.Count -eq 1 -and (Get-CimInstance Win32_Process -Filter "ProcessId=$($current[0])").ExecutablePath -ieq $exe
    if (!$alreadyDialog) { & (Join-Path (Split-Path $PSScriptRoot -Parent) 'server\start-capture-server.ps1') -Stop }
}
$owners = @(Get-NetUDPEndpoint -LocalPort 17091 -ErrorAction SilentlyContinue | Select-Object -ExpandProperty OwningProcess -Unique)
if ($owners.Count) {
    if ($owners.Count -ne 1) { throw 'Multiple UDP owners; no process stopped' }
    $process = Get-CimInstance Win32_Process -Filter "ProcessId=$($owners[0])"
    if ($process.ExecutablePath -ine $exe) { throw 'UDP 17091 belongs to another process; no process stopped' }
    $session = Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.ProcessId+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    if (!$session) { throw 'Cannot find this fixture session' }
    if ($Stop) {
        New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
        if (!(Get-Process -Id $process.ProcessId).WaitForExit(10000)) { throw 'Fixture shutdown timed out' }
        Write-Output "Stopped dialog fixture; logs $($session.FullName)"
    } else { Write-Output "Dialog fixture already running PID $($process.ProcessId); logs $($session.FullName)" }
    return
}
if ($Stop) { Write-Output 'No dialog fixture running'; return }
if (!(Test-Path -LiteralPath $exe)) { throw 'Build the dialog fixture first' }
if (Get-NetTCPConnection -LocalPort 80 -State Listen -ErrorAction SilentlyContinue) { throw 'HTTP 80 is occupied; no listener replaced' }
New-Item -ItemType Directory -Force -Path $logs | Out-Null
$launch = Join-Path $logs ('launch-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $launch | Out-Null
$assets = Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
$arguments = @('--port','17091','--http-port','80','--gameDir',('"'+$assets+'"'),'--capture-dir',('"'+$logs+'"'))
$process = Start-Process -FilePath $exe -WorkingDirectory $fixtureRoot -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $launch 'stdout.txt') -RedirectStandardError (Join-Path $launch 'stderr.txt')
$deadline = [DateTime]::UtcNow.AddSeconds(15)
do {
    if ($process.HasExited) { throw "Fixture exited; inspect $launch" }
    $session = Get-ChildItem -LiteralPath $logs -Directory | Where-Object Name -match ('-pid'+$process.Id+'(-\d+)?$') | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
    $ready = $session -and (Select-String -LiteralPath (Join-Path $session.FullName 'server.log') -SimpleMatch 'Ready.' -Quiet -ErrorAction SilentlyContinue)
    if (!$ready) { Start-Sleep -Milliseconds 100 }
} while (!$ready -and [DateTime]::UtcNow -lt $deadline)
if (!$ready) { throw "Fixture readiness timed out; inspect $launch" }
$manifest = [ordered]@{ utc=[DateTime]::UtcNow.ToString('o'); pid=$process.Id; fixture='disposable authoritative inventory dialogs; test-authored wording and confirmation policy'; inputs=@($exe,(Join-Path $assets 'items.dat'),(Join-Path $fixtureRoot 'main.cpp'),(Join-Path $fixtureRoot 'session.hpp'),(Join-Path $fixtureRoot 'dialog_fixture.hpp')) | ForEach-Object { [ordered]@{path=$_;sha256=(Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash} } }
$manifest | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $session.FullName 'inputs.json') -Encoding utf8
Write-Output "Disposable inventory dialog fixture PID $($process.Id); UDP 17091 / HTTP 80; logs $($session.FullName)"
