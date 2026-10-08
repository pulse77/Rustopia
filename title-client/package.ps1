$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    New-Item -ItemType Directory -Force -Path 'dist' | Out-Null
    Copy-Item -LiteralPath 'target/debug/growtopia-title.exe' -Destination 'dist/Growtopia.exe'
    Write-Output 'Built dist/Growtopia.exe (original game files unchanged)'
} finally { Pop-Location }
