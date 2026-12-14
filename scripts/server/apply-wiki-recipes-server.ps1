param([string]$SourceDirectory)
$ErrorActionPreference='Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
if (!$SourceDirectory) { $SourceDirectory=Join-Path $workspaceRoot 'GrowtopiaServer/server' }
$sourceRoot=[IO.Path]::GetFullPath($SourceDirectory)
function Sync-RecipeHeader {
    $generated=Join-Path $workspaceRoot 'server\data/splice-recipes.hpp'
    $installed=Join-Path $sourceRoot 'splice-recipes.hpp'
    if (!(Test-Path -LiteralPath $installed) -or (Get-FileHash -LiteralPath $generated).Hash -ne (Get-FileHash -LiteralPath $installed).Hash) {
        Copy-Item -LiteralPath $generated -Destination $installed
    }
}
$patch=Join-Path $workspaceRoot 'server\patches/wiki-recipes.patch'
$check=& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot --reverse --check $patch 2>&1
if ($LASTEXITCODE -eq 0) {
    Sync-RecipeHeader
    Write-Output 'Wiki recipes server patch already applied'; return
}
$check=& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot --check $patch 2>&1
if ($LASTEXITCODE -ne 0) { throw "Server differs from the expected splicing baseline: $check" }
& git -C $workspaceRoot apply --unsafe-paths --ignore-space-change --directory $sourceRoot $patch
if ($LASTEXITCODE -ne 0) { throw 'Wiki recipes patch failed' }
Sync-RecipeHeader
Write-Output "Applied wiki recipe source patch: $sourceRoot"
