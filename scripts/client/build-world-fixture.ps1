param([Parameter(Mandatory)][string]$OutputDirectory)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent; $clientRoot = Join-Path $workspaceRoot 'client'
$serverRoot = Join-Path $workspaceRoot 'GrowtopiaServer\server'
$validationRoot = [IO.Path]::GetFullPath((Join-Path $clientRoot 'validation'))
$outputRoot = [IO.Path]::GetFullPath($OutputDirectory)
if (!$outputRoot.StartsWith($validationRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) { throw 'Fixture outputs must be below client/validation' }
$sourceRoot = Join-Path $outputRoot 'fixture-source'
New-Item -ItemType Directory -Path $sourceRoot | Out-Null
foreach ($file in @('main.cpp', 'protocol.hpp', 'items.hpp', 'gameplay.hpp', 'session.hpp', 'self_test.hpp', 'splice-recipes.hpp')) {
    Copy-Item -LiteralPath (Join-Path $serverRoot $file) -Destination (Join-Path $sourceRoot $file)
}
Copy-Item -LiteralPath (Join-Path $serverRoot 'items') -Destination (Join-Path $sourceRoot 'items') -Recurse
if (Test-Path (Join-Path $serverRoot 'traffic_log.hpp')) {
    Copy-Item -LiteralPath (Join-Path $serverRoot 'traffic_log.hpp') -Destination $sourceRoot
}
if (!(Select-String -LiteralPath (Join-Path $sourceRoot 'session.hpp') -SimpleMatch 'world_players;' -Quiet)) {
    & (Join-Path (Split-Path $PSScriptRoot -Parent) 'server\apply-multiplayer-server.ps1') -SourceDirectory $sourceRoot
    if ($LASTEXITCODE -ne 0) { throw 'Multiplayer fixture patch failed' }
}
python (Join-Path (Split-Path $PSScriptRoot -Parent) 'server\modern559-patch-fixture.py') $sourceRoot --legacy
if ($LASTEXITCODE -ne 0) { throw 'Chat fixture patch failed' }
$sessionPath = Join-Path $sourceRoot 'session.hpp'
$sessionSource = [IO.File]::ReadAllText($sessionPath)
$needle = '    if(action=="join_request") {'
if (($sessionSource.Split(@($needle), [StringSplitOptions]::None)).Count -ne 2) { throw 'Fixture insertion point changed; inspect supplied source' }
# Windows 2.994 dispatch evidence: 1401a5bfc -> 140232808 -> 140231bec.
# available=0 existing; 1 creatable; -1 invalid. TEST is supplied fixture world.
$handler = @'
    if(action=="validate_world") {
        if(s.phase!=Phase::menu) return;
        auto name=field(f,"name");
        for(char& c:name) c=char(std::toupper(static_cast<unsigned char>(c)));
        bool valid=!name.empty() && name.size()<=24 && std::all_of(name.begin(),name.end(),[](unsigned char c) {
            return (c>='A'&&c<='Z')||(c>='0'&&c<='9');
        });
        int available=!valid?-1:(name=="TEST"?0:1);
        send_text(peer,3,"action|world_validated\navailable|"+std::to_string(available)+"\nworld_name|"+name+"\n");
        log("WORLD_VALIDATED name="+name+" available="+std::to_string(available)+" synthetic-fixture=true");
        return;
    }
'@
[IO.File]::WriteAllText($sessionPath, $sessionSource.Replace($needle, $handler + [Environment]::NewLine + $needle))
$enetRoot = Join-Path $serverRoot 'vendor\enet'
$buildRoot = Join-Path $outputRoot 'fixture-build'
New-Item -ItemType Directory -Path $buildRoot | Out-Null
$objects = @()
foreach ($unit in @('callbacks', 'compress', 'host', 'list', 'packet', 'peer', 'protocol', 'win32')) {
    $object = Join-Path $buildRoot "$unit.o"
    & gcc -O2 -I (Join-Path $enetRoot 'include') -c (Join-Path $enetRoot "$unit.c") -o $object
    if ($LASTEXITCODE -ne 0) { throw "Fixture ENet compilation failed: $unit" }
    $objects += $object
}
& g++ -std=c++17 -O2 -Wall -Wextra -static -I (Join-Path $enetRoot 'include') (Join-Path $sourceRoot 'main.cpp') @objects -lws2_32 -lwinmm -o (Join-Path $outputRoot 'listener.exe')
if ($LASTEXITCODE -ne 0) { throw 'Fixture listener compilation failed' }
Copy-Item -LiteralPath (Join-Path $enetRoot 'LICENSE') -Destination (Join-Path $outputRoot 'ENET-LICENSE.txt')
Write-Output "Built isolated synthetic world validation fixture: $outputRoot"
