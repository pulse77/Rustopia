param([int]$ProcessId = 25072, [string]$OutputPath = (Join-Path $env:TEMP 'gt559-current.png'))
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class WinRect {
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
 public struct RECT { public int Left, Top, Right, Bottom; }
}
'@
$p = Get-Process -Id $ProcessId
$h = $p.MainWindowHandle
if ($h -eq 0) { throw 'No main window' }
$r = New-Object WinRect+RECT
[WinRect]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.Right - $r.Left
$height = $r.Bottom - $r.Top
$bmp = New-Object System.Drawing.Bitmap $w, $height
$g = [System.Drawing.Graphics]::FromImage($bmp)
try {
    $g.CopyFromScreen($r.Left, $r.Top, 0, 0, $bmp.Size)
    $bmp.Save($OutputPath, [System.Drawing.Imaging.ImageFormat]::Png)
} finally {
    $g.Dispose()
    $bmp.Dispose()
}
Write-Output $OutputPath
