# Windows PowerShell 7 graphical launcher. No external dependencies.
# Run alongside the CI-produced snowball-companion.exe.
$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7) { throw 'Use PowerShell 7 on Windows.' }
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[Windows.Forms.Application]::EnableVisualStyles()
$exe = Join-Path $PSScriptRoot 'snowball-companion.exe'
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Place launcher.ps1 next to snowball-companion.exe.' }
$form = [Windows.Forms.Form]::new()
$form.Text = 'Snowball Companion 0.8.2'
$form.ClientSize = [Drawing.Size]::new(700, 660)
$form.MinimumSize = [Drawing.Size]::new(720, 700)
$form.StartPosition = 'CenterScreen'
$form.Font = [Drawing.Font]::new('Segoe UI', 10)
$layout = [Windows.Forms.TableLayoutPanel]::new()
$layout.Dock = 'Fill'
$layout.Padding = [Windows.Forms.Padding]::new(14)
$layout.ColumnCount = 2
$layout.RowCount = 10
$layout.ColumnStyles.Add([Windows.Forms.ColumnStyle]::new('Absolute', 155)) | Out-Null
$layout.ColumnStyles.Add([Windows.Forms.ColumnStyle]::new('Percent', 100)) | Out-Null
for ($i=0; $i -lt 8; $i++) { $layout.RowStyles.Add([Windows.Forms.RowStyle]::new('Absolute', 38)) | Out-Null }
$layout.RowStyles.Add([Windows.Forms.RowStyle]::new('Absolute', 58)) | Out-Null
$layout.RowStyles.Add([Windows.Forms.RowStyle]::new('Percent', 100)) | Out-Null
$form.Controls.Add($layout)
function Add-Field([int]$row, [string]$name, [Windows.Forms.Control]$control) {
    $label = [Windows.Forms.Label]::new()
    $label.Text = $name
    $label.Dock = 'Fill'
    $label.TextAlign = 'MiddleLeft'
    $control.Dock = 'Fill'
    $layout.Controls.Add($label, 0, $row)
    $layout.Controls.Add($control, 1, $row)
}
function New-Text([string]$value) {
    $t=[Windows.Forms.TextBox]::new()
    $t.Text=$value
    return $t
}
$mode=[Windows.Forms.ComboBox]::new()
$mode.DropDownStyle='DropDownList'
[void]$mode.Items.Add('Diagnostic stream')
[void]$mode.Items.Add('Explicit test plan')
$mode.SelectedIndex=0
Add-Field 0 'Mode' $mode
$key=New-Text ([guid]::NewGuid().ToString('N'))
$key.ReadOnly=$true
$key.UseSystemPasswordChar=$true
Add-Field 1 'Pairing key' $key
$label=New-Text 'Auto (focus the test channel after /stats)'
$label.ReadOnly=$true
Add-Field 2 'Channel binding' $label
$plan=New-Text 'collect,throw'
Add-Field 3 'Actions (1–8)' $plan
$own=New-Text ''
Add-Field 4 'Own display name' $own
$target=New-Text ''
Add-Field 5 'Test target (human)' $target
$gap=[Windows.Forms.NumericUpDown]::new()
$gap.Minimum=1
$gap.Maximum=60
$gap.Value=5
Add-Field 6 'Gap (seconds)' $gap
$consent=[Windows.Forms.CheckBox]::new()
$consent.Text='Authorized test only; verify the selected participant is human.'
$consent.Dock='Fill'
$layout.Controls.Add($consent,0,7)
$layout.SetColumnSpan($consent,2)
$buttons=[Windows.Forms.FlowLayoutPanel]::new()
$buttons.Dock='Fill'
$layout.Controls.Add($buttons,0,8)
$layout.SetColumnSpan($buttons,2)
function New-Button([string]$text) {
    $b=[Windows.Forms.Button]::new()
    $b.Text=$text
    $b.AutoSize=$true
    $buttons.Controls.Add($b)
    return $b
}
$copy=New-Button 'Copy key'
$new=New-Button 'New key'
$start=New-Button 'Start'
$stop=New-Button 'Stop'
$stop.Enabled=$false
$log=[Windows.Forms.TextBox]::new()
$log.Multiline=$true
$log.ReadOnly=$true
$log.ScrollBars='Vertical'
$log.WordWrap=$false
$log.Dock='Fill'
$log.Font=[Drawing.Font]::new('Consolas',9)
$layout.Controls.Add($log,0,9)
$layout.SetColumnSpan($log,2)
$script:worker=$null
$script:stdout=$null
$script:stderr=$null
function Append-Log([string]$line) {
    if($log.TextLength -gt 100000){$log.Text=$log.Text.Substring($log.TextLength-50000)}
    $log.AppendText(('[{0:HH:mm:ss}] {1}' -f [DateTime]::Now,$line)+[Environment]::NewLine)
    if($line.StartsWith('Bound composer: ')){ $label.Text=$line.Substring(16) }
}
function Set-Running([bool]$running) {
    $start.Enabled=-not $running
    $new.Enabled=-not $running
    $stop.Enabled=$running
    $mode.Enabled=-not $running
    foreach($c in @($plan,$own,$target,$gap,$consent)){ $c.Enabled=(-not $running -and $mode.SelectedIndex -eq 1) }
}
$mode.Add_SelectedIndexChanged({Set-Running ($null -ne $script:worker)})
$copy.Add_Click({[Windows.Forms.Clipboard]::SetText($key.Text)})
$new.Add_Click({$key.Text=[guid]::NewGuid().ToString('N')})
$start.Add_Click({
    try {
        $argv=@('--bridge')
        if($mode.SelectedIndex -eq 1) {
            if(-not $consent.Checked){throw 'Confirm authorized testing first.'}
            $argv=@('--run-plan',$plan.Text,'--allow-submit','--capture-composer','--confirm-target','--self-display',$own.Text,'--target-display',$target.Text,'--gap-seconds',[string]$gap.Value)
            if(($plan.Text -split ',') -contains 'throw' -and [string]::IsNullOrWhiteSpace($target.Text)){throw 'Specify a verified human test participant; automatic bot detection is not available.'}
        }
        $info=[Diagnostics.ProcessStartInfo]::new()
        $info.FileName=$exe
        $info.UseShellExecute=$false
        $info.CreateNoWindow=$true
        $info.RedirectStandardOutput=$true
        $info.RedirectStandardError=$true
        $info.StandardOutputEncoding=[Text.Encoding]::UTF8
        $info.StandardErrorEncoding=[Text.Encoding]::UTF8
        $info.Environment['SNOWBALL_BRIDGE_KEY']=$key.Text
        foreach($a in $argv){$info.ArgumentList.Add($a)}
        $log.Clear()
        [Windows.Forms.Clipboard]::SetText($key.Text)
        $label.Text='Auto (focus the test channel after /stats)'
        $script:worker=[Diagnostics.Process]::Start($info)
        $script:stdout=$script:worker.StandardOutput.ReadLineAsync()
        $script:stderr=$script:worker.StandardError.ReadLineAsync()
        Set-Running $true
        Append-Log 'Pairing key copied. Paste into Sunbird, then start the diagnostic stream. For a test plan, manually request self /stats and focus the empty composer.'
    } catch { Append-Log $_.Exception.Message }
})
$stop.Add_Click({
    if($null -ne $script:worker -and -not $script:worker.HasExited){
        try{$script:worker.Kill()}catch{Append-Log 'Stop request failed; check the process.'}
    }
})
$timer=[Windows.Forms.Timer]::new()
$timer.Interval=100
$timer.Add_Tick({
    if($null -eq $script:worker){return}
    try {
        for($i=0;$i -lt 100 -and $null -ne $script:stdout -and $script:stdout.IsCompleted;$i++){
            $line=$script:stdout.GetAwaiter().GetResult()
            if($null -eq $line){$script:stdout=$null;break}
            Append-Log $line
            $script:stdout=$script:worker.StandardOutput.ReadLineAsync()
        }
        for($i=0;$i -lt 100 -and $null -ne $script:stderr -and $script:stderr.IsCompleted;$i++){
            $line=$script:stderr.GetAwaiter().GetResult()
            if($null -eq $line){$script:stderr=$null;break}
            Append-Log "Error: $line"
            $script:stderr=$script:worker.StandardError.ReadLineAsync()
        }
        if($script:worker.HasExited -and $null -eq $script:stdout -and $null -eq $script:stderr){
            Append-Log "Process exited: $($script:worker.ExitCode). Stop the plugin stream before starting again."
            $script:worker.Dispose()
            $script:worker=$null
            $consent.Checked=$false
            $key.Text=[guid]::NewGuid().ToString('N')
            Set-Running $false
        }
    } catch { Append-Log $_.Exception.Message }
})
$form.Add_FormClosing({
    $timer.Stop()
    if($null -ne $script:worker){
        try{if(-not $script:worker.HasExited){$script:worker.Kill()}}catch{}
        $script:worker.Dispose()
    }
})
Set-Running $false
$timer.Start()
[void]$form.ShowDialog()
$timer.Dispose()
$form.Dispose()
