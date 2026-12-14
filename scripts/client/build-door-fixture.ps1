param([string]$FixtureName='door-fixture')
$ErrorActionPreference='Stop'
if ($FixtureName -notmatch '^door-fixture(?:-[a-z0-9-]+)?$') {throw 'Invalid fixture folder name'}
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$sourceRoot=Join-Path $workspaceRoot 'GrowtopiaServer\server'
& (Join-Path (Split-Path $PSScriptRoot -Parent) 'server\apply-world-permissions-server.ps1') -SourceDirectory $sourceRoot
$fixtureRoot=Join-Path (Join-Path $clientRoot 'target') $FixtureName
$exe=Join-Path $fixtureRoot 'login-listener-doors.exe'
if (Get-CimInstance Win32_Process -Filter "Name='login-listener-doors.exe'" | Where-Object ExecutablePath -IEQ $exe) {throw 'Stop the door fixture before rebuilding'}
New-Item -ItemType Directory -Force -Path $fixtureRoot | Out-Null
foreach ($file in @('main.cpp','session.hpp','protocol.hpp','gameplay.hpp','items.hpp','self_test.hpp','traffic_log.hpp','build.ps1','splice-recipes.hpp')) {
    Copy-Item -LiteralPath (Join-Path $sourceRoot $file) -Destination (Join-Path $fixtureRoot $file) -Force
}
Copy-Item -LiteralPath (Join-Path $sourceRoot 'items') -Destination $fixtureRoot -Recurse -Force
New-Item -ItemType Directory -Force -Path (Join-Path $fixtureRoot 'vendor') | Out-Null
Copy-Item -LiteralPath (Join-Path $sourceRoot 'vendor\enet') -Destination (Join-Path $fixtureRoot 'vendor') -Recurse -Force
Copy-Item -LiteralPath (Join-Path $workspaceRoot 'server\support\door_fixture.hpp') -Destination $fixtureRoot -Force
& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --recount --directory $fixtureRoot (Join-Path $workspaceRoot 'server\patches\door-fixture.patch')
if ($LASTEXITCODE -ne 0) {throw 'Door fixture patch failed'}
& (Join-Path $fixtureRoot 'build.ps1') -OutputPath $exe
Write-Output "Door collision fixture: $exe"
