param([string]$SourceDirectory)
$ErrorActionPreference='Stop'
$workspaceRoot=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
if (!$SourceDirectory) { $SourceDirectory=Join-Path $workspaceRoot 'GrowtopiaServer\server' }
$sourceRoot=[IO.Path]::GetFullPath($SourceDirectory)
foreach ($file in @('session.hpp','main.cpp')) {
    if (!(Test-Path -LiteralPath (Join-Path $sourceRoot $file) -PathType Leaf)) { throw "Missing server source: $file" }
}
$patch=Join-Path (Split-Path $PSScriptRoot -Parent) 'server-patches\multiplayer.patch'
# Explicit source directory; no reset, deletion or replacement of server data.
$check=& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot --reverse --check $patch 2>&1
if ($LASTEXITCODE -eq 0) { Write-Output 'Multiplayer server patch already applied'; return }
$check=& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot --check $patch 2>&1
if ($LASTEXITCODE -ne 0) { throw "Server source differs from the expected fixture; patch not applied: $check" }
& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot $patch
if ($LASTEXITCODE -ne 0) { throw 'Multiplayer patch application failed' }
Write-Output "Applied multiplayer source patch: $sourceRoot"
