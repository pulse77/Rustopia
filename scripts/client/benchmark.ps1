param(
    [ValidateSet('debug', 'release')][string]$Profile = 'release',
    [ValidateRange(10, 10000)][int]$Samples = 120,
    [string[]]$Sizes = @('1024x768', '1536x1152', '1920x1080'),
    [switch]$Window,
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    if (-not $SkipBuild) {
        if ($Profile -eq 'release') { cargo build --locked --release }
        else { cargo build --locked }
        if ($LASTEXITCODE -ne 0) { throw 'Benchmark build failed' }
    }
    $benchmarkDirectory = Join-Path $PWD ('validation/performance/' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff') + '-' + $Profile)
    New-Item -ItemType Directory -Path $benchmarkDirectory | Out-Null
    $benchmarkExecutable = Join-Path $PWD ('target/' + $Profile + '/growtopia-rs.exe')
    $assetDirectory = (Resolve-Path '../gameFiles/Growtopia v2-994').Path
    $metadata = [ordered]@{
        timestamp = (Get-Date -Format o)
        commit = (git rev-parse HEAD)
        workingTree = @(git status --short)
        profile = $Profile
        samples = $Samples
        cpu = @(Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, NumberOfLogicalProcessors)
        gpu = @(Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion)
        rust = (rustc --version)
        executableSha256 = (Get-FileHash -LiteralPath $benchmarkExecutable -Algorithm SHA256).Hash
        itemsPath = (Join-Path $assetDirectory 'items.dat')
        itemsSha256 = (Get-FileHash -LiteralPath (Join-Path $assetDirectory 'items.dat') -Algorithm SHA256).Hash
        window = [bool]$Window
    }
    $metadata | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $benchmarkDirectory 'environment.json')
    # Sequential cases keep compiles and competing benchmark processes out of the measurements.
    foreach ($resolution in $Sizes) {
        if ($resolution -notmatch '^\d+x\d+$') { throw ('Invalid size: ' + $resolution) }
        $benchmarkOutput = Join-Path $benchmarkDirectory ($resolution + '.csv')
        $mode = if ($Window) { '--benchmark-window' } else { '--benchmark' }
        $benchmarkArguments = @($mode, ('"' + $benchmarkOutput + '"'), '--benchmark-samples', $Samples, '--size', $resolution,
            '--assets', ('"' + $assetDirectory + '"'))
        $benchmarkProcess = Start-Process -FilePath $benchmarkExecutable -ArgumentList $benchmarkArguments -WindowStyle Hidden -Wait -PassThru
        if ($benchmarkProcess.ExitCode -ne 0) { throw ('Benchmark failed at ' + $resolution) }
        $expectedRows = if ($Window) { $Samples } else { 12 }
        if (@(Import-Csv -LiteralPath $benchmarkOutput).Count -ne $expectedRows) {
            throw ('Incomplete benchmark output: ' + $benchmarkOutput)
        }
        Write-Output $benchmarkOutput
    }
    Write-Output ('Environment and results: ' + $benchmarkDirectory)
} finally { Pop-Location }
