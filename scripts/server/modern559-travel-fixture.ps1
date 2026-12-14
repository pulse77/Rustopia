# SPDX-License-Identifier: MIT
# Launch distinct local worlds from a freshly built copied fixture. No supplied data is written.
param([Parameter(Mandatory)][string]$FixtureDirectory,
      [ValidateRange(1024,65532)][int]$GamePort=19380, [switch]$InstalledMedia,[switch]$Stop)
$ErrorActionPreference='Stop'
$clientRoot=Join-Path (Split-Path (Split-Path $PSScriptRoot -Parent) -Parent) 'client'
$root=[IO.Path]::GetFullPath($FixtureDirectory)
$validation=[IO.Path]::GetFullPath((Join-Path $clientRoot 'validation'))
if(!$root.StartsWith($validation+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or $root -notmatch 'modern559'){
    throw 'Use a modern559 fixture below client/validation'
}
$runner=Join-Path $PSScriptRoot 'modern559-run-fixture.ps1'
$worlds=@('TEST','BUYWINGS')
if($Stop){
    foreach($world in $worlds){
        & $runner -FixtureDirectory (Join-Path $root $world) -Stop
    }
    return
}
$priorWorld=$env:GT_TRAVEL_WORLD
$priorPort=$env:GT_TRAVEL_PORT
$started=@()
$media=@{}
if($InstalledMedia) {
    $installed=Join-Path $env:LOCALAPPDATA 'Growtopia'
    $media=@{Assets=$installed; Items=(Join-Path $installed 'cache/items.dat')}
}
try {
    for($i=0;$i -lt $worlds.Length;$i++){
        $dir=Join-Path $root $worlds[$i]
        $exe=Join-Path $dir 'modern559-listener.exe'
        if(!(Test-Path -LiteralPath $dir)){
            New-Item -ItemType Directory -Path $dir | Out-Null
            Copy-Item -LiteralPath (Join-Path $root 'modern559-listener.exe') -Destination $exe
        }
        $env:GT_TRAVEL_WORLD=$worlds[$i]
        $env:GT_TRAVEL_PORT=[string]($GamePort+2*(1-$i))
        $process=& $runner -FixtureDirectory $dir -GamePort ($GamePort+2*$i) @media
        $started+=$dir
        $process
        Start-Sleep -Milliseconds 900
        if(!(Get-Process -Id $process.Id -ErrorAction SilentlyContinue)){throw "Failed to start $dir, check listener stderr"}
    }
} catch {
    foreach($dir in $started){ & $runner -FixtureDirectory $dir -Stop }
    throw
} finally {
    $env:GT_TRAVEL_WORLD=$priorWorld
    $env:GT_TRAVEL_PORT=$priorPort
}
