param([switch]$Fixture, [string]$Token)
# Isolated local accessibility test. No external window selection or input injection.
$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7) { throw 'Use PowerShell 7 on Windows.' }
if ([Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA') { throw 'Use pwsh -NoProfile -STA -File.' }
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase, UIAutomationClient, UIAutomationTypes
if ($Fixture) {
    if ($Token -notmatch '\A[0-9a-f]{32}\z') { throw 'Invalid fixture token.' }
    $window = [Windows.Window]::new()
    $window.Title = "Snowball local accessibility fixture $Token"
    $window.Width = 430
    $window.Height = 240
    $window.WindowStartupLocation = 'CenterScreen'
    $panel = [Windows.Controls.StackPanel]::new()
    $panel.Margin = [Windows.Thickness]::new(16)
    $info = [Windows.Controls.TextBlock]::new()
    $info.Text = 'Local fixture only. Do not edit the fields during the test.'
    $info.TextWrapping = 'Wrap'
    $draft = [Windows.Controls.TextBox]::new()
    $draft.Text = 'initial'
    $draft.Margin = [Windows.Thickness]::new(0,12,0,8)
    [Windows.Automation.AutomationProperties]::SetAutomationId($draft,'fixture-draft')
    $button = [Windows.Controls.Button]::new()
    $button.Content = 'Record local value'
    [Windows.Automation.AutomationProperties]::SetAutomationId($button,'fixture-record')
    $receipt = [Windows.Controls.TextBox]::new()
    $receipt.IsReadOnly = $true
    $receipt.Text = '0:initial'
    $receipt.Margin = [Windows.Thickness]::new(0,8,0,0)
    [Windows.Automation.AutomationProperties]::SetAutomationId($receipt,'fixture-receipt')
    $state = @{ Count = 0 }
    $button.Add_Click({
        $state.Count++
        $receipt.Text = '{0}:{1}' -f $state.Count,$draft.Text
    }.GetNewClosure())
    foreach ($control in @($info,$draft,$button,$receipt)) { [void]$panel.Children.Add($control) }
    $window.Content = $panel
    [void]$window.ShowDialog()
    return
}
if ($Token) { throw 'The driver generates its own fixture token.' }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LocalFixtureWindow {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
}
'@
$nonce = [guid]::NewGuid().ToString('N')
$title = "Snowball local accessibility fixture $nonce"
$child = Start-Process -FilePath (Join-Path $PSHOME 'pwsh.exe') -ArgumentList @(
    '-NoProfile','-STA','-File',('"{0}"' -f $PSCommandPath),'-Fixture','-Token',$nonce
) -PassThru
function Assert-Fixture {
    $child.Refresh()
    if ($child.HasExited -or -not [LocalFixtureWindow]::IsWindow($hwnd)) { throw 'Fixture closed.' }
    [uint32]$owner = 0
    [void][LocalFixtureWindow]::GetWindowThreadProcessId($hwnd,[ref]$owner)
    if ($owner -ne $child.Id -or $child.MainWindowHandle -ne $hwnd -or $child.MainWindowTitle -cne $title) {
        throw 'Fixture window identity changed.'
    }
}
function Get-FixtureState {
    Assert-Fixture
    if ([LocalFixtureWindow]::IsIconic($hwnd)) { return 'minimized' }
    if ([LocalFixtureWindow]::GetForegroundWindow() -eq $hwnd) { return 'foreground' }
    return 'background'
}
function Get-FixtureControl([string]$id) {
    Assert-Fixture
    if ($id -cnotin @('fixture-draft','fixture-record','fixture-receipt')) { throw 'Unknown fixture control.' }
    $root = [Windows.Automation.AutomationElement]::FromHandle($hwnd)
    if ($root.Current.ProcessId -ne $child.Id) { throw 'Wrong fixture provider.' }
    $condition = [Windows.Automation.PropertyCondition]::new(
        [Windows.Automation.AutomationElement]::AutomationIdProperty,$id)
    $found = $root.FindAll([Windows.Automation.TreeScope]::Descendants,$condition)
    if ($found.Count -ne 1 -or $found[0].Current.ProcessId -ne $child.Id) { throw 'Fixture control unavailable or ambiguous.' }
    return $found[0]
}
function Get-Value([string]$id) {
    $control = Get-FixtureControl $id
    return [Windows.Automation.ValuePattern]$control.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
}
# Record only state and whether the same foreground HWND is still active.
# Never log the title or contents of any other application.
function Get-FocusSample {
    Assert-Fixture
    $foreground = [LocalFixtureWindow]::GetForegroundWindow()
    $phase = if ([LocalFixtureWindow]::IsIconic($hwnd)) {'minimized'}
        elseif ($foreground -eq $hwnd) {'foreground'} else {'background'}
    return [pscustomobject]@{Phase=$phase; Foreground=$foreground}
}
function Same-Focus($a,$b) {
    return ($null -ne $a -and $null -ne $b -and $a.Phase -eq $b.Phase -and $a.Foreground -eq $b.Foreground)
}
function Wait-FixtureState([string]$expected) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $stable = [Diagnostics.Stopwatch]::new()
    $previous = $null
    while ($timer.Elapsed.TotalSeconds -lt 45) {
        $current = Get-FocusSample
        if ($current.Phase -eq $expected -and $current.Foreground -ne [IntPtr]::Zero) {
            if (-not (Same-Focus $previous $current)) { $stable.Restart() }
            if ($stable.ElapsedMilliseconds -ge 1500) { return $current }
        } else { $stable.Reset() }
        $previous = $current
        Start-Sleep -Milliseconds 100
    }
    return $null
}
function Test-Operation([string]$phase, [ValidateSet('SetValue','Invoke')][string]$operation) {
    $result = 'not tested'
    $detail = ''
    $before = $null
    $after = $null
    $verified = $null
    $called = $false
    $initial = Wait-FixtureState $phase
    if ($null -eq $initial) {
        return [pscustomobject]@{Phase=$phase; Operation=$operation; Result=$result; Before=$null; AfterCall=$null; AfterCheck=$null; FocusStable=$null; Detail='stable window state not reached'}
    }
    try {
        # Independently acquire the fixture control and expected outcome.
        # Invoke uses the current local value, never assumes SetValue succeeded.
        if ($operation -eq 'SetValue') {
            $value = Get-Value 'fixture-draft'
            if ($value.Current.IsReadOnly) { throw 'Fixture unexpectedly read-only.' }
            $payload = "local-$phase"
        } else {
            $prior = (Get-Value 'fixture-receipt').Current.Value
            if ($prior -notmatch '\A([0-9]+):') { throw 'Invalid receipt.' }
            $nextCount = [int]$Matches[1] + 1
            $currentValue = (Get-Value 'fixture-draft').Current.Value
            $expectedReceipt = '{0}:{1}' -f $nextCount,$currentValue
            $button = Get-FixtureControl 'fixture-record'
            $invoke = [Windows.Automation.InvokePattern]$button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern)
        }
        $before = Get-FocusSample
        if (-not (Same-Focus $initial $before)) { throw 'Window state changed during preparation; no action.' }
        $called = $true
        try {
            if ($operation -eq 'SetValue') { $value.SetValue($payload) }
            else { $invoke.Invoke() }
        } finally {
            # Take this sample even if the UIA provider throws.
            $after = Get-FocusSample
        }
        if ($operation -eq 'SetValue') {
            $result = if ((Get-Value 'fixture-draft').Current.Value -ceq $payload) {'pass'} else {'mismatch'}
        } else {
            $timer = [Diagnostics.Stopwatch]::StartNew()
            do {
                $actual = (Get-Value 'fixture-receipt').Current.Value
                if ($actual -ceq $expectedReceipt) { $result = 'pass'; break }
                Start-Sleep -Milliseconds 100
            } while ($timer.Elapsed.TotalSeconds -lt 3)
            if ($result -ne 'pass') { $result = 'receipt mismatch or timeout' }
        }
    } catch {
        $detail = $_.Exception.Message
        if ($called -and $result -eq 'not tested') { $result = 'error or unknown' }
    }
    $verified = Get-FocusSample
    $stable = if ($called -and $null -ne $after) {
        (Same-Focus $before $after) -and (Same-Focus $before $verified)
    } else { $null }
    return [pscustomobject]@{
        Phase=$phase; Operation=$operation; Result=$result
        Before=$before.Phase; AfterCall=$after.Phase; AfterCheck=$verified.Phase
        SameForegroundAfterCall=if ($called -and $null -ne $after) {$before.Foreground -eq $after.Foreground} else {$null}
        SameForegroundAfterCheck=if ($called) {$before.Foreground -eq $verified.Foreground} else {$null}
        FocusStable=$stable; Detail=$detail
    }
}

