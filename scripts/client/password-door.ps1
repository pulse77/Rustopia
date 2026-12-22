# Tries a range of numbers on a Password Door through the mod menu's "Send raw packet"
# box of an already running client. It only types into that window, and stops as soon as
# the window loses focus.
param(
    [Parameter(Mandatory)][int]$X,
    [Parameter(Mandatory)][int]$Y,
    [int]$From = 1,
    [int]$To = 200,
    [ValidateRange(200, 60000)][int]$DelayMs = 500,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'

function Get-GuessCommand([int]$Guess) {
    $body = "action|dialog_return`ndialog_name|password_reply`ntilex|$X|`ntiley|$Y|`npassword|$Guess`n"
    $bytes = [byte[]](2, 0, 0, 0) + [Text.Encoding]::ASCII.GetBytes($body) + [byte[]](,0)
    'hex ' + (($bytes | ForEach-Object { $_.ToString('x2') }) -join '')
}

# Keys that turn the text already in the box into the next command. The game takes
# injected keys slowly, so the unchanged start is kept.
function Get-Edit([string]$Old, [string]$New) {
    $same = 0
    while ($same -lt $Old.Length -and $same -lt $New.Length -and $Old[$same] -eq $New[$same]) { $same++ }
    [pscustomobject]@{ Erase = $Old.Length - $same; Type = $New.Substring($same) }
}

if ($DryRun) {
    $box = ''
    $keys = 0
    for ($guess = $From; $guess -le $To; $guess++) {
        $next = Get-GuessCommand $guess
        $edit = Get-Edit $box $next
        $box = $box.Substring(0, $box.Length - $edit.Erase) + $edit.Type
        if ($box -cne $next) { throw "Edit for $guess is wrong." }
        if ($guess -ne $From) { $keys += $edit.Erase + $edit.Type.Length + 1 }
    }
    "All edits correct; $keys keys after the first guess. Last: $box"
    return
}

Add-Type -AssemblyName System.Windows.Forms
Add-Type -Namespace PasswordDoor -Name Native -MemberDefinition @'
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
'@

$game = @(Get-Process growtopia-rs | Where-Object { $_.MainWindowHandle -ne 0 })
if ($game.Count -ne 1) { throw "Expected one open client window, found $($game.Count)." }

function Assert-Focus {
    $owner = [uint32]0
    [void][PasswordDoor.Native]::GetWindowThreadProcessId([PasswordDoor.Native]::GetForegroundWindow(), [ref]$owner)
    if ($owner -ne $game[0].Id) { throw 'The game window is not focused; stopped.' }
}

Write-Host 'Click inside the "Send raw packet" box now. Starting in 8 seconds.'
Start-Sleep -Seconds 8
Assert-Focus
[Windows.Forms.SendKeys]::SendWait('{BACKSPACE 220}')
$box = ''
for ($guess = $From; $guess -le $To; $guess++) {
    Assert-Focus
    $next = Get-GuessCommand $guess
    $edit = Get-Edit $box $next
    if ($edit.Erase) { [Windows.Forms.SendKeys]::SendWait("{BACKSPACE $($edit.Erase)}") }
    [Windows.Forms.SendKeys]::SendWait($edit.Type)
    $box = $next
    # The first command waits, so a wrong text box can be noticed before Enter.
    if ($guess -eq $From) { Start-Sleep -Seconds 4 }
    Assert-Focus
    [Windows.Forms.SendKeys]::SendWait('{ENTER}')
    Write-Host ("{0:HH:mm:ss}  sent {1}" -f (Get-Date), $guess)
    Start-Sleep -Milliseconds $DelayMs
}
