# SPDX-License-Identifier: MIT
<#
.SYNOPSIS
    Self-elevated process-access and debugger-attach diagnostic.

.DESCRIPTION
    Enables SeDebugPrivilege in an elevated controller process, verifies the
    target executable identity, records exact Win32 errors for the process
    access rights needed by a debugger, and optionally asks the local dbgeng
    bridge to attach/detach. It never terminates the target.
#>
[CmdletBinding()]
param(
    [int]$ProcessId = 0,
    [string]$ProcessName = 'Growtopia.exe',
    [switch]$AllowAnyProcess,
    [switch]$Attach,
    [switch]$KeepAttached,
    [string]$BridgeUrl = 'http://127.0.0.1:8099',
    [string]$ResultPath = '',
    [switch]$ElevatedChild
)
$ErrorActionPreference = 'Stop'

function Test-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    (New-Object Security.Principal.WindowsPrincipal $identity).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator)
}

if (-not (Test-Admin)) {
    if (-not $ResultPath) {
        $logFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\debugger-bridge'
        [IO.Directory]::CreateDirectory($logFolder) | Out-Null
        $ResultPath = Join-Path $logFolder ('attach-check-' + [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ') + '.log')
    }
    $argList = @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $PSCommandPath + '"'),
        '-ProcessId', $ProcessId, '-ProcessName', ('"' + $ProcessName + '"'),
        '-BridgeUrl', ('"' + $BridgeUrl + '"'), '-ResultPath', ('"' + $ResultPath + '"'), '-ElevatedChild'
    )
    if ($AllowAnyProcess) { $argList += '-AllowAnyProcess' }
    if ($Attach) { $argList += '-Attach' }
    if ($KeepAttached) { $argList += '-KeepAttached' }
    $powershell = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
    try {
        $process = Start-Process -FilePath $powershell -ArgumentList $argList -Verb RunAs -PassThru -Wait
        if (Test-Path -LiteralPath $ResultPath) {
            Get-Content -LiteralPath $ResultPath
            Remove-Item -LiteralPath $ResultPath -Force -ErrorAction SilentlyContinue
        }
        exit $process.ExitCode
    } catch {
        Write-Error ('Elevation was not started: ' + $_.Exception.Message)
        exit 1
    }
}

$transcriptStarted = $false
if ($ResultPath) {
    $parent = Split-Path -Parent $ResultPath
    if ($parent) { [IO.Directory]::CreateDirectory($parent) | Out-Null }
    Start-Transcript -LiteralPath $ResultPath -Force | Out-Null
    $transcriptStarted = $true
}

