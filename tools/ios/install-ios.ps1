<#
.SYNOPSIS
Waits for the iPhone IPA workflow, then signs and installs the build on the
USB-connected iPhone with plumesign. See README.md beside this script.
#>
[CmdletBinding(DefaultParameterSetName = 'Commit')]
param(
    # Commit to install. It must already be pushed. Defaults to HEAD.
    [Parameter(ParameterSetName = 'Commit')][string]$Commit = 'HEAD',
    # Branch to build when the commit has no successful or pending run.
    [Parameter(ParameterSetName = 'Commit')][string]$DispatchBranch,
    # Install the newest successful build from any branch.
    [Parameter(ParameterSetName = 'Latest', Mandatory)][switch]$Latest,
    # Install a particular workflow run.
    [Parameter(ParameterSetName = 'Run', Mandatory)][long]$RunId,
    # Sign in to the Apple ID used for signing, then exit.
    [Parameter(ParameterSetName = 'Login', Mandatory)][switch]$Login,
    [switch]$DownloadOnly,
    [int]$TimeoutMinutes = 45
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$repo = 'pulse77/Rustopia'
$api = "https://api.github.com/repos/$repo"
$artifactName = 'Rustopia-unsigned-iPhone-IPA'
$plumesign = Join-Path $PSScriptRoot 'plumesign.exe'
# Apple session and signing key live outside the repository.
$state = Join-Path $env:USERPROFILE '.rustopia-ios'

function Invoke-Plumesign([string[]]$Arguments) {
    if (-not (Test-Path $plumesign)) { throw "Missing $plumesign. See tools/ios/README.md." }
    New-Item -ItemType Directory -Force $state | Out-Null
    $oldAppData, $oldLog = $env:APPDATA, $env:RUST_LOG
    try {
        $env:APPDATA = $state
        $env:RUST_LOG = 'info' # plumesign otherwise defaults to debug logging
        & $plumesign @Arguments
        if ($LASTEXITCODE -ne 0) { throw "plumesign failed with exit code $LASTEXITCODE" }
    } finally {
        $env:APPDATA, $env:RUST_LOG = $oldAppData, $oldLog
    }
}

# plumesign 2.7.3 compares --udid with the number Apple's USB service assigns to
# the phone, not with its UDID. The number changes whenever the phone reconnects.
function Get-PhoneDeviceId {
    $query = [Text.Encoding]::UTF8.GetBytes('<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>' +
        '<key>MessageType</key><string>ListDevices</string><key>ClientVersionString</key><string>ios-install</string>' +
        '<key>ProgName</key><string>ios-install</string></dict></plist>')
    try { $client = New-Object Net.Sockets.TcpClient('127.0.0.1', 27015) }
    catch { throw "Apple's USB service is not running. Open iTunes and try again." }
    try {
        $client.ReceiveTimeout = 5000
        $stream = $client.GetStream()
        # Header: total length, protocol version 1, message type 8 (plist), tag.
        foreach ($value in (16 + $query.Length), 1, 8, 1) { $stream.Write([BitConverter]::GetBytes([int]$value), 0, 4) }
        $stream.Write($query, 0, $query.Length)
        $reader = New-Object IO.BinaryReader($stream)
        $length = $reader.ReadInt32()
        $reader.ReadBytes(12) | Out-Null
        $reply = [Text.Encoding]::UTF8.GetString($reader.ReadBytes($length - 16))
    } finally { $client.Close() }
    $ids = @([regex]::Matches($reply, '(?s)<key>Properties</key>\s*<dict>(.*?)</dict>') | ForEach-Object {
        $properties = $_.Groups[1].Value
        if ($properties -match '<key>ConnectionType</key>\s*<string>USB</string>' -and
            $properties -match '<key>DeviceID</key>\s*<integer>(\d+)</integer>') { $Matches[1] }
    })
    if ($ids.Count -ne 1) { throw "Expected one USB-connected iPhone, found $($ids.Count)." }
    return $ids[0]
}

function Get-GitHubHeaders {
    # PowerShell 5.1 can prefix piped text with a byte-order mark. Git ignores
    # unknown fields, so let the mark land on a throwaway first line.
    $reply = "ignored=1`nprotocol=https`nhost=github.com`nusername=$($repo.Split('/')[0])`n" | git credential fill
    $token = ($reply | Where-Object { $_ -like 'password=*' }) -replace '^password=', ''
    if (-not $token) { throw 'Git has no stored GitHub login for this repository.' }
    return @{ Authorization = "Bearer $token"; Accept = 'application/vnd.github+json'; 'User-Agent' = 'ios-install-script' }
}

function Wait-Build([string]$Sha) {
    $deadline = (Get-Date).AddMinutes($TimeoutMinutes)
    $noRunDeadline = (Get-Date).AddMinutes(2)
    $dispatched = $false
    $oldRunId = 0
    $lastStatus = ''
    while ((Get-Date) -lt $deadline) {
        try {
            $run = (Invoke-RestMethod "$api/actions/workflows/ios-ipa.yml/runs?head_sha=$Sha&per_page=20" -Headers $headers).workflow_runs |
                Where-Object { $_.id -gt $oldRunId } | Sort-Object id -Descending | Select-Object -First 1
        } catch {
            $code = [int]$_.Exception.Response.StatusCode
            if ($code -ge 400 -and $code -lt 500) { throw }
            Write-Host 'GitHub is unreachable; retrying.'
            Start-Sleep 20
            continue
        }
        if ($run -and $run.status -eq 'completed' -and $run.conclusion -eq 'success') { return $run }
        $failed = $run -and $run.status -eq 'completed'
        if ($DispatchBranch -and -not $dispatched -and ($failed -or -not $run)) {
            $tip = (Invoke-RestMethod "$api/commits/$([uri]::EscapeDataString($DispatchBranch))" -Headers $headers).sha
            if ($tip -ne $Sha) { throw "$DispatchBranch on GitHub is at $tip, not $Sha. Push first." }
            if ($run) { $oldRunId = $run.id }
            Invoke-RestMethod "$api/actions/workflows/ios-ipa.yml/dispatches" -Method Post -Headers $headers `
                -ContentType 'application/json' -Body (@{ ref = $DispatchBranch } | ConvertTo-Json) | Out-Null
            Write-Host "Started a build of $DispatchBranch."
            $dispatched = $true
            $noRunDeadline = (Get-Date).AddMinutes(2)
        } elseif ($failed) {
            throw "Build ended as '$($run.conclusion)': $($run.html_url)"
        } elseif ($run) {
            if ($run.status -ne $lastStatus) { Write-Host "Build $($run.status): $($run.html_url)" }
            $lastStatus = $run.status
        } elseif ((Get-Date) -gt $noRunDeadline) {
            throw "No build exists for $Sha. Push it, or pass -DispatchBranch <branch>."
        }
        Start-Sleep 20
    }
    throw "No finished build after $TimeoutMinutes minutes."
}

function Save-Ipa($Run) {
    $artifact = (Invoke-RestMethod "$api/actions/runs/$($Run.id)/artifacts" -Headers $headers).artifacts |
        Where-Object { $_.name -eq $artifactName -and -not $_.expired } | Select-Object -First 1
    if (-not $artifact) { throw "Run $($Run.id) has no unexpired IPA." }

    # The download redirects to a signed storage URL; never send the token there.
    $request = [Net.HttpWebRequest]::Create($artifact.archive_download_url)
    $request.AllowAutoRedirect = $false
    $request.UserAgent = $headers['User-Agent']
    $request.Headers['Authorization'] = $headers['Authorization']
    $response = $request.GetResponse()
    $location = $response.Headers['Location']
    $response.Close()
    if (-not $location) { throw 'GitHub did not return a download location.' }

    $folder = Join-Path ([IO.Path]::GetTempPath()) "rustopia-ios-$([guid]::NewGuid().ToString('N'))"
    New-Item -ItemType Directory $folder | Out-Null
    $zip = Join-Path $folder 'artifact.zip'
    Invoke-WebRequest $location -OutFile $zip -UseBasicParsing
    if ($artifact.digest -and $artifact.digest -ne "sha256:$((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower())") {
        throw 'The downloaded build does not match its GitHub checksum.'
    }
    Expand-Archive $zip (Join-Path $folder 'ipa')
    Remove-Item $zip
    return (Join-Path $folder 'ipa\Rustopia.ipa')
}

if ($Login) {
    $email = Read-Host 'Apple ID email'
    try {
        Invoke-Plumesign @('account', 'login', '--username', $email)
    } catch {
        Read-Host "$_. Press Enter to clear the screen" | Out-Null
        Clear-Host # the typed password is visible above
        throw
    }
    Clear-Host
    Write-Host 'Signed in to Apple.'
    return
}

if (-not $DownloadOnly) {
    Get-PhoneDeviceId | Out-Null # fail before a long wait if the phone is absent
    if (-not (Test-Path (Join-Path $state 'PlumeImpactor\accounts.json'))) {
        throw 'Not signed in to Apple. Run install-ios.ps1 -Login first.'
    }
}
$headers = Get-GitHubHeaders
switch ($PSCmdlet.ParameterSetName) {
    'Latest' {
        $run = (Invoke-RestMethod "$api/actions/workflows/ios-ipa.yml/runs?status=success&per_page=1" -Headers $headers).workflow_runs | Select-Object -First 1
        if (-not $run) { throw 'No successful build exists.' }
    }
    'Run' { $run = Invoke-RestMethod "$api/actions/runs/$RunId" -Headers $headers }
    default {
        $sha = git -C $PSScriptRoot rev-parse --verify "$Commit^{commit}"
        if ($LASTEXITCODE -ne 0) { throw "Unknown commit: $Commit" }
        $run = Wait-Build $sha
    }
}
Write-Host "Using run $($run.id): $($run.head_branch) at $($run.head_sha.Substring(0, 7))"
$ipa = Save-Ipa $run
if ($DownloadOnly) {
    Write-Host "Saved $ipa"
    return
}
try {
    Invoke-Plumesign @('sign', '--package', $ipa, '--apple-id', '--register-and-install', '--udid', (Get-PhoneDeviceId))
} finally {
    Remove-Item -Recurse -Force (Split-Path (Split-Path $ipa))
}
Write-Host "Installed $($run.head_sha.Substring(0, 7)) on the iPhone."
