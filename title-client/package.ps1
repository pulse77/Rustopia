$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    New-Item -ItemType Directory -Force -Path 'dist' | Out-Null
    Copy-Item -LiteralPath 'target/release/growtopia-rs.exe' -Destination 'dist/growtopia-rs.exe'
    Write-Output 'Built dist/growtopia-rs.exe (original game files unchanged)'
} finally { Pop-Location }
