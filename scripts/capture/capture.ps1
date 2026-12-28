# SPDX-License-Identifier: MIT
# Explicit local observer attachment for the exact analyzed Growtopia build.
[CmdletBinding()]
param(
    [ValidateSet('Start','Stop','Check')][string]$Action = 'Check',
    [int]$ClientProcessId = 0,
    [string]$DllPath = ''
)
$workspaceRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$toolRoot = Join-Path $workspaceRoot 'tools\packet-capture'
$ErrorActionPreference = 'Stop'
if (!$DllPath) { $DllPath = Join-Path $toolRoot 'build-filter\gt562_logger.dll' }
if (![Environment]::Is64BitProcess) { throw 'Use 64-bit PowerShell.' }
$expectedExe = Join-Path $env:LOCALAPPDATA 'Growtopia\Growtopia.exe'
$expectedHash = 'A1CFAE9542E76F3DA536EADDD664A693F937C673B6129C74FD46BD75032D66B2'
$clients = @(Get-CimInstance Win32_Process -Filter "Name='Growtopia.exe'" |
    Where-Object { $_.ExecutablePath -eq $expectedExe -and (!$ClientProcessId -or $_.ProcessId -eq $ClientProcessId) })
if ($clients.Count -ne 1) { throw 'Run Administrator PowerShell with exactly one matching 5.63 client open.' }
$client = $clients[0]
if ((Get-FileHash -LiteralPath $expectedExe -Algorithm SHA256).Hash -ne $expectedHash) {
    throw 'Client executable hash differs from the analyzed build.'
}
$DllPath = (Resolve-Path -LiteralPath $DllPath).Path
$profile = Get-Content -LiteralPath (Join-Path (Split-Path -Parent $DllPath) 'capture-profile.json') -Raw | ConvertFrom-Json
$patches = @()
if ($profile.PSObject.Properties.Name -contains 'patches') { $patches = @($profile.patches) }
if ((Get-FileHash -LiteralPath $DllPath -Algorithm SHA256).Hash -ne $profile.dll_sha256) {
    throw 'Logger DLL hash differs from the verified build manifest.'
}
if (!('Gt562Native' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Gt562Native {
 [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
 public struct Module {
  public uint size, moduleId, processId, globalUsage, processUsage;
  public IntPtr baseAddress; public uint baseSize; public IntPtr handle;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=256)] public string name;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)] public string path;
 }
 [DllImport("kernel32.dll",SetLastError=true)] public static extern IntPtr OpenProcess(uint access,bool inherit,uint pid);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool CloseHandle(IntPtr handle);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern IntPtr CreateToolhelp32Snapshot(uint flags,uint pid);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern bool Module32FirstW(IntPtr snapshot,ref Module module);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern bool Module32NextW(IntPtr snapshot,ref Module module);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool ReadProcessMemory(IntPtr process,IntPtr address,byte[] buffer,UIntPtr size,out UIntPtr read);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern IntPtr VirtualAllocEx(IntPtr process,IntPtr address,UIntPtr size,uint type,uint protect);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool VirtualFreeEx(IntPtr process,IntPtr address,UIntPtr size,uint type);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool WriteProcessMemory(IntPtr process,IntPtr address,byte[] buffer,UIntPtr size,out UIntPtr written);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool VirtualProtectEx(IntPtr process,IntPtr address,UIntPtr size,uint protect,out uint oldProtect);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern IntPtr CreateRemoteThread(IntPtr process,IntPtr attributes,UIntPtr stack,IntPtr entry,IntPtr argument,uint flags,out uint threadId);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern uint WaitForSingleObject(IntPtr handle,uint milliseconds);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool GetExitCodeThread(IntPtr thread,out uint result);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr GetModuleHandleW(string name);
 [DllImport("kernel32.dll",CharSet=CharSet.Ansi,SetLastError=true)] public static extern IntPtr GetProcAddress(IntPtr module,string name);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern bool GetModuleHandleExW(uint flags,IntPtr address,out IntPtr module);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode)] public static extern uint GetModuleFileNameW(IntPtr module,StringBuilder buffer,uint size);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern IntPtr LoadLibraryExW(string path,IntPtr file,uint flags);
 [DllImport("kernel32.dll")] public static extern bool FreeLibrary(IntPtr module);
}
'@
}
function Modules([uint32]$PidValue) {
    $snapshot = [Gt562Native]::CreateToolhelp32Snapshot(0x18,$PidValue)
    if ($snapshot.ToInt64() -eq -1) { throw 'Module enumeration denied. Use Administrator PowerShell.' }
    try {
        $module = New-Object Gt562Native+Module
        $module.size = [Runtime.InteropServices.Marshal]::SizeOf($module)
        if (![Gt562Native]::Module32FirstW($snapshot,[ref]$module)) { throw 'Module enumeration failed.' }
        do { $module } while ([Gt562Native]::Module32NextW($snapshot,[ref]$module))
    } finally { [Gt562Native]::CloseHandle($snapshot) | Out-Null }
}
function Read-Bytes([IntPtr]$Handle,[IntPtr]$Address,[int]$Length) {
    $bytes = New-Object byte[] $Length
    $read = [UIntPtr]::Zero
    if (![Gt562Native]::ReadProcessMemory($Handle,$Address,$bytes,[UIntPtr]::new([uint64]$Length),[ref]$read) -or $read.ToUInt64() -ne $Length) {
        throw 'Target memory read denied or incomplete.'
    }
    return ,$bytes
}
function Remote-Call([IntPtr]$Handle,[IntPtr]$Entry,[IntPtr]$Argument) {
    [uint32]$threadId = 0
    $thread = [Gt562Native]::CreateRemoteThread($Handle,[IntPtr]::Zero,[UIntPtr]::Zero,$Entry,$Argument,0,[ref]$threadId)
    if ($thread -eq [IntPtr]::Zero) { throw 'Unable to start observer control call.' }
    try {
        if ([Gt562Native]::WaitForSingleObject($thread,30000) -ne 0) { throw 'Observer control timed out. Do not unload the DLL or free its pending argument; inspect before retrying.' }
        [uint32]$code = 0
        if (![Gt562Native]::GetExitCodeThread($thread,[ref]$code)) { throw 'Observer control result unavailable.' }
        return $code
    } finally { [Gt562Native]::CloseHandle($thread) | Out-Null }
}
$access = if ($Action -eq 'Check') { 0x410 } else { 0x43a }
$process = [Gt562Native]::OpenProcess($access,$false,$client.ProcessId)
if ($process -eq [IntPtr]::Zero) { throw 'Process access denied. Use Administrator PowerShell.' }
try {
    $modules = @(Modules $client.ProcessId)
    $main = @($modules | Where-Object { $_.path -eq $expectedExe })
    if ($main.Count -ne 1 -or $main[0].baseSize -ne 59916288) { throw 'Runtime main-module identity mismatch.' }
    $base = $main[0].baseAddress.ToInt64()
    $resident = @($modules | Where-Object { $_.name -eq 'gt562_logger.dll' })
    if ($resident.Count -gt 1 -or ($resident.Count -eq 1 -and $resident[0].path -ne $DllPath)) { throw 'Different logger DLL is already loaded; do not replace it in a running client.' }
    if ($resident.Count -eq 0) {
        foreach ($hook in $profile.hooks) {
            $bytes = Read-Bytes $process ([IntPtr]($base+[Convert]::ToInt64($hook.rva,16))) 32
            $actual = ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
            if ($actual -ne $hook.prefix_hex) { throw ('Runtime hook fingerprint mismatch: '+$hook.name) }
        }
        foreach ($patch in $patches) {
            $bytes = Read-Bytes $process ([IntPtr]($base+[Convert]::ToInt64($patch.rva,16))) ([int]($patch.context_hex.Length/2))
            $actual = ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
            if ($actual -ne $patch.context_hex) { throw ('Runtime integrity-patch fingerprint mismatch: '+$patch.name) }
        }
    }
    Write-Output ('Verified PID '+$client.ProcessId+'; runtime module base 0x'+$base.ToString('x'))
    if ($Action -eq 'Check') { Write-Output 'Check only: no injection or code modification.'; return }
    if ($Action -eq 'Start' -and $resident.Count -ne 0) { throw 'Logger already resident. Stop it if active; a fresh capture requires a fresh client process.' }
    if ($Action -eq 'Stop' -and $resident.Count -eq 0) { throw 'No logger is loaded in this process.' }
    if ($resident.Count -eq 0) {
        $kernel = [Gt562Native]::GetModuleHandleW('kernel32.dll')
        $load = [Gt562Native]::GetProcAddress($kernel,'LoadLibraryW')
        $owner = [IntPtr]::Zero
        if (![Gt562Native]::GetModuleHandleExW(6,$load,[ref]$owner)) { throw 'Loader address owner could not be verified.' }
        $ownerPath = New-Object Text.StringBuilder 32768
        [Gt562Native]::GetModuleFileNameW($owner,$ownerPath,32768) | Out-Null
        $ownerName = [IO.Path]::GetFileName($ownerPath.ToString())
        $remoteOwner = @($modules | Where-Object { $_.name -eq $ownerName })
        if ($remoteOwner.Count -ne 1) { throw 'Target loader module is ambiguous.' }
        $remoteLoad = [IntPtr]($remoteOwner[0].baseAddress.ToInt64()+$load.ToInt64()-$owner.ToInt64())
        $argument = [Text.Encoding]::Unicode.GetBytes($DllPath+[char]0)
        $allocation = [Gt562Native]::VirtualAllocEx($process,[IntPtr]::Zero,[UIntPtr]::new([uint64]$argument.Length),0x3000,4)
        if ($allocation -eq [IntPtr]::Zero) { throw 'Unable to allocate observer path.' }
        $written = [UIntPtr]::Zero
        if (![Gt562Native]::WriteProcessMemory($process,$allocation,$argument,[UIntPtr]::new([uint64]$argument.Length),[ref]$written) -or $written.ToUInt64() -ne $argument.Length) {
            [Gt562Native]::VirtualFreeEx($process,$allocation,[UIntPtr]::Zero,0x8000) | Out-Null
            throw 'Observer path write failed.'
        }
        # On timeout, leave this small argument allocation intact for the pending call.
        $loadCode = Remote-Call $process $remoteLoad $allocation
        [Gt562Native]::VirtualFreeEx($process,$allocation,[UIntPtr]::Zero,0x8000) | Out-Null
        $resident = @(Modules $client.ProcessId | Where-Object { $_.path -eq $DllPath })
        if ($resident.Count -ne 1) { throw ('DLL did not load; loader returned '+$loadCode+'.') }
    }
    # Map exports locally without executing DllMain; translate RVA to verified target base.
    $localDll = [Gt562Native]::LoadLibraryExW($DllPath,[IntPtr]::Zero,1)
    if ($localDll -eq [IntPtr]::Zero) { throw 'Unable to inspect observer exports.' }
    try {
        $exportName = if ($Action -eq 'Start') { 'Gt562Start' } else { 'Gt562Stop' }
        $export = [Gt562Native]::GetProcAddress($localDll,$exportName)
        if ($export -eq [IntPtr]::Zero) { throw 'Observer control export missing.' }
        $remoteExport = [IntPtr]($resident[0].baseAddress.ToInt64()+$export.ToInt64()-$localDll.ToInt64())
        # Own a short, reversible protection transition from this verified
        # external process. Both MinHook and the patch writer skip their denied
        # redundant in-process protection call on already-RWX pages.
        $transitions = New-Object 'Collections.Generic.List[object]'
        $controlPending = $false
        try {
            foreach ($hook in $profile.hooks) {
                $address = [IntPtr]($base+[Convert]::ToInt64($hook.rva,16))
                [uint32]$oldProtection = 0
                if (![Gt562Native]::VirtualProtectEx($process,$address,[UIntPtr]::new([uint64]5),0x40,[ref]$oldProtection)) {
                    throw ('External protection change failed: '+$hook.name+'; error='+[Runtime.InteropServices.Marshal]::GetLastWin32Error())
                }
                $transitions.Add(@{address=$address;protection=$oldProtection})
            }
            $antiTargets = @()
            if ($profile.PSObject.Properties.Name -contains 'anti_debug_hooks') {
                $antiTargets += @($profile.anti_debug_hooks)
            }
            if ($profile.PSObject.Properties.Name -contains 'anti_debug_restores') {
                $antiTargets += @($profile.anti_debug_restores)
            }
            foreach ($antiHook in $antiTargets) {
                $localModule = [Gt562Native]::GetModuleHandleW([string]$antiHook.module)
                if ($localModule -eq [IntPtr]::Zero) { throw ('Local module missing for anti-debug target: '+$antiHook.module) }
                $localProc = [Gt562Native]::GetProcAddress($localModule,[string]$antiHook.export)
                if ($localProc -eq [IntPtr]::Zero) { throw ('Local export missing for anti-debug target: '+$antiHook.module+'!'+$antiHook.export) }
                $targetModule = @($modules | Where-Object { $_.name -ieq [string]$antiHook.module })
                if ($targetModule.Count -ne 1) { throw ('Target module ambiguous for anti-debug target: '+$antiHook.module) }
                $address = [IntPtr]($targetModule[0].baseAddress.ToInt64()+$localProc.ToInt64()-$localModule.ToInt64())
                [uint32]$oldProtection = 0
                if (![Gt562Native]::VirtualProtectEx($process,$address,[UIntPtr]::new([uint64]5),0x40,[ref]$oldProtection)) {
                    throw ('External protection change failed: anti-debug '+$antiHook.module+'!'+$antiHook.export+'; error='+[Runtime.InteropServices.Marshal]::GetLastWin32Error())
                }
                $transitions.Add(@{address=$address;protection=$oldProtection})
            }
            foreach ($patch in $patches) {
                $address = [IntPtr]($base+[Convert]::ToInt64($patch.rva,16)+[Int64]$patch.write_offset)
                $size = [UInt64]($patch.patched_hex.Length/2)
                [uint32]$oldProtection = 0
                if (![Gt562Native]::VirtualProtectEx($process,$address,[UIntPtr]::new($size),0x40,[ref]$oldProtection)) {
                    throw ('External protection change failed: '+$patch.name+'; error='+[Runtime.InteropServices.Marshal]::GetLastWin32Error())
                }
                $transitions.Add(@{address=$address;protection=$oldProtection})
            }
            $controlPending = $true
            $code = Remote-Call $process $remoteExport ([IntPtr]::Zero)
            $controlPending = $false
        } finally {
            # A timed-out remote call may still write code. Retain the temporary
            # protections in that exceptional state rather than racing its writes.
            if ($controlPending) {
                Write-Warning 'Control call did not finish; temporary page protections retained. Preserve the process for inspection.'
            } else {
                $restoreErrors = @()
                for ($index=$transitions.Count-1; $index -ge 0; $index--) {
                    [uint32]$ignoredProtection = 0
                    $transition = $transitions[$index]
                    if (![Gt562Native]::VirtualProtectEx($process,$transition.address,[UIntPtr]::new([uint64]5),$transition.protection,[ref]$ignoredProtection)) {
                        $restoreErrors += [Runtime.InteropServices.Marshal]::GetLastWin32Error()
                    }
                }
                if ($restoreErrors.Count) { throw ('External protection restoration failed: '+($restoreErrors -join ', ')) }
                Write-Output 'Temporary hook-page protections restored.'
            }
        }
        if ($code -ne 0) { throw ('Observer '+$Action+' returned '+$code+'. Preserve the client and logs; do not unload the DLL.') }
        if ($Action -eq 'Stop') {
            foreach ($hook in $profile.hooks) {
                $bytes = Read-Bytes $process ([IntPtr]($base+[Convert]::ToInt64($hook.rva,16))) 32
                $actual = ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
                if ($actual -ne $hook.prefix_hex) { throw ('Original hook bytes were not restored: '+$hook.name) }
            }
            foreach ($patch in $patches) {
                $bytes = Read-Bytes $process ([IntPtr]($base+[Convert]::ToInt64($patch.rva,16))) ([int]($patch.context_hex.Length/2))
                $actual = ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
                if ($actual -ne $patch.context_hex) { throw ('Original integrity-patch bytes were not restored: '+$patch.name) }
            }
            Write-Output ('Restored '+$profile.hooks.Count+' hook fingerprints and '+$patches.Count+' integrity-patch sites.')
        }
    } finally { [Gt562Native]::FreeLibrary($localDll) | Out-Null }
    Write-Output ('Observer '+$Action+' completed. DLL remains resident until client exit.')
    Write-Output ('Logs: '+(Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\5.59-packets'))
} finally { [Gt562Native]::CloseHandle($process) | Out-Null }
