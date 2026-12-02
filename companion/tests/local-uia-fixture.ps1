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
function Wait-FixtureState([string]$expected) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 30) {
        if ((Get-FixtureState) -eq $expected) { return $true }
        Start-Sleep -Milliseconds 200
    }
    return $false
}
function Test-Phase([string]$phase, [string]$payload) {
    if (-not (Wait-FixtureState $phase)) { return [pscustomobject]@{Phase=$phase; Value='not tested'; Invoke='not tested'; FocusStable=$null; Detail='window state not reached'} }
    $valueResult = 'not tested'
    $invokeResult = 'not tested'
    $detail = ''
    $foreground = [LocalFixtureWindow]::GetForegroundWindow()
    try {
        $prior = (Get-Value 'fixture-receipt').Current.Value
        if ($prior -notmatch '\A([0-9]+):') { throw 'Invalid receipt.' }
        $nextCount = [int]$Matches[1] + 1
        $expectedReceipt = '{0}:{1}' -f $nextCount,$payload
        $value = Get-Value 'fixture-draft'
        if ((Get-FixtureState) -ne $phase -or [LocalFixtureWindow]::GetForegroundWindow() -ne $foreground) { throw 'Window state changed before test.' }
        if ($value.Current.IsReadOnly) { throw 'Fixture unexpectedly read-only.' }
        $value.SetValue($payload)
        $valueResult = if ((Get-Value 'fixture-draft').Current.Value -ceq $payload) {'pass'} else {'mismatch'}
        if ($valueResult -ne 'pass') { throw 'Value readback mismatch.' }
        $button = Get-FixtureControl 'fixture-record'
        $invoke = [Windows.Automation.InvokePattern]$button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern)
        if ((Get-FixtureState) -ne $phase -or [LocalFixtureWindow]::GetForegroundWindow() -ne $foreground) { throw 'Window state changed before local button test.' }
        $invoke.Invoke()
        $timer = [Diagnostics.Stopwatch]::StartNew()
        do {
            $actual = (Get-Value 'fixture-receipt').Current.Value
            if ($actual -ceq $expectedReceipt) { $invokeResult = 'pass'; break }
            Start-Sleep -Milliseconds 100
        } while ($timer.Elapsed.TotalSeconds -lt 3)
        if ($invokeResult -ne 'pass') { $invokeResult = 'receipt mismatch or timeout' }
    } catch { $detail = $_.Exception.Message }
    $stable = ((Get-FixtureState) -eq $phase -and [LocalFixtureWindow]::GetForegroundWindow() -eq $foreground)
    return [pscustomobject]@{Phase=$phase; Value=$valueResult; Invoke=$invokeResult; FocusStable=$stable; Detail=$detail}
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
    Write-Host '1. Bring the local fixture to the foreground. Do not edit it.'
    $results += Test-Phase 'foreground' 'local-foreground'
    Write-Host '2. Switch to this terminal or another app; leave the fixture unminimized.'
    $results += Test-Phase 'background' 'local-background'
    Write-Host '3. Minimize the fixture manually.'
    $results += Test-Phase 'minimized' 'local-minimized'
    $results | Format-Table -AutoSize | Out-Host
    $results | ConvertTo-Json -Depth 3
    Write-Host 'Local fixture only; no conclusions about third-party application support.'
} finally {
    $child.Refresh()
    if (-not $child.HasExited) { $child.Kill(); [void]$child.WaitForExit(3000) }
    $child.Dispose()
}
