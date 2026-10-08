param(
    [int]$Port = 17194,
    [switch]$WindowSmoke
)
$ErrorActionPreference = 'Stop'
$clientRoot = Split-Path $PSScriptRoot -Parent
$workspaceRoot = Split-Path $clientRoot -Parent
$clientExe = Join-Path $clientRoot 'target\debug\growtopia-title.exe'
$serverExe = Join-Path $workspaceRoot 'GrowtopiaServer\server\login-listener-items.exe'
$itemsFixture = Join-Path $workspaceRoot 'GrowtopiaServer\GrowtopiaGame\items-legacy-avatar.dat'
foreach ($inputFile in @($clientExe, $serverExe, $itemsFixture)) {
    if (!(Test-Path -LiteralPath $inputFile -PathType Leaf)) { throw "Missing input: $inputFile" }
}
if ($Port -lt 1 -or $Port -gt 65535) { throw 'Port must be 1..65535' }
# Refuse an occupied port without stopping any existing process.
$portCheck = [System.Net.Sockets.UdpClient]::new()
try {
    $portCheck.Client.ExclusiveAddressUse = $true
    $portCheck.Client.Bind([System.Net.IPEndPoint]::new([System.Net.IPAddress]::Loopback, $Port))
} finally { $portCheck.Dispose() }
$outputDir = Join-Path $clientRoot ('validation\network-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $outputDir | Out-Null
$ownedServerExe = Join-Path $outputDir 'listener.exe'
Copy-Item -LiteralPath $serverExe -Destination $ownedServerExe
$listener = $null
try {
    $listener = Start-Process -FilePath $ownedServerExe -ArgumentList @('--http-port', '0', '--port', "$Port", '--items', ('"' + $itemsFixture + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'server-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'server-stderr.txt')
    $readyDeadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        if ($listener.HasExited) { throw "Validation server exited: $($listener.ExitCode)" }
        $ready = Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue | Where-Object OwningProcess -eq $listener.Id
        if (!$ready) { Start-Sleep -Milliseconds 50 }
    } while (!$ready -and [DateTime]::UtcNow -lt $readyDeadline)
    if (!$ready) { throw 'Validation server did not bind its UDP port' }
    $probe = Start-Process -FilePath $clientExe -ArgumentList @('--network-probe', '--server', "127.0.0.1:$Port") -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'probe-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'probe-stderr.txt')
    if (!$probe.WaitForExit(55000)) { $probe.Kill(); throw 'Network probe exceeded 55 seconds' }
    if ($probe.ExitCode -ne 0) { throw "Network probe failed: $($probe.ExitCode); logs: $outputDir" }
    if (!(Select-String -LiteralPath (Join-Path $outputDir 'probe-stdout.txt') -SimpleMatch 'items-validated' -Quiet)) { throw 'Probe did not report item validation' }
    if (!(Select-String -LiteralPath (Join-Path $outputDir 'probe-stdout.txt') -SimpleMatch 'source=Downloaded' -Quiet)) { throw 'Probe did not validate a downloaded database' }
    $cacheProbe = Start-Process -FilePath $clientExe -ArgumentList @('--network-probe', '--server', "127.0.0.1:$Port", '--items', ('"' + $itemsFixture + '"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $outputDir 'cache-probe-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'cache-probe-stderr.txt')
    if (!$cacheProbe.WaitForExit(20000)) { $cacheProbe.Kill(); throw 'Cached-item probe exceeded 20 seconds' }
    if ($cacheProbe.ExitCode -ne 0) { throw "Cached-item probe failed: $($cacheProbe.ExitCode); logs: $outputDir" }
    if (!(Select-String -LiteralPath (Join-Path $outputDir 'cache-probe-stdout.txt') -SimpleMatch 'source=Cached' -Quiet)) { throw 'Cached-item probe did not validate the matching cache' }
    if ($WindowSmoke) {
        # A visible window is intentional for the requested window validation.
        $window = Start-Process -FilePath $clientExe -WorkingDirectory $clientRoot -ArgumentList @('--smoke-test', '--server', "127.0.0.1:$Port", '--save', ('"' + (Join-Path $outputDir 'absent-save.dat') + '"')) -PassThru -RedirectStandardOutput (Join-Path $outputDir 'window-stdout.txt') -RedirectStandardError (Join-Path $outputDir 'window-stderr.txt')
        if (!$window.WaitForExit(45000)) { $window.Kill(); throw 'Window smoke exceeded 45 seconds' }
        if ($window.ExitCode -ne 0) { throw "Window smoke failed: $($window.ExitCode); logs: $outputDir" }
        if (!(Select-String -LiteralPath (Join-Path $outputDir 'window-stdout.txt') -SimpleMatch 'Connect reached private-server item validation' -Quiet)) { throw 'Window smoke did not report menu item validation' }
    }
    Write-Output "Private-server downloaded and cached item validation PASS; logs: $outputDir"
} finally {
    if ($null -ne $listener -and !$listener.HasExited) { Stop-Process -Id $listener.Id }
}
