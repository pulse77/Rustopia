param([string]$SourceDirectory)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
if (!$SourceDirectory) { $SourceDirectory=Join-Path $workspaceRoot 'GrowtopiaServer\server' }
$sourceRoot=[IO.Path]::GetFullPath($SourceDirectory)
$patch=Join-Path $workspaceRoot 'server\patches\world-permissions.patch'
$check=& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot --reverse --check $patch 2>&1
if ($LASTEXITCODE -eq 0) { Write-Output 'World permissions server patch already applied'; return }
$check=& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot --check $patch 2>&1
if ($LASTEXITCODE -ne 0) { throw "Server source differs from expected fixture: $check" }
& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot $patch
if ($LASTEXITCODE -ne 0) { throw 'World permissions patch application failed' }
Write-Output "Applied world permissions source patch: $sourceRoot"
