[CmdletBinding()]
param([switch]$Fixture,[string]$Token,[ValidateRange(10,60)][int]$Seconds=20,[switch]$SelfTest,[switch]$NativeTest)
# Local WPF provider only. Never binds another application's window.
$ErrorActionPreference='Stop'
function Classify-Sample([int]$Before,[int]$After,[string]$First,[string]$Second) {
    if ($Before -ne $After) { return 'transition' }
    if ($First -cne $Second -or $First -cne "generation-$Before") { return 'inconsistent' }
    return 'stable'
}
if ($SelfTest) {
    if ((Classify-Sample 4 4 'generation-4' 'generation-4') -cne 'stable' -or
        (Classify-Sample 4 5 'generation-4' 'generation-5') -cne 'transition' -or
        (Classify-Sample 5 5 'generation-4' 'generation-4') -cne 'inconsistent' -or
        (Classify-Sample 5 5 'generation-5' 'generation-4') -cne 'inconsistent') { throw 'Read sample classification failed.' }
    Write-Host 'Local read fixture offline self-test passed.'
    return
}
if (-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7) { throw 'Use PowerShell 7 on Windows.' }
if ([Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA') { throw 'Use pwsh -NoProfile -STA -File.' }
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase, UIAutomationClient, UIAutomationTypes
if ($Fixture) {
    if ($Token -notmatch '\A[0-9a-f]{32}\z') { throw 'Invalid fixture token.' }
    $window=[Windows.Window]::new()
    $window.Title="Snowball local read fixture $Token"
    $window.Width=500; $window.Height=420; $window.WindowStartupLocation='CenterScreen'
    $panel=[Windows.Controls.StackPanel]::new()
    $panel.Margin=[Windows.Thickness]::new(16)
    $info=[Windows.Controls.TextBlock]::new()
    $info.Text='Local read-only fixture. The tree changes automatically. Do not edit.'
    $info.TextWrapping='Wrap'
    $generation=[Windows.Controls.TextBox]::new()
    $generation.Text='0'; $generation.IsReadOnly=$true
    [Windows.Automation.AutomationProperties]::SetAutomationId($generation,'fixture-generation')
    $hostPanel=[Windows.Controls.StackPanel]::new()
    foreach($c in @($info,$generation,$hostPanel)){[void]$panel.Children.Add($c)}
    $state=@{Generation=0}
    $rebuild={
        # One dispatcher callback, with a new edit instance every generation.
        $state.Generation++
        $hostPanel.Children.Clear()
        $edit=[Windows.Controls.TextBox]::new()
        $edit.Text="generation-$($state.Generation)"
        $edit.IsReadOnly=$true
        if($NativeTest){
            $edit.Text="/fixture-generation-$($state.Generation)"
            [Windows.Automation.AutomationProperties]::SetAutomationId($edit,'chat-composer')
            [Windows.Automation.AutomationProperties]::SetName($edit,'Local fixture composer')
        }else{
            [Windows.Automation.AutomationProperties]::SetAutomationId($edit,'fixture-draft')
        }
        [void]$hostPanel.Children.Add($edit)
        $noise=[Windows.Controls.ListBox]::new()
        if($NativeTest){
            [Windows.Automation.AutomationProperties]::SetName($noise,'Local fixture command menu')
            $candidate=[Windows.Controls.ListBoxItem]::new()
            $candidate.Content='/collect Local fixture Snowball Bot'
            [Windows.Automation.AutomationProperties]::SetName($candidate,'/collect Local fixture Snowball Bot')
            [void]$noise.Items.Add($candidate)
            $noise.SelectedIndex=0
        }
        for($i=0;$i -lt (3+($state.Generation%7));$i++){[void]$noise.Items.Add("local item $i")}
        [void]$hostPanel.Children.Add($noise)
        $generation.Text=[string]$state.Generation
    }.GetNewClosure()
    & $rebuild
    $window.Content=$panel
    $timer=[Windows.Threading.DispatcherTimer]::new()
    $timer.Interval=[TimeSpan]::FromMilliseconds(400)
    $timer.Add_Tick($rebuild)
    $timer.Start()
    try{[void]$window.ShowDialog()}finally{$timer.Stop()}
    return
}
if ($Token) {throw 'Driver creates its own token.'}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LocalReadFixtureWindow {
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
}
'@
$nonce=[guid]::NewGuid().ToString('N')
$title="Snowball local read fixture $nonce"
$fixtureArgs=@('-NoProfile','-STA','-File',('"{0}"' -f $PSCommandPath),'-Fixture','-Token',$nonce)
if($NativeTest){$fixtureArgs+= '-NativeTest'}
$child=Start-Process -FilePath (Join-Path $PSHOME 'pwsh.exe') -ArgumentList $fixtureArgs -PassThru
function Assert-Fixture {
    $child.Refresh()
    if($child.HasExited -or -not [LocalReadFixtureWindow]::IsWindow($hwnd)){throw 'Fixture closed.'}
    [uint32]$owner=0
    [void][LocalReadFixtureWindow]::GetWindowThreadProcessId($hwnd,[ref]$owner)
    if($owner -ne $child.Id -or $child.MainWindowHandle -ne $hwnd -or $child.MainWindowTitle -cne $title){throw 'Fixture identity changed.'}
}
function Read-FixtureElement([string]$id) {
    Assert-Fixture
    if($id -cnotin @('fixture-generation','fixture-draft')){throw 'Unexpected fixture ID.'}
    $root=[Windows.Automation.AutomationElement]::FromHandle($hwnd)
    if($root.Current.ProcessId -ne $child.Id){throw 'Wrong provider.'}
    $condition=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty,$id)
    $found=$root.FindAll([Windows.Automation.TreeScope]::Descendants,$condition)
    if($found.Count -ne 1){throw 'Element unavailable or ambiguous.'}
    $element=$found[0]
    if($element.Current.ProcessId -ne $child.Id -or $element.Current.AutomationId -cne $id){throw 'Element identity changed.'}
    return $element
}
function Read-Value($element) {
    Assert-Fixture
    $vp=[Windows.Automation.ValuePattern]$element.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
    return $vp.Current.Value
}
function Read-Generation {
    return [int](Read-Value (Read-FixtureElement 'fixture-generation'))
}
try {
    $startup=[Diagnostics.Stopwatch]::StartNew()
    do{
        $child.Refresh()
        if($child.HasExited){throw 'Fixture exited during startup.'}
        $hwnd=$child.MainWindowHandle
        if($hwnd -ne [IntPtr]::Zero -and $child.MainWindowTitle -ceq $title){break}
        Start-Sleep -Milliseconds 200
    }while($startup.Elapsed.TotalSeconds -lt 15)
    Assert-Fixture
    if($NativeTest){
        $env:SNOWBALL_LOCAL_FIXTURE_HWND=[string]$hwnd.ToInt64()
        $env:SNOWBALL_LOCAL_FIXTURE_PID=[string]$child.Id
        $env:SNOWBALL_LOCAL_FIXTURE_TOKEN=$nonce
        try{
            $manifest=Join-Path $PSScriptRoot '../Cargo.toml'
            cargo +nightly-2026-11-20 test --manifest-path $manifest native_local_provider_read -- --ignored --nocapture
            if($LASTEXITCODE -ne 0){throw 'Native local UIA provider test failed.'}
        }finally{
            Remove-Item Env:SNOWBALL_LOCAL_FIXTURE_HWND,Env:SNOWBALL_LOCAL_FIXTURE_PID,Env:SNOWBALL_LOCAL_FIXTURE_TOKEN -ErrorAction SilentlyContinue
        }
        Assert-Fixture
        return
    }
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $counts=[ordered]@{stable=0;transition=0;inconsistent=0;read_error=0;cached_error=0;cached_differs=0;cached_agrees=0}
    $generations=[Collections.Generic.HashSet[int]]::new()
    while($watch.Elapsed.TotalSeconds -lt $Seconds){
        Assert-Fixture
        try{
            $before=Read-Generation
            $element=Read-FixtureElement 'fixture-draft'
            $first=Read-Value $element
            # Read the retained reference after a delay as an independent
            # observation. It is never used to certify a stable sample.
            Start-Sleep -Milliseconds 100
            $cachedOk=$false
            try {
                $cached=Read-Value $element
                $cachedOk=$true
            } catch {
                Assert-Fixture
                $counts.cached_error++
            }
            $second=Read-Value (Read-FixtureElement 'fixture-draft')
            if($cachedOk){
                if($cached -ceq $second){$counts.cached_agrees++}else{$counts.cached_differs++}
            }
            $after=Read-Generation
            $result=Classify-Sample $before $after $first $second
            $counts[$result]++
            [void]$generations.Add($before);[void]$generations.Add($after)
        }catch{
            Assert-Fixture
            $counts.read_error++
        }
        Start-Sleep -Milliseconds 100
    }
    # Stable and transition samples are both legitimate. A provider error
    # is not accepted as a stable sample. No result from another app is read.
    $summary=[ordered]@{schema=1;seconds=$Seconds;generations=$generations.Count;stable=$counts.stable;transition=$counts.transition;inconsistent=$counts.inconsistent;read_error=$counts.read_error;cached_error=$counts.cached_error;cached_differs=$counts.cached_differs;cached_agrees=$counts.cached_agrees}
    $summary|ConvertTo-Json
    if($generations.Count -lt 2 -or $counts.stable -eq 0 -or $counts.inconsistent -gt 0){throw 'Local read consistency check did not pass.'}
    Write-Host 'Local read fixture completed. This is not a Phoenix compatibility result.'
}finally{
    $child.Refresh()
    if(-not $child.HasExited){$child.Kill();[void]$child.WaitForExit(3000)}
    $child.Dispose()
}
