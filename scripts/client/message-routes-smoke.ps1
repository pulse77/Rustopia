param([int]$Port = 17281, [int]$HttpPort = 17282, [string]$ClientExecutable)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
if (!$ClientExecutable) { $ClientExecutable = Join-Path $clientRoot 'target\debug\growtopia-rs.exe' }
$captureExe = Join-Path $workspaceRoot 'GrowtopiaServer\server\login-listener-capture.exe'
$assets = Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
foreach ($file in @($ClientExecutable, $captureExe, (Join-Path $assets 'items.dat'))) {
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing input: $file" }
}
if ((Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue) -or
    (Get-NetTCPConnection -LocalPort $HttpPort -State Listen -ErrorAction SilentlyContinue)) { throw 'Validation port occupied; no listener replaced' }
$output = Join-Path $clientRoot ('validation\message-routes-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $output | Out-Null
$ownedExe = Join-Path $output 'listener.exe'
Copy-Item -LiteralPath $captureExe -Destination $ownedExe
$listener = $null
$probe = $null
try {
    $stdout = Join-Path $output 'server-stdout.txt'
    $listener = Start-Process -FilePath $ownedExe -WorkingDirectory $output -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+$assets+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput $stdout -RedirectStandardError (Join-Path $output 'server-stderr.txt')
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        if ($listener.HasExited) { throw "Validation listener exited; inspect $output" }
        $ready = Test-Path -LiteralPath $stdout
        $ready = $ready -and (Select-String -LiteralPath $stdout -SimpleMatch 'Ready.' -Quiet)
        if (!$ready) { Start-Sleep -Milliseconds 100 }
    } while (!$ready -and [DateTime]::UtcNow -lt $deadline)
    if (!$ready) { throw 'Validation listener readiness timeout' }
    $probeOutput = Join-Path $output 'probe-stdout.txt'
    $probe = Start-Process -FilePath $ClientExecutable -WorkingDirectory $clientRoot -ArgumentList @('--interaction-probe','TEST','--server',"127.0.0.1:$Port",'--assets',('"'+$assets+'"'),'--items',('"'+(Join-Path $assets 'items.dat')+'"'),'--media-cache',('"'+(Join-Path $output 'media-cache')+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput $probeOutput -RedirectStandardError (Join-Path $output 'probe-stderr.txt')
    if (!$probe.WaitForExit(55000)) { throw 'Message routes probe exceeded 55 seconds' }
    if ($probe.ExitCode -ne 0) { throw "Message routes probe failed; inspect $output" }
    foreach ($marker in @('interaction-loop PASS','captured-request-routes PASS')) {
        if (!(Select-String -LiteralPath $probeOutput -SimpleMatch $marker -Quiet)) { throw "Missing probe result: $marker" }
    }
    $session = Get-ChildItem -LiteralPath (Join-Path $output 'logs') -Directory | Select-Object -First 1
    $records = Get-Content -LiteralPath (Join-Path $session.FullName 'traffic.jsonl') | ForEach-Object { $_ | ConvertFrom-Json }
    $received = @($records | Where-Object { $_.event -eq 'packet' -and $_.direction -eq 'rx' })
    foreach ($body in @("action|wrench`n|netid|1`n", "action|friends`n", "action|store`nlocation|gem`n")) {
        if (!($received | Where-Object { $_.application_type -eq 2 -and $_.text -ceq $body })) { throw "Missing captured text route: $body" }
    }
    foreach ($id in @(32,242,1404)) {
        $packet = $received | Where-Object { $_.application_type -eq 4 -and $_.update.subtype -eq 3 -and $_.update.data_u32 -eq $id } | Select-Object -First 1
        if (!$packet -or $packet.size -ne 61 -or !$packet.raw_hex.EndsWith('00')) { throw "Missing correctly framed item request: $id" }
    }
    if (!($received | Where-Object { $_.application_type -eq 4 -and $_.update.subtype -eq 0 -and $_.size -eq 61 })) { throw 'Missing 61-byte movement frame' }
    $diagnostics = $records | Where-Object event -eq 'diagnostic'
    foreach ($marker in @('action=wrench','action=friends','action=store','REJECT place: item requires special gameplay')) {
        if (!($diagnostics | Where-Object { $_.message.Contains($marker) })) { throw "Expected fixture limitation not logged: $marker" }
    }
    Write-Output "Captured request routes and ordinary interaction regression PASS; logs $output"
} finally {
    if ($probe -and !$probe.HasExited) { Stop-Process -Id $probe.Id }
    if ($listener -and !$listener.HasExited) {
        $session = Get-ChildItem -LiteralPath (Join-Path $output 'logs') -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($session) {
            New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
            if (!$listener.WaitForExit(10000)) { Stop-Process -Id $listener.Id }
        } else { Stop-Process -Id $listener.Id }
    }
}
