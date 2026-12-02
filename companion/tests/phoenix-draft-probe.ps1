param([Parameter(Mandatory)][string]$ComposerLabel,
      [ValidateSet('background','minimized','foreground')][string]$State = 'background')
# One unsent plain-text draft probe in a user-selected test channel.
$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7) { throw 'Use PowerShell 7 on Windows.' }
if ([Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA') { throw 'Use pwsh -NoProfile -STA -File.' }
if ([string]::IsNullOrWhiteSpace($ComposerLabel)) { throw 'An exact composer label is required.' }
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class DraftProbeWindow {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hwnd, StringBuilder text, int max);
}
'@
function Get-Identity {
    if (-not [DraftProbeWindow]::IsWindow($hwnd)) { throw 'Window closed.' }
    [uint32]$owner = 0
    $thread = [DraftProbeWindow]::GetWindowThreadProcessId($hwnd,[ref]$owner)
    if ($thread -eq 0 -or $owner -eq 0) { throw 'Window identity unavailable.' }
    return "$owner/$thread"
}
function Get-Focus {
    if ((Get-Identity) -cne $identity) { throw 'Bound window changed.' }
    $fg = [DraftProbeWindow]::GetForegroundWindow()
    $phase = if ([DraftProbeWindow]::IsIconic($hwnd)) {'minimized'}
        elseif ($fg -eq $hwnd) {'foreground'} else {'background'}
    return [pscustomobject]@{Phase=$phase; Foreground=$fg}
}
function Same-Focus($a,$b) { return ($null -ne $a -and $null -ne $b -and $a.Phase -eq $b.Phase -and $a.Foreground -eq $b.Foreground) }
function Get-Composer {
    if ((Get-Identity) -cne $identity) { throw 'Bound window changed.' }
    $root = [Windows.Automation.AutomationElement]::FromHandle($hwnd)
    $condition = [Windows.Automation.PropertyCondition]::new(
        [Windows.Automation.AutomationElement]::AutomationIdProperty,'chat-composer')
    $found = $root.FindAll([Windows.Automation.TreeScope]::Descendants,$condition)
    if ($found.Count -ne 1) { throw 'Composer unavailable or ambiguous.' }
    $element = $found[0]
    if ($element.Current.Name -cne $ComposerLabel -or
        $element.Current.ControlType -ne [Windows.Automation.ControlType]::Edit -or
        $element.Current.ProcessId -ne $root.Current.ProcessId -or
        -not $element.Current.IsEnabled) { throw 'Composer guard failed.' }
    return $element
}
function Read-Composer {
    $element = Get-Composer
    $value = [Windows.Automation.ValuePattern]$element.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
    $text = [Windows.Automation.TextPattern]$element.GetCurrentPattern([Windows.Automation.TextPattern]::Pattern)
    $v = $value.Current.Value
    $t = $text.DocumentRange.GetText(-1)
    if ($v -cne $t -or $v -cne $value.Current.Value) { throw 'Value and text readings disagree.' }
    return [pscustomobject]@{Value=$v; Pattern=$value; ReadOnly=$value.Current.IsReadOnly}
}
Write-Host 'Open the empty authorized test composer in Discord within five seconds.'
Start-Sleep -Seconds 5
$hwnd = [DraftProbeWindow]::GetForegroundWindow()
$identity = Get-Identity
$title = [Text.StringBuilder]::new(512)
[void][DraftProbeWindow]::GetWindowText($hwnd,$title,$title.Capacity)
if (-not $title.ToString().EndsWith('Discord',[StringComparison]::Ordinal)) { throw 'Initial window is not the expected Discord window.' }
$element = Get-Composer
$patterns = @($element.GetSupportedPatterns() | ForEach-Object {$_.ProgrammaticName})
Write-Host ('Composer patterns: ' + ($patterns -join ', '))
$initial = Read-Composer
if ($initial.Value -cne '' -or $initial.ReadOnly -or (Get-Focus).Phase -ne 'foreground') { throw 'Start with an empty writable foreground composer.' }
$instruction = switch ($State) {
    'background' {'Switch to another app, leaving Discord unminimized.'}
    'minimized' {'Minimize Discord manually.'}
    'foreground' {'Keep Discord active.'}
}
Write-Host "$instruction Keep that state until the result appears."
$timer = [Diagnostics.Stopwatch]::StartNew()
$stable = [Diagnostics.Stopwatch]::new()
$previous = $null
$ready = $null
while ($timer.Elapsed.TotalSeconds -lt 45) {
    $current = Get-Focus
    if ($current.Phase -eq $State -and $current.Foreground -ne [IntPtr]::Zero) {
        if (-not (Same-Focus $previous $current)) { $stable.Restart() }
        if ($stable.ElapsedMilliseconds -ge 1500) { $ready = $current; break }
    } else { $stable.Reset() }
    $previous = $current
    Start-Sleep -Milliseconds 100
}
if ($null -eq $ready) { throw 'Requested stable state not reached.' }
$sample = Read-Composer
$before = Get-Focus
if ($sample.Value -cne '' -or $sample.ReadOnly -or -not (Same-Focus $ready $before)) { throw 'Composer or focus changed before write; no action.' }
$marker = 'Snowball Lab draft probe ' + [guid]::NewGuid().ToString('N').Substring(0,8)
$call = 'returned'
$detail = ''
try { $sample.Pattern.SetValue($marker) }
catch { $call = 'error'; $detail = $_.Exception.GetType().Name + ': ' + $_.Exception.Message }
$after = Get-Focus
$result = 'unknown'
try {
    $readback = Read-Composer
    $result = if ($readback.Value -ceq $marker) {'exact draft observed'}
        elseif ($readback.Value -ceq '') {'no change'} else {'unexpected draft'}
} catch { $detail += ' Readback: ' + $_.Exception.GetType().Name }
$checked = Get-Focus
[pscustomobject]@{
    Requested=$State; Call=$call; Result=$result
    Before=$before.Phase; AfterCall=$after.Phase; AfterCheck=$checked.Phase
    SameForegroundAfterCall=($before.Foreground -eq $after.Foreground)
    SameForegroundAfterCheck=($before.Foreground -eq $checked.Foreground)
    FocusStable=((Same-Focus $before $after) -and (Same-Focus $before $checked))
    Detail=$detail
} | ConvertTo-Json
Write-Host 'No message was submitted. If the test draft appeared, clear it manually.'