try {
    $startup = [Diagnostics.Stopwatch]::StartNew()
    do {
        $child.Refresh()
        if ($child.HasExited) { throw 'Fixture process exited during startup.' }
        $hwnd = $child.MainWindowHandle
        if ($hwnd -ne [IntPtr]::Zero -and $child.MainWindowTitle -ceq $title) { break }
        Start-Sleep -Milliseconds 200
    } while ($startup.Elapsed.TotalSeconds -lt 15)
    Assert-Fixture
    $results = @()
    foreach ($phase in @('foreground','background','minimized')) {
        $instruction = switch ($phase) {
            'foreground' { 'Activate the local fixture.' }
            'background' { 'Switch to another app; leave the fixture unminimized.' }
            'minimized' { 'Minimize the local fixture using its title bar or taskbar.' }
        }
        Write-Host "${phase}: $instruction Keep the state unchanged until both results appear."
        foreach ($operation in @('SetValue','Invoke')) {
            Write-Host "  $operation : waiting for stable $phase state..."
            $row = Test-Operation $phase $operation
            $results += $row
            Write-Host "  $operation : $($row.Result); before=$($row.Before); after=$($row.AfterCall); focus stable=$($row.FocusStable)"
            if ($row.Detail) { Write-Host "  Detail: $($row.Detail)" }
            if ($row.FocusStable -eq $false) { Write-Host "  Restore $phase state manually for the next operation." }
        }
    }
    $results | Format-Table -AutoSize | Out-Host
    $results | ConvertTo-Json -Depth 3
    Write-Host 'Local fixture only; no conclusions about third-party application support.'
} finally {
    $child.Refresh()
    if (-not $child.HasExited) { $child.Kill(); [void]$child.WaitForExit(3000) }
    $child.Dispose()
}
