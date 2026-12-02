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
$form.Text = 'Snowball Companion 0.10.1'
$form.ClientSize = [Drawing.Size]::new(850, 720)
$form.MinimumSize = [Drawing.Size]::new(870, 760)
$form.StartPosition = 'CenterScreen'
$form.Font = [Drawing.Font]::new('Segoe UI', 10)
$layout = [Windows.Forms.TableLayoutPanel]::new()
$layout.Dock = 'Fill'
$layout.Padding = [Windows.Forms.Padding]::new(14)
$layout.ColumnCount = 2
$layout.RowCount = 11
$layout.ColumnStyles.Add([Windows.Forms.ColumnStyle]::new('Absolute', 155)) | Out-Null
$layout.ColumnStyles.Add([Windows.Forms.ColumnStyle]::new('Percent', 100)) | Out-Null
for ($i=0; $i -lt 9; $i++) { $layout.RowStyles.Add([Windows.Forms.RowStyle]::new('Absolute', 38)) | Out-Null }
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
[void]$mode.Items.Add('Bounded cooldown test cycle')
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
Add-Field 3 'Actions / step limit' $plan
$own=New-Text ''
Add-Field 4 'Own display name' $own
$target=New-Text ''
Add-Field 5 'Test target (human)' $target
$gap=[Windows.Forms.NumericUpDown]::new()
$gap.Minimum=1
$gap.Maximum=60
$gap.Value=5
Add-Field 6 'Gap (seconds)' $gap
$templates=[Windows.Forms.ComboBox]::new()
$templates.DropDownStyle='DropDownList'
[void]$templates.Items.Add('Manual target picker')
$templates.SelectedIndex=0
Add-Field 7 'Throw template' $templates
$script:templateList=[Collections.Generic.List[object]]::new()
function Read-GpuiBytes($value,[string]$name){
    if($value -is [IO.Stream]){
        if($value.Length -gt 1024){throw "Clipboard format too large: $name"}
        $value.Position=0
        $reader=[IO.BinaryReader]::new($value)
        try{ return ,$reader.ReadBytes([int]$value.Length) }finally{$reader.Dispose()}
    }
    if($value -is [byte[]]){return ,([byte[]]$value.Clone())}
    throw "Unsupported clipboard format: $name"
}
function Validate-ThrowTemplate($text,[byte[]]$hash,[byte[]]$meta){
    if($text -isnot [string] -or $text -cnotmatch '^/throw target:@[^<>@\p{Cc}]{1,200}\z'){throw 'Copy a complete /throw command from Phoenix first.'}
    if($text.Trim() -cne $text){throw 'Unexpected whitespace in copied command.'}
    if($hash.Length -ne 8 -or $meta.Length -gt 1024 -or ($meta.Length % 2) -ne 0){throw 'Unexpected GPUI format size.'}
    $decoded=[Text.Encoding]::Unicode.GetString($meta).TrimEnd([char]0)
    if($decoded -cnotmatch '^mana-rich-text:/throw target:<@([0-9]{17,20})>\z'){throw 'Unexpected GPUI mention metadata.'}
    [uint64]$id=0
    if(-not [uint64]::TryParse($Matches[1],[ref]$id) -or $id -eq 0){throw 'Invalid mention ID.'}
    return [pscustomobject]@{Text=$text;Hash=$hash;Meta=$meta;Decoded=$decoded;Id=$id}
}
function Get-ThrowTemplate {
    $data=[Windows.Forms.Clipboard]::GetDataObject()
    if($null -eq $data){throw 'Clipboard is empty.'}
    $text=$data.GetData('UnicodeText',$false)
    [byte[]]$hash=Read-GpuiBytes ($data.GetData('GPUI internal text hash',$false)) 'hash'
    [byte[]]$meta=Read-GpuiBytes ($data.GetData('GPUI internal metadata',$false)) 'metadata'
    Validate-ThrowTemplate $text $hash $meta
}
function Stage-ThrowTemplate($t){
    $data=[Windows.Forms.DataObject]::new()
    $data.SetData('UnicodeText',$false,$t.Text)
    $data.SetData('GPUI internal text hash',$false,[IO.MemoryStream]::new([byte[]]$t.Hash,$false))
    $data.SetData('GPUI internal metadata',$false,[IO.MemoryStream]::new([byte[]]$t.Meta,$false))
    [Windows.Forms.Clipboard]::SetDataObject($data,$true,5,50)
    $check=Get-ThrowTemplate
    if($check.Text -cne $t.Text -or $check.Decoded -cne $t.Decoded -or
       [Convert]::ToHexString($check.Hash) -cne [Convert]::ToHexString($t.Hash)){throw 'Template clipboard verification failed.'}
}
$consent=[Windows.Forms.CheckBox]::new()
$consent.Text='Authorized test only; verify the selected participant is human.'
$consent.Dock='Fill'
$layout.Controls.Add($consent,0,8)
$layout.SetColumnSpan($consent,2)
$buttons=[Windows.Forms.FlowLayoutPanel]::new()
$buttons.Dock='Fill'
$layout.Controls.Add($buttons,0,9)
$layout.SetColumnSpan($buttons,2)
function New-Button([string]$text) {
    $b=[Windows.Forms.Button]::new()
    $b.Text=$text
    $b.AutoSize=$true
    $buttons.Controls.Add($b)
    return $b
}
$import=New-Button 'Import throw'
$stage=New-Button 'Stage template'
$remove=New-Button 'Remove'
$saveTemplates=New-Button 'Save templates'
$loadTemplates=New-Button 'Load templates'
$copy=New-Button 'Copy key'
$new=New-Button 'New key'
$start=New-Button 'Start'
$stop=New-Button 'Stop'
$stop.Enabled=$false
$stage.Enabled=$false
$log=[Windows.Forms.TextBox]::new()
$log.Multiline=$true
$log.ReadOnly=$true
$log.ScrollBars='Vertical'
$log.WordWrap=$false
$log.Dock='Fill'
$log.Font=[Drawing.Font]::new('Consolas',9)
$layout.Controls.Add($log,0,10)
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
    $templates.Enabled=(-not $running -and $mode.SelectedIndex -gt 0)
    $import.Enabled=-not $running
    $remove.Enabled=-not $running
    $saveTemplates.Enabled=-not $running
    $loadTemplates.Enabled=-not $running
    $copy.Enabled=$true
    $stage.Enabled=($running -and $templates.SelectedIndex -gt 0 -and $mode.SelectedIndex -gt 0)
    foreach($c in @($plan,$own,$target,$consent)){ $c.Enabled=(-not $running -and $mode.SelectedIndex -gt 0) }
    $gap.Enabled=(-not $running -and $mode.SelectedIndex -eq 1)
}
$mode.Add_SelectedIndexChanged({
    if($mode.SelectedIndex -eq 2){$plan.Text='8'}elseif($mode.SelectedIndex -eq 1){$plan.Text='collect,throw'}
    Set-Running ($null -ne $script:worker)
})
$copy.Add_Click({[Windows.Forms.Clipboard]::SetText($key.Text)})
$new.Add_Click({$key.Text=[guid]::NewGuid().ToString('N')})
$import.Add_Click({
    try{
        $t=Get-ThrowTemplate
        if($script:templateList.Count -ge 16){throw 'Template limit: 16 per launcher session.'}
        if(@($script:templateList | Where-Object Id -eq $t.Id).Count -gt 0){throw 'This participant is already imported; remove the previous entry first.'}
        $script:templateList.Add($t)
        [void]$templates.Items.Add($t.Text)
        $templates.SelectedIndex=$templates.Items.Count-1
        Append-Log 'Imported copied throw template. Stored in memory only.'
    }catch{Append-Log $_.Exception.Message}
})
$remove.Add_Click({
    if($templates.SelectedIndex -gt 0){
        $idx=$templates.SelectedIndex
        $script:templateList.RemoveAt($idx-1)
        $templates.Items.RemoveAt($idx)
        $templates.SelectedIndex=0
        Append-Log 'Removed template.'
    }
})
$saveTemplates.Add_Click({
    try{
        if($script:templateList.Count -eq 0){throw 'No templates to save.'}
        $dialog=[Windows.Forms.SaveFileDialog]::new()
        try{
            $dialog.Filter='Snowball template JSON (*.json)|*.json'
            $dialog.FileName='snowball-templates.json'
            $dialog.OverwritePrompt=$true
            if($dialog.ShowDialog() -ne [Windows.Forms.DialogResult]::OK){return}
            $entries=@(foreach($t in $script:templateList){
                [ordered]@{text=$t.Text;hash=[Convert]::ToHexString($t.Hash);metadata=[Convert]::ToBase64String($t.Meta)}
            })
            $json=[ordered]@{version=1;templates=$entries}|ConvertTo-Json -Depth 4
            [IO.File]::WriteAllText($dialog.FileName,$json,[Text.UTF8Encoding]::new($false))
            Append-Log 'Templates saved locally. File contains participant IDs; do not share.'
        }finally{$dialog.Dispose()}
    }catch{Append-Log $_.Exception.Message}
})
$loadTemplates.Add_Click({
    try{
        $dialog=[Windows.Forms.OpenFileDialog]::new()
        try{
            $dialog.Filter='Snowball template JSON (*.json)|*.json'
            if($dialog.ShowDialog() -ne [Windows.Forms.DialogResult]::OK){return}
            if((Get-Item -LiteralPath $dialog.FileName).Length -gt 65536){throw 'Template file too large.'}
            $doc=Get-Content -Raw -LiteralPath $dialog.FileName|ConvertFrom-Json
            if($doc.version -ne 1 -or $doc.templates -isnot [array] -or $doc.templates.Count -lt 1 -or $doc.templates.Count -gt 16){throw 'Invalid template file format.'}
            $parsed=[Collections.Generic.List[object]]::new()
            foreach($item in $doc.templates){
                if($item.hash -isnot [string] -or $item.hash -cnotmatch '^[0-9A-Fa-f]{16}\z' -or
                   $item.metadata -isnot [string] -or $item.metadata.Length -gt 2048){throw 'Invalid template encoding.'}
                $t=Validate-ThrowTemplate $item.text ([Convert]::FromHexString($item.hash)) ([Convert]::FromBase64String($item.metadata))
                if(@($parsed|Where-Object Id -eq $t.Id).Count -gt 0){throw 'Duplicate participant in template file.'}
                $parsed.Add($t)
            }
            $pending=@($parsed|Where-Object {$id=$_.Id; @($script:templateList|Where-Object Id -eq $id).Count -eq 0})
            if($script:templateList.Count+$pending.Count -gt 16){throw 'Combined template limit: 16.'}
            foreach($t in $pending){
                $script:templateList.Add($t)
                [void]$templates.Items.Add($t.Text)
            }
            if($pending.Count -gt 0){$templates.SelectedIndex=$templates.Items.Count-1}
            Append-Log "Loaded $($pending.Count) new templates. Verify participant before starting."
        }finally{$dialog.Dispose()}
    }catch{Append-Log $_.Exception.Message}
})
$stage.Add_Click({
    try{
        if($null -eq $script:worker -or $script:worker.HasExited -or $templates.SelectedIndex -le 0){throw 'Start a template test first.'}
        Stage-ThrowTemplate $script:templateList[$templates.SelectedIndex-1]
        $stage.Enabled=$false
        $copy.Enabled=$false
        Append-Log 'Template staged and verified. Do not copy anything else. Start diagnostic stream and manually run /stats.'
    }catch{Append-Log $_.Exception.Message}
})
$start.Add_Click({
    try {
        $argv=@('--bridge')
        $selectedTemplate=$null
        if($mode.SelectedIndex -gt 0) {
            if(-not $consent.Checked){throw 'Confirm authorized testing first.'}
            $isCycle=$mode.SelectedIndex -eq 2
            $actions=$plan.Text
            if($isCycle){
                [int]$steps=0
                if(-not [int]::TryParse($plan.Text,[ref]$steps) -or $steps -lt 1 -or $steps -gt 16){throw 'Cycle step limit must be 1–16.'}
                if($templates.SelectedIndex -le 0){throw 'Import and select a verified human test template.'}
                $actions='throw'
            }
            $argv=@('--run-plan',$actions,'--allow-submit','--capture-composer','--self-display',$own.Text,'--target-display',$target.Text,'--gap-seconds',[string]$gap.Value)
            if($isCycle){$argv+=@('--cycle-steps',[string]$steps)}
            if($templates.SelectedIndex -gt 0){
                if(($actions -split ',') -cnotcontains 'throw'){throw 'Template mode requires a throw action.'}
                $selectedTemplate=$script:templateList[$templates.SelectedIndex-1]
                $argv+='--clipboard-template'
            }else{$argv+='--confirm-target'}
            if(($actions -split ',') -contains 'throw' -and [string]::IsNullOrWhiteSpace($target.Text)){throw 'Specify a verified human test participant; automatic bot detection is not available.'}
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
        if($null -ne $selectedTemplate){
            $info.Environment['SNOWBALL_TEMPLATE_TEXT']=$selectedTemplate.Text
            $info.Environment['SNOWBALL_TEMPLATE_HASH']=[Convert]::ToHexString($selectedTemplate.Hash)
            $info.Environment['SNOWBALL_TEMPLATE_METADATA']=$selectedTemplate.Decoded
        }
        foreach($a in $argv){$info.ArgumentList.Add($a)}
        $log.Clear()
        [Windows.Forms.Clipboard]::SetText($key.Text)
        $label.Text='Auto (focus the test channel after /stats)'
        $script:worker=[Diagnostics.Process]::Start($info)
        $script:stdout=$script:worker.StandardOutput.ReadLineAsync()
        $script:stderr=$script:worker.StandardError.ReadLineAsync()
        Set-Running $true
        if($null -ne $selectedTemplate){
            if($mode.SelectedIndex -eq 2){
                Append-Log 'Pairing key copied. Paste into Sunbird settings FIRST. Stage template, start diagnostic stream, run /stats; if asked, run /upgrade without arguments. Focus the empty composer. Bounded cycle sends verified commands automatically; stop by changing foreground or Stop.'
            }else{
                Append-Log 'Pairing key copied. Paste into Sunbird settings FIRST. Then click Stage template here, start diagnostic stream, run /stats and focus the empty composer. Inspect pasted throw and press Enter manually.'
            }
        }else{
            Append-Log 'Pairing key copied. Paste into Sunbird, then start the diagnostic stream. For a test plan, manually request self /stats and focus the empty composer.'
        }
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
