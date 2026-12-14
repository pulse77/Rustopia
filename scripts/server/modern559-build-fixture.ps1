param([Parameter(Mandatory)][string]$OutputDirectory,[switch]$Legacy,[switch]$Auth)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$validationRoot=[IO.Path]::GetFullPath((Join-Path $clientRoot 'validation'))
$outputRoot=[IO.Path]::GetFullPath($OutputDirectory)
if (!$outputRoot.StartsWith($validationRoot+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or $outputRoot -notmatch 'modern559') {throw 'Outputs must be a new modern559 path below client/validation'}
if (Test-Path -LiteralPath $outputRoot) {throw 'Use a new output directory; this builder never replaces existing fixtures'}
$serverRoot=Join-Path $workspaceRoot 'GrowtopiaServer/server'
$sourceRoot=Join-Path $outputRoot 'fixture-source'
New-Item -ItemType Directory -Path $sourceRoot | Out-Null
foreach($file in @('main.cpp','protocol.hpp','items.hpp','gameplay.hpp','session.hpp','self_test.hpp','traffic_log.hpp','splice-recipes.hpp')) {Copy-Item -LiteralPath (Join-Path $serverRoot $file) -Destination (Join-Path $sourceRoot $file)}
Copy-Item -LiteralPath (Join-Path $serverRoot 'items') -Destination (Join-Path $sourceRoot 'items') -Recurse
$options = @()
if ($Legacy) { $options += '--legacy' }
if ($Auth) { Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'mock_auth.hpp') -Destination (Join-Path $sourceRoot 'mock_auth.hpp') }
python (Join-Path $PSScriptRoot 'modern559-patch-fixture.py') $sourceRoot @options
if($LASTEXITCODE -ne 0){throw 'Modern fixture patch failed'}
if ($Auth) {
    python (Join-Path $PSScriptRoot 'modern562-auth-patch.py') $sourceRoot
    if($LASTEXITCODE -ne 0){throw 'Auth fixture patch failed'}
}
$enetRoot=Join-Path $serverRoot 'vendor/enet'
$buildRoot=Join-Path $outputRoot 'fixture-build'
New-Item -ItemType Directory -Path $buildRoot | Out-Null
$objects=@()
foreach($unit in @('callbacks','compress','host','list','packet','peer','protocol','win32')){
 $object=Join-Path $buildRoot "$unit.o"
 gcc -O2 -I (Join-Path $enetRoot 'include') -c (Join-Path $enetRoot "$unit.c") -o $object
 if($LASTEXITCODE -ne 0){throw "ENet compile failed: $unit"};$objects+=$object
}
g++ -std=c++17 -O2 -Wall -Wextra -static -I (Join-Path $enetRoot 'include') (Join-Path $sourceRoot 'main.cpp') @objects -lws2_32 -lwinmm -o (Join-Path $outputRoot 'modern559-listener.exe')
if($LASTEXITCODE -ne 0){throw 'Modern fixture listener compile failed'}
Copy-Item -LiteralPath (Join-Path $enetRoot 'LICENSE') -Destination (Join-Path $outputRoot 'ENET-LICENSE.txt')
Get-ChildItem -LiteralPath $sourceRoot -File | Get-FileHash -Algorithm SHA256 | Select-Object Path,Hash | ConvertTo-Json | Set-Content (Join-Path $outputRoot 'modern559-source-hashes.json')
Write-Output "Built synthetic modern559 listener: $outputRoot"