$exitCode = 0
try {
    if (!('GtDebugNative' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class GtDebugNative {
 [StructLayout(LayoutKind.Sequential, Pack=8)]
 public struct Luid { public uint LowPart; public int HighPart; }
 [StructLayout(LayoutKind.Sequential, Pack=8)]
 public struct LuidAndAttributes { public Luid Luid; public uint Attributes; }
 [StructLayout(LayoutKind.Sequential, Pack=8)]
 public struct TokenPrivileges { public uint PrivilegeCount; public LuidAndAttributes Privileges; }

 [DllImport("kernel32.dll", SetLastError=true)] public static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll", SetLastError=true)] public static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
 [DllImport("kernel32.dll", SetLastError=true)] public static extern bool CloseHandle(IntPtr handle);
 [DllImport("advapi32.dll", SetLastError=true)] public static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
 [DllImport("advapi32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
 public static extern bool LookupPrivilegeValueW(string system, string name, out Luid luid);
 [DllImport("advapi32.dll", SetLastError=true)]
 public static extern bool AdjustTokenPrivileges(IntPtr token, bool disableAll, ref TokenPrivileges state, uint length, IntPtr previous, IntPtr returnLength);

 public static string EnableSeDebugPrivilege() {
  IntPtr token;
  if (!OpenProcessToken(GetCurrentProcess(), 0x0028, out token))
   return "OpenProcessToken failed error=" + Marshal.GetLastWin32Error();
  try {
   Luid luid;
   if (!LookupPrivilegeValueW(null, "SeDebugPrivilege", out luid))
    return "LookupPrivilegeValueW failed error=" + Marshal.GetLastWin32Error();
   TokenPrivileges state = new TokenPrivileges();
   state.PrivilegeCount = 1;
   state.Privileges.Luid = luid;
   state.Privileges.Attributes = 2;
   bool adjusted = AdjustTokenPrivileges(token, false, ref state, 0, IntPtr.Zero, IntPtr.Zero);
   int error = Marshal.GetLastWin32Error();
   if (!adjusted) return "AdjustTokenPrivileges failed error=" + error;
   if (error == 1300) return "SeDebugPrivilege not present in token (elevation required) error=1300";
   if (error != 0) return "AdjustTokenPrivileges returned error=" + error;
   return "SeDebugPrivilege enabled";
  } finally { CloseHandle(token); }
 }
}
'@
    }

    Write-Output ("Elevated=" + (Test-Admin))
    $debugPrivilege = [GtDebugNative]::EnableSeDebugPrivilege()
    Write-Output ("SeDebugPrivilege: " + $debugPrivilege)

    $expectedExe = Join-Path $env:LOCALAPPDATA 'Growtopia\Growtopia.exe'
    $expectedHash = 'A1CFAE9542E76F3DA536EADDD664A693F937C673B6129C74FD46BD75032D66B2'
    if ($ProcessId -ne 0) {
        $target = Get-CimInstance Win32_Process -Filter ("ProcessId=" + $ProcessId)
        if (-not $target) { throw "Process $ProcessId not found." }
    } else {
        $all = @(Get-CimInstance Win32_Process -Filter ("Name='" + $ProcessName.Replace("'","''") + "'"))
        if (-not $AllowAnyProcess) {
            $all = @($all | Where-Object { $_.ExecutablePath -eq $expectedExe })
        }
        if ($all.Count -ne 1) {
            throw ("Expected exactly one target process named '" + $ProcessName + "'" +
                $(if ($AllowAnyProcess) { '' } else { " at $expectedExe" }) +
                "; found " + $all.Count + ". Start the client first or pass -ProcessId/-AllowAnyProcess.")
        }
        $target = $all[0]
    }
    if (-not $AllowAnyProcess -and $target.ExecutablePath -ne $expectedExe) {
        throw 'Target executable path does not match the installed 5.63 client.'
    }
    if (-not $AllowAnyProcess) {
        $actualHash = (Get-FileHash -LiteralPath $expectedExe -Algorithm SHA256).Hash
        if ($actualHash -ne $expectedHash) { throw 'Installed Growtopia.exe hash does not match the analyzed 5.63 build.' }
    }
    Write-Output ("Target: PID " + $target.ProcessId + " " + $target.Name + " " + $target.ExecutablePath)

    $rights = [ordered]@{
        query_limited_information = 0x1000
        query_information = 0x0400
        vm_read = 0x0010
        vm_write_operation = 0x0028
        create_thread = 0x0002
        suspend_resume = 0x0800
        terminate = 0x0001
        all_access = 0x1FFFFF
    }
    $accessResults = [ordered]@{}
    foreach ($entry in $rights.GetEnumerator()) {
        $handle = [GtDebugNative]::OpenProcess([uint32]$entry.Value, $false, [uint32]$target.ProcessId)
        if ($handle -eq [IntPtr]::Zero) {
            $error = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
            $accessResults[$entry.Key] = "denied error=$error"
            Write-Output ("OpenProcess " + $entry.Key + " (0x" + ([uint32]$entry.Value).ToString('x') + ") = DENIED error=$error")
        } else {
            $accessResults[$entry.Key] = "granted"
            Write-Output ("OpenProcess " + $entry.Key + " (0x" + ([uint32]$entry.Value).ToString('x') + ") = granted")
            [GtDebugNative]::CloseHandle($handle) | Out-Null
        }
    }

    $logFolder = Join-Path $env:LOCALAPPDATA 'GrowtopiaRewrite\analysis\debugger-bridge'
    [IO.Directory]::CreateDirectory($logFolder) | Out-Null
    $report = [ordered]@{
        timestamp_utc = [DateTime]::UtcNow.ToString('o')
        elevated = Test-Admin
        debug_privilege = $debugPrivilege
        process_id = [int]$target.ProcessId
        process_name = [string]$target.Name
        executable_path = [string]$target.ExecutablePath
        access = $accessResults
        attach = $null
        bridge_status = $null
    }

    $attachFailed = $false
    if ($Attach) {
        try {
            $bridgeStatusBefore = Invoke-RestMethod -Uri ($BridgeUrl.TrimEnd('/') + '/debugger/status') -TimeoutSec 5
            $report.bridge_status = $bridgeStatusBefore
            Write-Output ("Bridge status before attach: " + ($bridgeStatusBefore | ConvertTo-Json -Compress -Depth 4))
            $body = @{ target = [string]$target.ProcessId } | ConvertTo-Json -Compress
            $attachResult = Invoke-RestMethod -Uri ($BridgeUrl.TrimEnd('/') + '/debugger/attach') -Method Post -ContentType 'application/json' -Body $body -TimeoutSec 60
            $report.attach = $attachResult
            Write-Output ("Attach result: " + ($attachResult | ConvertTo-Json -Compress -Depth 6))
            if (-not $KeepAttached) {
                $detachResult = Invoke-RestMethod -Uri ($BridgeUrl.TrimEnd('/') + '/debugger/detach') -Method Post -TimeoutSec 30
                $report.detach = $detachResult
                Write-Output ("Detach result: " + ($detachResult | ConvertTo-Json -Compress -Depth 4))
            }
        } catch {
            $attachFailed = $true
            $report.attach_error = $_.Exception.Message
            Write-Output ("Attach/request failed: " + $_.Exception.Message)
            if ($_.ErrorDetails -and $_.ErrorDetails.Message) { Write-Output $_.ErrorDetails.Message }
        }
    }

    $stamp = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ')
    $reportPath = Join-Path $logFolder ("attach-check-$stamp.json")
    $report | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $reportPath -Encoding UTF8
    Write-Output ("Report: " + $reportPath)
    if ($attachFailed) { $exitCode = 1 }
} catch {
    Write-Output ($_ | Out-String)
    $exitCode = 1
} finally {
    if ($transcriptStarted) {
        try { Stop-Transcript | Out-Null } catch { }
    }
}
exit $exitCode