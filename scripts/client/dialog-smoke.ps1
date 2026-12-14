param([int]$Port=17350,[int]$HttpPort=17351,[string]$ClientExecutable)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
if (!$ClientExecutable) { $ClientExecutable=Join-Path $clientRoot 'target\release\growtopia-rs.exe' }
$serverExe=Join-Path $clientRoot 'target\dialog-fixture\login-listener-dialogs.exe'
$assets=Join-Path $workspaceRoot 'gameFiles/Growtopia v2-994'
foreach ($file in @($ClientExecutable,$serverExe)) { if (!(Test-Path -LiteralPath $file)) { throw "Missing $file" } }
if ((Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue) -or (Get-NetTCPConnection -LocalPort $HttpPort -State Listen -ErrorAction SilentlyContinue)) { throw 'Test ports occupied; no listener replaced' }
$output=Join-Path $clientRoot ('validation\dialogs-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $output | Out-Null
$ownedExe=Join-Path $output 'listener.exe'
Copy-Item -LiteralPath $serverExe -Destination $ownedExe
$listener=$null; $probe=$null
try {
    $stdout=Join-Path $output 'server-stdout.txt'
    $listener=Start-Process -FilePath $ownedExe -WorkingDirectory $output -ArgumentList @('--port',"$Port",'--http-port',"$HttpPort",'--gameDir',('"'+$assets+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput $stdout -RedirectStandardError (Join-Path $output 'server-stderr.txt')
    $deadline=[DateTime]::UtcNow.AddSeconds(10)
    do {
        if ($listener.HasExited) { throw "Listener exited; inspect $output" }
        $ready=(Test-Path -LiteralPath $stdout) -and (Select-String -LiteralPath $stdout -SimpleMatch 'Ready.' -Quiet)
        if (!$ready) { Start-Sleep -Milliseconds 100 }
    } while (!$ready -and [DateTime]::UtcNow -lt $deadline)
    if (!$ready) { throw 'Listener readiness timeout' }
    $probeOutput=Join-Path $output 'probe-stdout.txt'
    $probe=Start-Process -FilePath $ClientExecutable -WorkingDirectory $clientRoot -ArgumentList @('--dialog-probe','TEST','--server',"127.0.0.1:$Port",'--assets',('"'+$assets+'"'),'--items',('"'+(Join-Path $assets 'items.dat')+'"'),'--media-cache',('"'+(Join-Path $output 'media-cache')+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput $probeOutput -RedirectStandardError (Join-Path $output 'probe-stderr.txt')
    if (!$probe.WaitForExit(55000)) { throw 'Dialog probe timed out' }
    if ($probe.ExitCode -ne 0 -or !(Select-String -LiteralPath $probeOutput -SimpleMatch 'dialog-probe PASS' -Quiet)) { throw "Dialog probe failed; inspect $output" }
    $session=Get-ChildItem -LiteralPath (Join-Path $output 'logs') -Directory | Select-Object -First 1
    $records=Get-Content -LiteralPath (Join-Path $session.FullName 'traffic.jsonl') | ForEach-Object { $_ | ConvertFrom-Json -AsHashtable }
    $returns=@($records | Where-Object { $_.event -eq 'packet' -and $_.direction -eq 'rx' -and $_.text -like "action|dialog_return*" })
    if ($returns.Count -ne 17) { throw "Expected 17 submits including adversarial requests; got $($returns.Count)" }
    foreach ($pattern in @('(?s)^action\|dialog_return\ndialog_name\|probe_drop\nitemID\|2\|\nfixtureToken\|(?:\d+\||\[REDACTED\])\ncount\|3\n$', '(?s)^action\|dialog_return\ndialog_name\|probe_trash_confirm\nitemID\|2\|\nfixtureToken\|(?:\d+\||\[REDACTED\])\n$', '(?s)^action\|dialog_return\ndialog_name\|probe_info\nitemID\|2\|\nfixtureToken\|(?:\d+\||\[REDACTED\])\nbuttonClicked\|ack_info\n\n$')) {
        if (!($returns | Where-Object { $_.application_type -eq 2 -and $_.text -match $pattern })) { throw "Missing fixture return pattern: $pattern" }
    }
    $serverLog=Get-Content -LiteralPath (Join-Path $session.FullName 'server.log') -Raw
    foreach ($expected in @('DIALOG_FIXTURE drop: item 2 x3.','DIALOG_FIXTURE trash: item 2 x4.','DIALOG_FIXTURE REJECT invalid quantity','DIALOG_FIXTURE REJECT stale or mismatched dialog','DIALOG_FIXTURE REJECT inventory changed while dialog open','DIALOG_FIXTURE drop: item 2 x5.')) {
        if (!$serverLog.Contains($expected)) { throw "Missing authoritative fixture result: $expected" }
    }
    Write-Output "Disposable dialog ENet authoritative mutations/adversarial checks PASS; screenshots and logs $output"
} finally {
    if ($probe -and !$probe.HasExited) { Stop-Process -Id $probe.Id }
    if ($listener -and !$listener.HasExited) {
        $session=Get-ChildItem -LiteralPath (Join-Path $output 'logs') -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($session) {
            New-Item -ItemType File -Path (Join-Path $session.FullName 'stop-request') -Force | Out-Null
            if (!$listener.WaitForExit(10000)) { Stop-Process -Id $listener.Id }
        } else { Stop-Process -Id $listener.Id }
    }
}
