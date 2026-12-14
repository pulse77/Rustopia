# SPDX-License-Identifier: MIT
# One-shot, read-only diagnostic. Invoke elevated using the normal UAC prompt.
[CmdletBinding()]
param([string]$DllPath = '',[switch]$ProbeProtection)
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$toolRoot = Join-Path $workspaceRoot 'tools\packet-capture'
$ErrorActionPreference = 'Stop'
if (!$DllPath) { $DllPath = Join-Path $toolRoot 'build-diagnostic\gt562_logger.dll' }
$logFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\5.59-admin'
[IO.Directory]::CreateDirectory($logFolder) | Out-Null
$logPath = Join-Path $logFolder ('diagnostics-'+[DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')+'.txt')
Start-Transcript -LiteralPath $logPath | Out-Null
try {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal $identity
    if (!$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Administrator token required.' }
    Write-Output ('Elevated token verified. Protection probe='+$ProbeProtection.IsPresent)
    & (Join-Path $PSScriptRoot 'capture.ps1') -Action Check -DllPath $DllPath
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Gt562Query {
 [StructLayout(LayoutKind.Sequential)] public struct Memory {
  public IntPtr baseAddress, allocationBase;
  public uint allocationProtect, alignment;
  public UIntPtr regionSize;
  public uint state, protect, type, alignment2;
 }
 [DllImport("kernel32.dll",SetLastError=true)] public static extern UIntPtr VirtualQueryEx(IntPtr process,IntPtr address,out Memory info,UIntPtr length);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool GetProcessMitigationPolicy(IntPtr process,int policy,out uint flags,UIntPtr length);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool VirtualProtectEx(IntPtr process,IntPtr address,UIntPtr size,uint protect,out uint oldProtect);
}
'@
    $expected = Join-Path $env:LOCALAPPDATA 'Growtopia\Growtopia.exe'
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
    $access = if ($ProbeProtection) { 0x418 } else { 0x410 }
    $handle = [Gt562Native]::OpenProcess($access,$false,$matching[0].ProcessId)
    if ($handle -eq [IntPtr]::Zero) { throw 'Read-only process access denied.' }
    try {
        $modules = @(Modules $matching[0].ProcessId)
        $main = @($modules | Where-Object { $_.path -eq $expected })
        if ($main.Count -ne 1 -or $main[0].baseSize -ne 72552448) { throw 'Module identity mismatch.' }
        [uint32]$policyFlags = 0
        if ([Gt562Query]::GetProcessMitigationPolicy($handle,2,[ref]$policyFlags,[UIntPtr]::new([uint64]4))) {
            Write-Output ('Dynamic code policy flags=0x'+$policyFlags.ToString('x')+' ProhibitDynamicCode='+(($policyFlags -band 1) -ne 0)+' AllowThreadOptOut='+(($policyFlags -band 2) -ne 0)+' AllowRemoteDowngrade='+(($policyFlags -band 4) -ne 0))
        } else { Write-Output ('Dynamic code policy unavailable; error='+[Runtime.InteropServices.Marshal]::GetLastWin32Error()) }
        $profile = Get-Content -LiteralPath (Join-Path (Split-Path -Parent $DllPath) 'capture-profile.json') -Raw | ConvertFrom-Json
        foreach ($hook in $profile.hooks) {
            $address = [IntPtr]($main[0].baseAddress.ToInt64()+[Convert]::ToInt64($hook.rva,16))
            $info = New-Object Gt562Query+Memory
            $size = [UIntPtr]::new([uint64][Runtime.InteropServices.Marshal]::SizeOf($info))
            if ([Gt562Query]::VirtualQueryEx($handle,$address,[ref]$info,$size).ToUInt64() -eq 0) { throw 'VirtualQueryEx failed.' }
            $bytes = Read-Bytes $handle $address 32
            $hex = ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
            Write-Output ($hook.name+' address=0x'+$address.ToInt64().ToString('x')+' region=0x'+$info.baseAddress.ToInt64().ToString('x')+' size=0x'+$info.regionSize.ToUInt64().ToString('x')+' state=0x'+$info.state.ToString('x')+' protect=0x'+$info.protect.ToString('x')+' allocation_protect=0x'+$info.allocationProtect.ToString('x')+' allocation_base=0x'+$info.allocationBase.ToInt64().ToString('x')+' type=0x'+$info.type.ToString('x')+' original_prefix='+($hex -eq $hook.prefix_hex)+' bytes='+$hex)
            if ($ProbeProtection -and $hook.name -eq 'enet_peer_send') {
                if ($hex -ne $hook.prefix_hex) { throw 'Protection probe requires original instruction fingerprint.' }
                foreach ($requested in @([uint32]0x40,[uint32]0x80)) {
                    [uint32]$old = 0
                    $ok = [Gt562Query]::VirtualProtectEx($handle,$address,[UIntPtr]::new([uint64]5),$requested,[ref]$old)
                    $lastError = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
                    if ($ok) {
                        [uint32]$ignored = 0
                        if (![Gt562Query]::VirtualProtectEx($handle,$address,[UIntPtr]::new([uint64]5),$old,[ref]$ignored)) { throw ('Protection restoration failed; error='+[Runtime.InteropServices.Marshal]::GetLastWin32Error()) }
                        Write-Output ('VirtualProtectEx requested=0x'+$requested.ToString('x')+' success=True restored=0x'+$old.ToString('x'))
                    } else { Write-Output ('VirtualProtectEx requested=0x'+$requested.ToString('x')+' success=False error='+$lastError) }
                }
                $after = Read-Bytes $handle $address 32
                if (([BitConverter]::ToString($after)).Replace('-','').ToLowerInvariant() -ne $hex) { throw 'Instruction bytes changed during probe.' }
                Write-Output 'Protection probe finished; instruction bytes unchanged.'
            }
        }
        $modules | Where-Object { $_.name -eq 'gt562_logger.dll' } | ForEach-Object {
            Write-Output ('Resident observer: '+$_.path+' base=0x'+$_.baseAddress.ToInt64().ToString('x'))
        }
    } finally { [Gt562Native]::CloseHandle($handle) | Out-Null }
    Write-Output 'Diagnostics completed; no instruction or payload bytes were written.'
} catch {
    Write-Output ($_ | Out-String)
    exit 1
} finally { Stop-Transcript | Out-Null }
