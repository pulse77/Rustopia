<#
Launches the REAL, installed Growtopia.exe pointed at a private server, using the
client's own `server=`/`port=`/`loginurl=` command-line override (see
docs/research/login-flow/5.63-runtime-login-override.md). Makes NO change to the hosts
file, the Windows certificate store, or any system-wide environment variable: the
WebView2 certificate-bypass flag is set only on this one child process's environment
block.

This DOES launch your real, installed game. It still makes one real, read-only HTTPS
request to the live growtopia1.com discovery endpoint before the override takes effect
(the same request the client always makes on an ordinary launch) — nothing is sent to it
beyond the normal version/protocol/platform fields. Everything after that (the game-server
connection and the login page) is redirected locally.

Back up %LOCALAPPDATA%\Growtopia\save.dat yourself first if you care about it: a normal
login through this script writes to the real game's real save file, same as any other
launch.

Requires generate-test-cert.ps1 to have been run first (or pass -SpkiPin / -CertPath /
-KeyPath yourself). Starts mock_login_page.py on 127.0.0.1:443 unless -SkipMockPage is
given (e.g. because you are pointing -LoginUrl at your server's own login page instead).
#>
param(
    [string]$GrowtopiaExe = (Join-Path $env:LOCALAPPDATA 'Growtopia\Growtopia.exe'),
    [string]$ServerIp = '127.0.0.1',
    [int]$ServerPort = 17236,
    [string]$LoginUrl = '127.0.0.1',
    [string]$CertDir = (Join-Path $PSScriptRoot 'out'),
    [string]$SpkiPin,
    [switch]$SkipMockPage,
    [string]$PythonExe = 'python'
)
$ErrorActionPreference = 'Stop'

if (-not (Test-Path $GrowtopiaExe)) {
    throw "Growtopia.exe not found at '$GrowtopiaExe'. Pass -GrowtopiaExe explicitly."
}

$certPath = Join-Path $CertDir 'mock-login.crt.pem'
$keyPath = Join-Path $CertDir 'mock-login.key.pem'

if (-not $SpkiPin) {
    if (-not (Test-Path $certPath)) {
        throw "No certificate at '$certPath'. Run generate-test-cert.ps1 first, or pass -SpkiPin and -SkipMockPage."
    }
    # Each openssl step writes to a temp file; chaining openssl-to-openssl through a
    # PowerShell pipe corrupts the intermediate binary (see generate-test-cert.ps1).
    $tmpPub = Join-Path $CertDir 'launch.pubkey.pem.tmp'
    $tmpDer = Join-Path $CertDir 'launch.pubkey.der.tmp'
    $tmpDigest = Join-Path $CertDir 'launch.spki.sha256.tmp'
    openssl x509 -in $certPath -pubkey -noout -out $tmpPub
    openssl pkey -pubin -in $tmpPub -outform der -out $tmpDer
    openssl dgst -sha256 -binary -out $tmpDigest $tmpDer
    $SpkiPin = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($tmpDigest))
    Remove-Item $tmpPub, $tmpDer, $tmpDigest -Force -ErrorAction SilentlyContinue
    Write-Output "Derived SPKI pin from $certPath : $SpkiPin"
}

$mockProc = $null
if (-not $SkipMockPage) {
    if (-not (Test-Path $certPath) -or -not (Test-Path $keyPath)) {
        throw "Mock login page needs '$certPath' and '$keyPath'. Run generate-test-cert.ps1, or pass -SkipMockPage."
    }
    $scriptPath = Join-Path $PSScriptRoot 'mock_login_page.py'
    Write-Output "Starting mock login page: $PythonExe -I `"$scriptPath`" --cert `"$certPath`" --key `"$keyPath`""
    $mockOut = Join-Path $CertDir 'mock-login.out.log'
    $mockErr = Join-Path $CertDir 'mock-login.err.log'
    $mockProc = Start-Process -FilePath $PythonExe -ArgumentList @('-I', "`"$scriptPath`"", '--cert', "`"$certPath`"", '--key', "`"$keyPath`"") -PassThru -WindowStyle Hidden -RedirectStandardOutput $mockOut -RedirectStandardError $mockErr
    Start-Sleep -Seconds 1
    if ($mockProc.HasExited) {
        throw "mock_login_page.py exited immediately (port 443 busy, or the cert/key failed to load). Check its console window."
    }
}

try {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $GrowtopiaExe
    $psi.Arguments = "server=$ServerIp port=$ServerPort loginurl=$LoginUrl"
    $psi.UseShellExecute = $false
    # Inherit the current environment, then set only this child's WebView2 flag —
    # the user's shell and every other process keep their own environment untouched.
    foreach ($entry in [System.Environment]::GetEnvironmentVariables().GetEnumerator()) {
        $psi.EnvironmentVariables[$entry.Key] = $entry.Value
    }
    $psi.EnvironmentVariables['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'] =
        "--ignore-certificate-errors-spki-list=$SpkiPin"

    Write-Output "Launching: `"$GrowtopiaExe`" $($psi.Arguments)"
    Write-Output "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS (this process only) = $($psi.EnvironmentVariables['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'])"
    $gameProc = [System.Diagnostics.Process]::Start($psi)
    Write-Output "Growtopia.exe PID $($gameProc.Id). Close the game window when you are done; this script does not wait for it."
}
finally {
    if ($mockProc -and -not $mockProc.HasExited) {
        Write-Output "Mock login page PID $($mockProc.Id) is still running (left up for the game's web login step)."
        Write-Output "Stop it yourself when finished: Stop-Process -Id $($mockProc.Id)"
    }
}
