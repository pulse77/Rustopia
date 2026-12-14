param()
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$sourceRoot = Join-Path $workspaceRoot 'GrowtopiaServer\server'
$fixtureRoot = Join-Path $clientRoot 'target\dialog-fixture'
$exe = Join-Path $fixtureRoot 'login-listener-dialogs.exe'
if (Get-CimInstance Win32_Process -Filter "Name='login-listener-dialogs.exe'" | Where-Object ExecutablePath -IEQ $exe) {
    throw 'Stop the running dialog fixture before rebuilding it'
}
New-Item -ItemType Directory -Force -Path $fixtureRoot | Out-Null
foreach ($file in @('main.cpp','session.hpp','protocol.hpp','gameplay.hpp','items.hpp','self_test.hpp','traffic_log.hpp','build.ps1','splice-recipes.hpp')) {
    Copy-Item -LiteralPath (Join-Path $sourceRoot $file) -Destination (Join-Path $fixtureRoot $file) -Force
}
New-Item -ItemType Directory -Force -Path (Join-Path $fixtureRoot 'vendor') | Out-Null
Copy-Item -LiteralPath (Join-Path $sourceRoot 'items') -Destination $fixtureRoot -Recurse -Force
Copy-Item -LiteralPath (Join-Path $sourceRoot 'vendor\enet') -Destination (Join-Path $fixtureRoot 'vendor') -Recurse -Force
Copy-Item -LiteralPath (Join-Path $workspaceRoot 'server\support\dialog_fixture.hpp') -Destination $fixtureRoot -Force
& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $fixtureRoot (Join-Path $workspaceRoot 'server\patches\dialog-fixture.patch')
if ($LASTEXITCODE -ne 0) { throw 'Dialog fixture patch failed' }
$testExe = Join-Path $fixtureRoot 'dialog-fixture-test.exe'
& g++ -std=c++17 -O2 -Wall -Wextra (Join-Path $workspaceRoot 'server\support\dialog_fixture_test.cpp') -o $testExe
if ($LASTEXITCODE -ne 0) { throw 'Dialog fixture test compilation failed' }
& $testExe
if ($LASTEXITCODE -ne 0) { throw 'Dialog fixture tests failed' }
& (Join-Path $fixtureRoot 'build.ps1') -OutputPath (Join-Path $fixtureRoot 'login-listener-dialogs.exe')
& $exe --self-test
if ($LASTEXITCODE -ne 0) { throw 'Copied listener self-test failed' }
Write-Output "Disposable authoritative inventory dialog fixture: $fixtureRoot"
