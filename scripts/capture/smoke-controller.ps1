# SPDX-License-Identifier: MIT
# Exercise controller native APIs against this PowerShell process only.
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$toolRoot = Join-Path $workspaceRoot 'tools\packet-capture'
$ErrorActionPreference='Stop'
$source=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'capture.ps1') -Raw
$native=$source.Split(@("@'"),[StringSplitOptions]::None)[1].Split(@("'@"),[StringSplitOptions]::None)[0]
Add-Type -TypeDefinition $native
$errors=$null; $tokens=$null
$ast=[System.Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'capture.ps1'),[ref]$tokens,[ref]$errors)
if($errors.Count) { throw ($errors | Out-String) }
foreach($node in $ast.FindAll({param($item) $item -is [System.Management.Automation.Language.FunctionDefinitionAst]},$true)) {
    Invoke-Expression $node.Extent.Text
}
$modules=@(Modules $PID)
$ownPath=(Get-Process -Id $PID).Path
$own=$modules | Where-Object {$_.path -eq $ownPath}
if(!$own) { throw 'Own module not found' }
$handle=[Gt562Native]::OpenProcess(0x43a,$false,$PID)
if($handle -eq [IntPtr]::Zero) { throw 'Own process could not be opened' }
try {
    $bytes=Read-Bytes $handle $own.baseAddress 32
    if($bytes[0] -ne 0x4d -or $bytes[1] -ne 0x5a) { throw 'Read result does not contain DOS header' }
    $buffer=[Text.Encoding]::Unicode.GetBytes('native-interop-test'+[char]0)
    $allocation=[Gt562Native]::VirtualAllocEx($handle,[IntPtr]::Zero,[UIntPtr]::new([uint64]$buffer.Length),0x3000,4)
    if($allocation -eq [IntPtr]::Zero) { throw 'Own allocation failed' }
    try {
        $written=[UIntPtr]::Zero
        if(![Gt562Native]::WriteProcessMemory($handle,$allocation,$buffer,[UIntPtr]::new([uint64]$buffer.Length),[ref]$written)) { throw 'Own write failed' }
        $check=Read-Bytes $handle $allocation $buffer.Length
        if([BitConverter]::ToString($check) -ne [BitConverter]::ToString($buffer)) { throw 'Own readback differs' }
    } finally { [Gt562Native]::VirtualFreeEx($handle,$allocation,[UIntPtr]::Zero,0x8000) | Out-Null }
    $load=[Gt562Native]::GetProcAddress([Gt562Native]::GetModuleHandleW('kernel32.dll'),'LoadLibraryW')
    $owner=[IntPtr]::Zero
    if(![Gt562Native]::GetModuleHandleExW(6,$load,[ref]$owner)) { throw 'Loader owner not found' }
    Write-Output ('Controller native checks passed under PowerShell '+$PSVersionTable.PSVersion+' (read, allocation, write/readback, module and loader identity).')
} finally { [Gt562Native]::CloseHandle($handle) | Out-Null }
