[CmdletBinding()]
param(
    [ValidateSet('WindowOnly','Focused','Targeted')][string]$Mode = 'WindowOnly',
    [ValidateSet('Identity','Value','Text')][string]$ReadLevel = 'Identity',
    [ValidateRange(10,120)][int]$Seconds = 60,
    [ValidateRange(1000,5000)][int]$IntervalMs = 1000,
    [string]$ComposerLabel,
    [switch]$SelfTest
)
# Standalone, foreground-only, read-only accessibility crash diagnostic.
# No Companion session, plugin connection, clipboard, keyboard or control writes.
$ErrorActionPreference = 'Stop'
$script:seq = 0L
$script:sample = 0
$script:clock = [Diagnostics.Stopwatch]::StartNew()
$script:bound = $false
$script:tracePath = $null

function Write-Trace([string]$Kind,[string]$Operation,[string]$Status,[long]$DurationMs = -1,[string]$ErrorType = '') {
    $record = [ordered]@{
        schema = 1; sequence = (++$script:seq); utc = [DateTimeOffset]::UtcNow.ToString('o')
        elapsed_ms = $script:clock.ElapsedMilliseconds; sample = $script:sample
        mode = $Mode; level = $ReadLevel; kind = $Kind; operation = $Operation
        status = $Status
    }
    if ($DurationMs -ge 0) { $record.duration_ms = $DurationMs }
    if ($ErrorType) { $record.error_type = $ErrorType }
    # Close the file after each entry, including the entry before an external call.
    # This is not a guarantee of persistence through an OS/power failure.
    [IO.File]::AppendAllText($script:tracePath, (($record | ConvertTo-Json -Compress) + [Environment]::NewLine), [Text.UTF8Encoding]::new($false))
}
function Assert-BoundWindow {
    if (-not [PhoenixReadTraceWindow]::IsWindow($script:hwnd)) { throw 'Bound window closed.' }
    [uint32]$owner = 0
    $tid = [PhoenixReadTraceWindow]::GetWindowThreadProcessId($script:hwnd,[ref]$owner)
    if ($owner -ne $script:owner -or $tid -ne $script:tid) { throw 'Bound window identity changed.' }
    if ([PhoenixReadTraceWindow]::IsIconic($script:hwnd) -or
        [PhoenixReadTraceWindow]::GetForegroundWindow() -ne $script:hwnd) { throw 'Foreground changed; stop sampling.' }
}
function Invoke-Read([string]$Operation,[scriptblock]$Body) {
    if ($script:bound) { Assert-BoundWindow }
    Write-Trace 'call' $Operation 'begin'
    $watch = [Diagnostics.Stopwatch]::StartNew()
    try { $value = & $Body }
    catch {
        Write-Trace 'call' $Operation 'error' $watch.ElapsedMilliseconds $_.Exception.GetType().Name
        throw
    }
    Write-Trace 'call' $Operation 'end' $watch.ElapsedMilliseconds
    if ($script:bound) { Assert-BoundWindow }
    # Box the result so collections are not enumerated by the return pipeline.
    return [pscustomobject]@{Value=$value}
}
if ($SelfTest) {
    $script:tracePath = Join-Path ([IO.Path]::GetTempPath()) ("phoenix-read-trace-test-" + [guid]::NewGuid().ToString('N') + ".jsonl")
    try {
        $script:sample = 1
        $result = Invoke-Read 'fixture.success' { 'private fixture value' }
        if ($result.Value -cne 'private fixture value') { throw 'Result transport failed.' }
        $caught = $false
        try { $null = Invoke-Read 'fixture.failure' { throw 'private fixture error' } }
        catch { $caught = $true }
        if (-not $caught) { throw 'Error did not propagate.' }
        $raw = Get-Content -LiteralPath $script:tracePath -Raw
        $entries = @(Get-Content -LiteralPath $script:tracePath | ForEach-Object { ConvertFrom-Json $_ })
        if ($entries.Count -ne 4 -or ($entries.status -join ',') -cne 'begin,end,begin,error' -or
            ($entries.sequence -join ',') -cne '1,2,3,4' -or
            $entries[1].duration_ms -lt 0 -or -not $entries[3].error_type -or $raw.Contains('private fixture')) {
            throw 'Trace contract failed.'
        }
        Write-Host 'Read trace self-test passed (no UIA).'
    } finally { Remove-Item -LiteralPath $script:tracePath -ErrorAction SilentlyContinue }
    return
}
if (-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7) { throw 'Use PowerShell 7 on Windows.' }
if ($Mode -ne 'WindowOnly' -and [string]::IsNullOrWhiteSpace($ComposerLabel)) { throw 'Exact composer label required for UIA modes.' }
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class PhoenixReadTraceWindow {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hwnd, StringBuilder text, int max);
}
'@
if ($Mode -ne 'WindowOnly') { Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes }
$dir = Join-Path $env:LOCALAPPDATA 'SnowballLab\Companion\diagnostics'
[void][IO.Directory]::CreateDirectory($dir)
$script:tracePath = Join-Path $dir ("phoenix-read-" + $Mode + "-" + [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss') + "-" + [guid]::NewGuid().ToString('N').Substring(0,8) + ".jsonl")
Write-Host "Trace: $script:tracePath"
Write-Host "Mode: $Mode / $ReadLevel; apartment: $([Threading.Thread]::CurrentThread.GetApartmentState()); max $Seconds seconds."
Write-Host 'Stop Companion and other external UIA probes first. In five seconds, keep the same Discord window foreground. For UIA modes, focus the empty configured composer.'
Start-Sleep -Seconds 5
$script:hwnd = [PhoenixReadTraceWindow]::GetForegroundWindow()
[uint32]$script:owner = 0
$script:tid = [PhoenixReadTraceWindow]::GetWindowThreadProcessId($script:hwnd,[ref]$script:owner)
$title = [Text.StringBuilder]::new(512)
[void][PhoenixReadTraceWindow]::GetWindowText($script:hwnd,$title,$title.Capacity)
if ($script:owner -eq 0 -or $script:tid -eq 0 -or -not $title.ToString().EndsWith('Discord',[StringComparison]::Ordinal)) { throw 'Initial Discord window unavailable.' }
$script:bound = $true
$condition = $null
if ($Mode -eq 'Targeted') {
    $condition = [Windows.Automation.PropertyCondition]::new(
        [Windows.Automation.AutomationElement]::AutomationIdProperty,'chat-composer')
}
Write-Trace 'run' 'diagnostic' 'begin'
Write-Trace 'run' ('apartment.' + [Threading.Thread]::CurrentThread.GetApartmentState()) 'observed'
$run = [Diagnostics.Stopwatch]::StartNew()
$completed = 0
$failure = $false
try {
    while ($run.Elapsed.TotalSeconds -lt $Seconds) {
        $script:sample++
        Assert-BoundWindow
        if ($Mode -eq 'WindowOnly') {
            # No UI Automation assembly or provider calls in this control mode.
            Write-Trace 'sample' 'window.identity' 'ok'
        } else {
            if ($Mode -eq 'Focused') {
                $element = (Invoke-Read 'FocusedElement' { [Windows.Automation.AutomationElement]::FocusedElement }).Value
            } else {
                $root = (Invoke-Read 'FromHandle' { [Windows.Automation.AutomationElement]::FromHandle($script:hwnd) }).Value
                $found = (Invoke-Read 'FindAll.AutomationId' { ,($root.FindAll([Windows.Automation.TreeScope]::Descendants,$condition)) }).Value
                if ($null -eq $found -or $found.Count -ne 1) { throw 'Composer unavailable or ambiguous.' }
                $element = (Invoke-Read 'Collection.Item' { $found[0] }).Value
            }
            if ($null -eq $element) { throw 'Element unavailable.' }
            # Read separately so a fault is attributable to a specific property.
            $processId = (Invoke-Read 'Current.ProcessId' { $element.Current.ProcessId }).Value
            if ($processId -ne $script:owner) { throw 'Focused element belongs to another process.' }
            $id = (Invoke-Read 'Current.AutomationId' { $element.Current.AutomationId }).Value
            if ($id -cne 'chat-composer') { throw 'Focused element is not the composer.' }
            $label = (Invoke-Read 'Current.Name' { $element.Current.Name }).Value
            if ($label -cne $ComposerLabel) { throw 'Composer label changed.' }
            $type = (Invoke-Read 'Current.ControlType' { $element.Current.ControlType }).Value
            if ($type -ne [Windows.Automation.ControlType]::Edit) { throw 'Composer control type changed.' }
            $focused = (Invoke-Read 'Current.HasKeyboardFocus' { $element.Current.HasKeyboardFocus }).Value
            if (-not $focused) { throw 'Composer focus lost; stop sampling.' }
            if ($ReadLevel -ne 'Identity') {
                $vp = (Invoke-Read 'GetCurrentPattern.Value' { $element.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern) }).Value
                $v = (Invoke-Read 'Value.CurrentValue' { $vp.Current.Value }).Value
                if ($v -cne '') { throw 'Composer not empty; stop sampling.' }
                if ($ReadLevel -eq 'Text') {
                    $tp = (Invoke-Read 'GetCurrentPattern.Text' { $element.GetCurrentPattern([Windows.Automation.TextPattern]::Pattern) }).Value
                    $range = (Invoke-Read 'Text.DocumentRange' { $tp.DocumentRange }).Value
                    $doc = (Invoke-Read 'Text.GetText' { $range.GetText(-1) }).Value
                    $v2 = (Invoke-Read 'Value.CurrentValue.Recheck' { $vp.Current.Value }).Value
                    if ($doc -cne $v -or $v2 -cne $v) { throw 'Text patterns disagree; stop sampling.' }
                }
            }
            Write-Trace 'sample' 'composer.read' 'ok'
        }
        $completed++
        if ($run.Elapsed.TotalSeconds -ge $Seconds) { break }
        Start-Sleep -Milliseconds $IntervalMs
    }
} catch {
    $failure = $true
    Write-Trace 'run' 'diagnostic' 'error' -1 $_.Exception.GetType().Name
    # Guard failures or provider errors terminate this run. No retry.
    Write-Warning 'Diagnostic stopped on a guard or provider failure. See the trace; no exception messages or draft text recorded.'
} finally {
    $script:bound = $false
    Write-Trace 'run' 'diagnostic' $(if ($failure) {'stopped'} else {'completed'})
    Write-Host "Completed samples: $completed; Trace: $script:tracePath"
}
if ($failure) { exit 1 }
