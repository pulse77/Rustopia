param([Parameter(Mandatory)][int]$ClientPid)
$process=Get-Process -Id $ClientPid
if($process.Path -ne (Resolve-Path "$PSScriptRoot/../../gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe").Path){throw 'Expected patched reference'}
Add-Type -AssemblyName System.Drawing
Add-Type 'using System;using System.Runtime.InteropServices;public class CaptureGT{[DllImport("user32.dll")]public static extern bool PrintWindow(IntPtr h, IntPtr dc,uint flags);}'
$w=$process.MainWindowHandle
$b=[Drawing.Bitmap]::new(1024,768)
$g=[Drawing.Graphics]::FromImage($b)
foreach($i in 1..140){$dc=$g.GetHdc();$ok=[CaptureGT]::PrintWindow($w,$dc,3);$g.ReleaseHdc($dc);if($b.GetPixel(512,200).B -gt 0){$b.Save("$PSScriptRoot/sample$i.png")};Start-Sleep -Milliseconds 30}
$g.Dispose()
$b.Dispose()
