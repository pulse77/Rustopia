param([string]$SourceDirectory)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
if (!$SourceDirectory) { $SourceDirectory = Join-Path $workspaceRoot 'GrowtopiaServer\server' }
$sourceRoot = [IO.Path]::GetFullPath($SourceDirectory)
$patch = Join-Path $workspaceRoot 'server\patches\traffic-capture.patch'
$header = Join-Path $workspaceRoot 'server\support\traffic_log.hpp'
if (!(Test-Path -LiteralPath (Join-Path $sourceRoot 'main.cpp') -PathType Leaf)) { throw 'Missing server main.cpp' }
$headerDestination = Join-Path $sourceRoot 'traffic_log.hpp'
# The supplied GrowID fixture already captures rx/tx and masks credentials.
# Its main.cpp has diverged from the original patch. Accept only the verified
# pair, leaving both files intact and retaining the guards for unknown edits.
if ((Test-Path -LiteralPath $headerDestination -PathType Leaf) -and
    (Get-FileHash -LiteralPath $headerDestination).Hash -eq '6A359C513EEDFE4950B37A45CE61E9C989865F4DFCAE3C1EE0ED10BA7E49FD1B' -and
    (Get-FileHash -LiteralPath (Join-Path $sourceRoot 'main.cpp')).Hash -eq 'A8881AE78CDABC1B018AF929C360F7BB19A607410EB0F0CE0CBD43F176642718') {
    Write-Output "GrowID traffic capture source ready: $sourceRoot"
    return
}
if ((Test-Path -LiteralPath $headerDestination) -and
    (Get-FileHash -LiteralPath $headerDestination).Hash -ne (Get-FileHash -LiteralPath $header).Hash) {
    throw 'Server traffic_log.hpp differs from the maintained capture header; preserve and reconcile it before applying.'
}
function Test-CapturePatch([switch]$Reverse) {
    $arguments = @('-C',$workspaceRoot,'apply','--unsafe-paths','--ignore-space-change','--directory',$sourceRoot,'--check')
    if ($Reverse) { $arguments += '--reverse' }
    $savedPreference = $ErrorActionPreference
    try {
        # PowerShell 5.1 treats expected native stderr as terminating with Stop.
        $ErrorActionPreference = 'Continue'
        $output = & git @arguments $patch 2>&1
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $savedPreference }
    return @{ Code = $code; Output = $output }
}
$check = Test-CapturePatch -Reverse
if ($check.Code -ne 0) {
    $check = Test-CapturePatch
    if ($check.Code -ne 0) { throw "Server source differs from the expected fixture: $($check.Output)" }
    & git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot $patch
    if ($LASTEXITCODE -ne 0) { throw 'Traffic capture patch application failed' }
}
if (!(Test-Path -LiteralPath $headerDestination)) { Copy-Item -LiteralPath $header -Destination $headerDestination }
Write-Output "Traffic capture source ready: $sourceRoot"
