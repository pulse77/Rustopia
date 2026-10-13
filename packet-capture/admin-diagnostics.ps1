# SPDX-License-Identifier: MIT
# One-shot, read-only diagnostic. Invoke elevated using the normal UAC prompt.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$logFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\5.59-admin'
[IO.Directory]::CreateDirectory($logFolder) | Out-Null
$logPath = Join-Path $logFolder ('diagnostics-'+[DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')+'.txt')
Start-Transcript -LiteralPath $logPath | Out-Null
try {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal $identity
    if (!$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Administrator token required.' }
    Write-Output 'Elevated token verified. Read-only diagnostics.'
    & (Join-Path $PSScriptRoot 'capture.ps1') -Action Check
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Gt559Query {
 [StructLayout(LayoutKind.Sequential)] public struct Memory {
  public IntPtr baseAddress, allocationBase;
  public uint allocationProtect, alignment;
  public UIntPtr regionSize;
  public uint state, protect, type, alignment2;
 }
 [DllImport("kernel32.dll",SetLastError=true)] public static extern UIntPtr VirtualQueryEx(IntPtr process,IntPtr address,out Memory info,UIntPtr length);
}
'@
    $expected = '%LOCALAPPDATA%\Growtopia\Growtopia.exe'
    $matching = @(Get-CimInstance Win32_Process -Filter "Name='Growtopia.exe'" | Where-Object { $_.ExecutablePath -eq $expected })
    if ($matching.Count -ne 1) { throw 'Exactly one verified client required.' }
    # Reuse the controller's checked module enumeration and memory-read helpers.
    $source = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'capture.ps1') -Raw
    $tokens = $null; $parseErrors = $null
    $ast = [Management.Automation.Language.Parser]::ParseInput($source,[ref]$tokens,[ref]$parseErrors)
    if ($parseErrors.Count) { throw 'Controller source could not be parsed.' }
    foreach ($name in @('Modules','Read-Bytes')) {
        $definition = $ast.Find({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq $name },$true)
        if (!$definition) { throw ('Missing controller helper: '+$name) }
        . ([ScriptBlock]::Create($definition.Extent.Text))
    }
    $handle = [Gt559Native]::OpenProcess(0x410,$false,$matching[0].ProcessId)
    if ($handle -eq [IntPtr]::Zero) { throw 'Read-only process access denied.' }
    try {
        $modules = @(Modules $matching[0].ProcessId)
        $main = @($modules | Where-Object { $_.path -eq $expected })
        if ($main.Count -ne 1 -or $main[0].baseSize -ne 69275648) { throw 'Module identity mismatch.' }
        $profile = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'build\capture-profile.json') -Raw | ConvertFrom-Json
        foreach ($hook in $profile.hooks) {
            $address = [IntPtr]($main[0].baseAddress.ToInt64()+[Convert]::ToInt64($hook.rva,16))
            $info = New-Object Gt559Query+Memory
            $size = [UIntPtr]::new([uint64][Runtime.InteropServices.Marshal]::SizeOf($info))
            if ([Gt559Query]::VirtualQueryEx($handle,$address,[ref]$info,$size).ToUInt64() -eq 0) { throw 'VirtualQueryEx failed.' }
            $bytes = Read-Bytes $handle $address 32
            $hex = ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
            Write-Output ($hook.name+' address=0x'+$address.ToInt64().ToString('x')+' region=0x'+$info.baseAddress.ToInt64().ToString('x')+' size=0x'+$info.regionSize.ToUInt64().ToString('x')+' state=0x'+$info.state.ToString('x')+' protect=0x'+$info.protect.ToString('x')+' type=0x'+$info.type.ToString('x')+' original_prefix='+($hex -eq $hook.prefix_hex)+' bytes='+$hex)
        }
        $modules | Where-Object { $_.name -eq 'gt559_logger.dll' } | ForEach-Object {
            Write-Output ('Resident observer: '+$_.path+' base=0x'+$_.baseAddress.ToInt64().ToString('x'))
        }
    } finally { [Gt559Native]::CloseHandle($handle) | Out-Null }
    Write-Output 'Diagnostics completed; no process memory was written.'
} catch {
    Write-Output ($_ | Out-String)
    exit 1
} finally { Stop-Transcript | Out-Null }
