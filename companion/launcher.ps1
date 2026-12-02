param([switch]$ValidateUi)
# Native WPF shell; PowerShell 7 STA on Windows. The tested WinForms
# clipboard implementation is retained independently of the visual layer.
$ErrorActionPreference='Stop'
if(-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7){throw 'Use PowerShell 7 on Windows.'}
if([Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Launch with pwsh -NoProfile -STA -File launcher.ps1.'}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class SnowballDesktop {
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
}
'@
# Per-monitor V2 context for this UI thread, before creating any windows.
$dpiPrevious=[SnowballDesktop]::SetThreadDpiAwarenessContext([IntPtr](-4))
Add-Type -AssemblyName PresentationFramework,PresentationCore,WindowsBase,System.Windows.Forms
$exe=Join-Path $PSScriptRoot 'snowball-companion.exe'
if(-not $ValidateUi -and -not (Test-Path -LiteralPath $exe -PathType Leaf)){throw 'Place launcher.ps1 next to snowball-companion.exe.'}
$xaml=@'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
 xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml" Title="Snowball Companion · 0.10.2"
 Width="1060" Height="790" MinWidth="900" MinHeight="600" WindowStartupLocation="CenterScreen"
 Background="#11151D" Foreground="#E8EDF6" FontFamily="Segoe UI" FontSize="13"
 UseLayoutRounding="True" SnapsToDevicePixels="True" TextOptions.TextFormattingMode="Display">
 <Window.Resources>
  <SolidColorBrush x:Key="Muted" Color="#9DAAC0"/>
  <SolidColorBrush x:Key="Field" Color="#202836"/>
  <SolidColorBrush x:Key="Border" Color="#344154"/>
  <Style TargetType="TextBlock"><Setter Property="Foreground" Value="#E8EDF6"/></Style>
  <Style x:Key="Heading" TargetType="TextBlock"><Setter Property="FontSize" Value="17"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="Margin" Value="0,0,0,10"/></Style>
  <Style x:Key="Hint" TargetType="TextBlock"><Setter Property="Foreground" Value="{StaticResource Muted}"/><Setter Property="TextWrapping" Value="Wrap"/><Setter Property="FontSize" Value="12"/></Style>
  <Style x:Key="FieldLabel" TargetType="TextBlock"><Setter Property="Foreground" Value="{StaticResource Muted}"/><Setter Property="Margin" Value="0,10,0,5"/></Style>
  <Style TargetType="TextBox">
   <Setter Property="Foreground" Value="#E8EDF6"/><Setter Property="Background" Value="{StaticResource Field}"/>
   <Setter Property="BorderBrush" Value="{StaticResource Border}"/><Setter Property="BorderThickness" Value="1"/>
   <Setter Property="CaretBrush" Value="#8EDBFF"/><Setter Property="Padding" Value="9,7"/>
   <Setter Property="MinHeight" Value="34"/><Setter Property="VerticalContentAlignment" Value="Center"/>
   <Style.Triggers><Trigger Property="IsEnabled" Value="False"><Setter Property="Opacity" Value=".46"/></Trigger><Trigger Property="IsKeyboardFocused" Value="True"><Setter Property="BorderBrush" Value="#75C5EC"/></Trigger></Style.Triggers>
  </Style>
  <Style TargetType="ComboBox">
   <Setter Property="Foreground" Value="#E8EDF6"/><Setter Property="Background" Value="{StaticResource Field}"/>
   <Setter Property="BorderBrush" Value="{StaticResource Border}"/><Setter Property="MinHeight" Value="34"/>
   <Setter Property="Padding" Value="9,5"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="ComboBox">
    <Grid>
     <ToggleButton x:Name="DropToggle" IsChecked="{Binding IsDropDownOpen, RelativeSource={RelativeSource TemplatedParent}, Mode=TwoWay}" Focusable="False">
      <ToggleButton.Template><ControlTemplate TargetType="ToggleButton"><Border x:Name="Outline" Background="#202836" BorderBrush="#344154" BorderThickness="1" CornerRadius="6">
       <Grid><Path HorizontalAlignment="Right" VerticalAlignment="Center" Margin="0,0,12,0" Data="M 0 0 L 4 4 L 8 0" Stroke="#A9B6CA" StrokeThickness="1.5"/></Grid>
      </Border><ControlTemplate.Triggers><Trigger Property="IsMouseOver" Value="True"><Setter TargetName="Outline" Property="BorderBrush" Value="#75C5EC"/></Trigger></ControlTemplate.Triggers></ControlTemplate></ToggleButton.Template>
     </ToggleButton>
     <ContentPresenter IsHitTestVisible="False" Margin="10,5,28,5" VerticalAlignment="Center" Content="{TemplateBinding SelectionBoxItem}" ContentTemplate="{TemplateBinding SelectionBoxItemTemplate}"/>
     <Popup x:Name="PART_Popup" Placement="Bottom" IsOpen="{TemplateBinding IsDropDownOpen}" AllowsTransparency="True" Focusable="False" PopupAnimation="Fade">
      <Border Background="#202836" BorderBrush="#344154" BorderThickness="1" CornerRadius="6" MinWidth="{Binding ActualWidth, RelativeSource={RelativeSource TemplatedParent}}" MaxHeight="280">
       <ScrollViewer CanContentScroll="True"><ItemsPresenter KeyboardNavigation.DirectionalNavigation="Contained"/></ScrollViewer>
      </Border>
     </Popup>
    </Grid>
    <ControlTemplate.Triggers><Trigger Property="IsEnabled" Value="False"><Setter Property="Opacity" Value=".46"/></Trigger><Trigger Property="IsKeyboardFocusWithin" Value="True"><Setter Property="BorderBrush" Value="#75C5EC"/></Trigger></ControlTemplate.Triggers>
   </ControlTemplate></Setter.Value></Setter>
  </Style>
  <Style TargetType="ComboBoxItem">
   <Setter Property="Foreground" Value="#E8EDF6"/><Setter Property="Padding" Value="10,7"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="ComboBoxItem">
    <Border x:Name="Item" Padding="{TemplateBinding Padding}" Background="Transparent"><ContentPresenter/></Border>
    <ControlTemplate.Triggers><Trigger Property="IsHighlighted" Value="True"><Setter TargetName="Item" Property="Background" Value="#34475C"/></Trigger><Trigger Property="IsSelected" Value="True"><Setter TargetName="Item" Property="Background" Value="#2C4054"/></Trigger></ControlTemplate.Triggers>
   </ControlTemplate></Setter.Value></Setter>
  </Style>
  <Style TargetType="Button">
   <Setter Property="Foreground" Value="#E8EDF6"/><Setter Property="Background" Value="#263244"/><Setter Property="BorderBrush" Value="#3A4B61"/>
   <Setter Property="Padding" Value="13,8"/><Setter Property="MinHeight" Value="34"/><Setter Property="Cursor" Value="Hand"/><Setter Property="Margin" Value="0,0,7,7"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="Button">
    <Border x:Name="ButtonSurface" CornerRadius="6" Background="{TemplateBinding Background}" BorderBrush="{TemplateBinding BorderBrush}" BorderThickness="1" Padding="{TemplateBinding Padding}">
     <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/>
    </Border>
    <ControlTemplate.Triggers><Trigger Property="IsMouseOver" Value="True"><Setter TargetName="ButtonSurface" Property="BorderBrush" Value="#9AD8FA"/></Trigger><Trigger Property="IsPressed" Value="True"><Setter TargetName="ButtonSurface" Property="Opacity" Value=".75"/></Trigger><Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="ButtonSurface" Property="BorderBrush" Value="#B7E6FF"/></Trigger><Trigger Property="IsEnabled" Value="False"><Setter TargetName="ButtonSurface" Property="Opacity" Value=".38"/></Trigger></ControlTemplate.Triggers>
   </ControlTemplate></Setter.Value></Setter>
  </Style>
  <Style TargetType="CheckBox"><Setter Property="Foreground" Value="#E8EDF6"/><Setter Property="Margin" Value="0,12,0,10"/><Setter Property="VerticalContentAlignment" Value="Center"/></Style>
  <Style x:Key="Card" TargetType="Border"><Setter Property="Background" Value="#181F2B"/><Setter Property="BorderBrush" Value="#2B3749"/><Setter Property="BorderThickness" Value="1"/><Setter Property="CornerRadius" Value="12"/><Setter Property="Padding" Value="18"/></Style>
 </Window.Resources>
 <Grid Margin="24">
  <Grid.RowDefinitions><RowDefinition Height="Auto"/><RowDefinition Height="*"/><RowDefinition Height="Auto"/></Grid.RowDefinitions>
  <Grid Margin="0,0,0,20">
   <Grid.ColumnDefinitions><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions>
   <StackPanel><TextBlock Text="SNOWBALL LAB / COMPANION" Foreground="#8EDBFF" FontSize="11" FontWeight="SemiBold"/>
    <TextBlock Text="Companion" FontSize="32" FontWeight="SemiBold" Margin="0,4,0,2"/>
    <TextBlock Text="Local diagnostics and authorized test sessions" Style="{StaticResource Hint}"/></StackPanel>
   <Border Grid.Column="1" Background="#202836" BorderBrush="#344154" BorderThickness="1" CornerRadius="8" Padding="14,10" VerticalAlignment="Center">
    <StackPanel><TextBlock x:Name="StateText" Text="Idle" FontSize="16" FontWeight="SemiBold"/><TextBlock Text="Bridge v3 · 0.10.2" Style="{StaticResource Hint}"/></StackPanel>
   </Border>
  </Grid>
  <Grid Grid.Row="1">
   <Grid.ColumnDefinitions><ColumnDefinition Width="350"/><ColumnDefinition Width="16"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions>
   <ScrollViewer Grid.Column="0" VerticalScrollBarVisibility="Auto" HorizontalScrollBarVisibility="Disabled">
    <StackPanel Margin="0,0,4,0">
     <Border Style="{StaticResource Card}" Margin="0,0,0,12">
      <StackPanel>
       <TextBlock Text="Connection" Style="{StaticResource Heading}"/>
       <TextBlock x:Name="PairStatus" Text="Copy your key once into Sunbird settings." Style="{StaticResource Hint}"/>
       <WrapPanel Margin="0,12,0,0"><Button x:Name="CopyButton" Content="Copy pairing key"/><Button x:Name="NewButton" Content="Rotate key"/></WrapPanel>
       <TextBlock Text="Channel" Style="{StaticResource FieldLabel}"/><TextBox x:Name="ChannelBox" IsReadOnly="True" Text="Detected after /stats"/>
      </StackPanel>
     </Border>
     <Border Style="{StaticResource Card}">
      <StackPanel>
       <TextBlock Text="Session setup" Style="{StaticResource Heading}"/>
       <TextBlock Text="Mode" Style="{StaticResource FieldLabel}"/><ComboBox x:Name="ModeBox"/>
       <TextBlock x:Name="ActionsLabel" Text="Actions" Style="{StaticResource FieldLabel}"/><TextBox x:Name="PlanBox" Text="collect,throw"/>
       <TextBlock Text="Your display name" Style="{StaticResource FieldLabel}"/><TextBox x:Name="OwnBox"/>
       <TextBlock Text="Approved test participant" Style="{StaticResource FieldLabel}"/><TextBox x:Name="TargetBox"/>
       <TextBlock x:Name="GapLabel" Text="Gap in seconds" Style="{StaticResource FieldLabel}"/><TextBox x:Name="GapBox" Text="5"/>
       <TextBlock Text="Throw template" Style="{StaticResource FieldLabel}"/><ComboBox x:Name="TemplateBox"/>
       <WrapPanel Margin="0,10,0,0"><Button x:Name="ImportButton" Content="Import"/><Button x:Name="RemoveButton" Content="Remove"/><Button x:Name="SaveButton" Content="Save"/><Button x:Name="LoadButton" Content="Load"/></WrapPanel>
       <CheckBox x:Name="ConsentBox"><TextBlock Text="Authorized test; selected participant is approved." TextWrapping="Wrap" MaxWidth="260"/></CheckBox>
       <TextBlock Text="Template is staged on Start. Switching away from Discord stops the cycle." Style="{StaticResource Hint}"/>
      </StackPanel>
     </Border>
    </StackPanel>
   </ScrollViewer>
   <Grid Grid.Column="2">
    <Grid.RowDefinitions><RowDefinition Height="Auto"/><RowDefinition Height="12"/><RowDefinition Height="*"/></Grid.RowDefinitions>
    <UniformGrid Columns="3">
     <Border Style="{StaticResource Card}" Margin="0,0,8,0"><StackPanel><TextBlock Text="Inventory" Style="{StaticResource Hint}"/><TextBlock x:Name="InventoryText" Text="—" FontSize="22" FontWeight="SemiBold" Margin="0,5,0,0"/></StackPanel></Border>
     <Border Style="{StaticResource Card}" Margin="0,0,8,0"><StackPanel><TextBlock Text="Coins" Style="{StaticResource Hint}"/><TextBlock x:Name="CoinsText" Text="—" FontSize="22" FontWeight="SemiBold" Margin="0,5,0,0"/></StackPanel></Border>
     <Border Style="{StaticResource Card}"><StackPanel><TextBlock Text="Progress" Style="{StaticResource Hint}"/><TextBlock x:Name="ProgressText" Text="—" FontSize="22" FontWeight="SemiBold" Margin="0,5,0,0"/></StackPanel></Border>
    </UniformGrid>
    <Border Grid.Row="2" Style="{StaticResource Card}">
     <Grid><Grid.RowDefinitions><RowDefinition Height="Auto"/><RowDefinition Height="Auto"/><RowDefinition Height="*"/></Grid.RowDefinitions>
      <DockPanel><Button x:Name="ClearLogButton" Content="Clear log" DockPanel.Dock="Right" Margin="0"/><TextBlock Text="Session activity" Style="{StaticResource Heading}" VerticalAlignment="Center"/></DockPanel>
      <TextBlock x:Name="ActivityText" Grid.Row="1" Text="Ready to connect" Style="{StaticResource Hint}" Margin="0,0,0,12"/>
      <TextBox x:Name="LogBox" Grid.Row="2" IsReadOnly="True" AcceptsReturn="True" TextWrapping="NoWrap" VerticalContentAlignment="Top"
       VerticalScrollBarVisibility="Auto" HorizontalScrollBarVisibility="Auto" FontFamily="Consolas" FontSize="12" Background="#101620" BorderBrush="#293548" Padding="12"/>
     </Grid>
    </Border>
   </Grid>
  </Grid>
  <Grid Grid.Row="2" Margin="0,18,0,0">
   <Grid.ColumnDefinitions><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions>
   <TextBlock Text="Local loopback · no direct Discord requests" Style="{StaticResource Hint}" VerticalAlignment="Center"/>
   <StackPanel Grid.Column="1" Orientation="Horizontal"><Button x:Name="StopButton" Content="Stop" Margin="0,0,8,0" MinWidth="90" Background="#442A37" BorderBrush="#80505A"/><Button x:Name="StartButton" Content="Start session" Margin="0" MinWidth="150" Background="#2C6385" BorderBrush="#529AC4" FontWeight="SemiBold"/></StackPanel>
  </Grid>
 </Grid>
</Window>
'@
$reader=[Xml.XmlReader]::Create([IO.StringReader]::new($xaml))
try{$form=[Windows.Markup.XamlReader]::Load($reader)}finally{$reader.Dispose()}
$controls=@{mode='ModeBox';label='ChannelBox';plan='PlanBox';own='OwnBox';target='TargetBox';gap='GapBox';templates='TemplateBox';consent='ConsentBox';import='ImportButton';remove='RemoveButton';saveTemplates='SaveButton';loadTemplates='LoadButton';copy='CopyButton';new='NewButton';start='StartButton';stop='StopButton';log='LogBox';state='StateText';pairStatus='PairStatus';activity='ActivityText';inventory='InventoryText';coins='CoinsText';progress='ProgressText';actionsLabel='ActionsLabel';gapLabel='GapLabel';clearLog='ClearLogButton'}
foreach($entry in $controls.GetEnumerator()){
    $control=$form.FindName($entry.Value)
    if($null -eq $control){throw "Missing UI element: $($entry.Value)"}
    Set-Variable -Name $entry.Key -Value $control
}
foreach($name in @('Diagnostic stream','Explicit test plan','Bounded cooldown test cycle')){[void]$mode.Items.Add($name)}
[void]$templates.Items.Add('Manual target picker')
$templates.SelectedIndex=0
$script:templateList=[Collections.Generic.List[object]]::new()
$script:worker=$null
$script:stdout=$null
$script:stderr=$null
$script:clipboardBackup=$null
$script:stagedTemplate=$null
$script:stagedSequence=[uint32]0
$script:pairingKey=[guid]::NewGuid().ToString('N')
$script:keyFile=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'SnowballLab\Companion\pairing.dpapi'
$script:keyPersisted=$false
function Save-PairingKey {
    $directory=Split-Path -Parent $script:keyFile
    [void][IO.Directory]::CreateDirectory($directory)
    $encrypted=ConvertFrom-SecureString (ConvertTo-SecureString $script:pairingKey -AsPlainText -Force)
    $temp=Join-Path $directory ([guid]::NewGuid().ToString('N')+'.tmp')
    try{
        [IO.File]::WriteAllText($temp,$encrypted,[Text.UTF8Encoding]::new($false))
        [IO.File]::Move($temp,$script:keyFile,$true)
        $script:keyPersisted=$true
    }finally{if([IO.File]::Exists($temp)){[IO.File]::Delete($temp)}}
}
function Initialize-PairingKey {
    try{
        if([IO.File]::Exists($script:keyFile)){
            if((Get-Item -LiteralPath $script:keyFile).Length -gt 8192){throw 'Invalid key file'}
            $secure=ConvertTo-SecureString ([IO.File]::ReadAllText($script:keyFile))
            $value=[Net.NetworkCredential]::new('', $secure).Password
            if($value -cnotmatch '^[0-9a-f]{32}\z'){throw 'Invalid stored key'}
            $script:pairingKey=$value
            $script:keyPersisted=$true
            $pairStatus.Text='Saved Windows-protected key. Reuse the same key in Sunbird.'
        }else{
            Save-PairingKey
            $pairStatus.Text='New saved key. Copy it into Sunbird once before starting.'
        }
    }catch{
        $script:keyPersisted=$false
        $pairStatus.Text='Key storage unavailable. Copy this session key into Sunbird before starting.'
        Append-Log 'Pairing key could not be loaded or saved; session-only key in use. Existing key file was not overwritten.'
    }
}
function Append-Log([string]$line) {
    if($log.Text.Length -gt 100000){$log.Text=$log.Text.Substring($log.Text.Length-50000)}
    $log.AppendText(('[{0:HH:mm:ss}] {1}' -f [DateTime]::Now,$line)+[Environment]::NewLine)
    $log.ScrollToEnd()
    if($line.StartsWith('Bound composer: ')){ $label.Text=$line.Substring(16) }
    if($line -match '^inventory: (\d+/\d+) \| coins: (\d+)'){$inventory.Text=$Matches[1];$coins.Text=$Matches[2]}
    if($line -match '^Step (\d+)/(\d+): matching Tracker'){$progress.Text="$($Matches[1]) / $($Matches[2])"}
    if($line -match '^(Fresh stats|Validated shop|Cycle timing|Cycle waiting|Plan step|Step |.* finished:|Bridge v3 listening|Error:|Process exited|Rejected bridge request|Template staged)'){$activity.Text=$line}
    if($line -match 'pairing key mismatch'){$pairStatus.Text='Key mismatch. Stop, copy the saved key into Sunbird, then start again.'}
}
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
function Stage-ThrowTemplate($t,[switch]$SessionStage){
    $data=[Windows.Forms.DataObject]::new()
    $data.SetData('UnicodeText',$false,$t.Text)
    $data.SetData('GPUI internal text hash',$false,[IO.MemoryStream]::new([byte[]]$t.Hash,$false))
    $data.SetData('GPUI internal metadata',$false,[IO.MemoryStream]::new([byte[]]$t.Meta,$false))
    [Windows.Forms.Clipboard]::SetDataObject($data,$true,5,50)
    $writtenSequence=[SnowballDesktop]::GetClipboardSequenceNumber()
    if($SessionStage){
        $script:stagedTemplate=$t
        $script:stagedSequence=$writtenSequence
    }
    $check=Get-ThrowTemplate
    if($check.Text -cne $t.Text -or $check.Decoded -cne $t.Decoded -or
       [Convert]::ToHexString($check.Hash) -cne [Convert]::ToHexString($t.Hash) -or
       [Convert]::ToBase64String($check.Meta) -cne [Convert]::ToBase64String($t.Meta) -or
       [SnowballDesktop]::GetClipboardSequenceNumber() -ne $writtenSequence){throw 'Template clipboard verification failed.'}
}

# Back up only formats we can restore faithfully. Never replace arbitrary
# files/images/custom data, or overwrite clipboard data copied later.
function Backup-Clipboard {
    $seq=[SnowballDesktop]::GetClipboardSequenceNumber()
    $data=[Windows.Forms.Clipboard]::GetDataObject()
    if($null -eq $data){return [pscustomobject]@{Kind='Empty';Sequence=$seq}}
    $formats=@($data.GetFormats($false))
    if($formats.Count -eq 0){return [pscustomobject]@{Kind='Empty';Sequence=$seq}}
    $allowed=@('UnicodeText','System.String','Text','Locale','OEMText','GPUI internal text hash','GPUI internal metadata')
    if(@($formats|Where-Object {$_ -cnotin $allowed}).Count -gt 0){throw 'Clipboard contains other data. Copy plain text or a complete Phoenix throw before Start.'}
    if($formats -contains 'GPUI internal text hash' -or $formats -contains 'GPUI internal metadata'){
        $t=Get-ThrowTemplate
        if([SnowballDesktop]::GetClipboardSequenceNumber() -ne $seq){throw 'Clipboard changed while reading.'}
        return [pscustomobject]@{Kind='Template';Template=$t;Sequence=$seq}
    }
    $text=$data.GetData('UnicodeText',$true)
    if($text -isnot [string]){throw 'Clipboard cannot be backed up safely. Copy plain text before Start.'}
    if([SnowballDesktop]::GetClipboardSequenceNumber() -ne $seq){throw 'Clipboard changed while reading.'}
    return [pscustomobject]@{Kind='Text';Text=$text;Sequence=$seq}
}
function Restore-Clipboard {
    try{
        if($null -eq $script:clipboardBackup -or $script:stagedSequence -eq 0){return}
        if([SnowballDesktop]::GetClipboardSequenceNumber() -ne $script:stagedSequence){
            Append-Log 'Clipboard changed after staging; leaving your new contents untouched.'
            return
        }
        # Re-read the exact payload as well as the sequence. Do not restore
        # over a clipboard update that happened during stage verification.
        $current=Get-ThrowTemplate
        if($current.Text -cne $script:stagedTemplate.Text -or
           [Convert]::ToHexString($current.Hash) -cne [Convert]::ToHexString($script:stagedTemplate.Hash) -or
           [Convert]::ToBase64String($current.Meta) -cne [Convert]::ToBase64String($script:stagedTemplate.Meta) -or
           [SnowballDesktop]::GetClipboardSequenceNumber() -ne $script:stagedSequence){
            Append-Log 'Staged clipboard no longer matches; leaving current contents untouched.'
            return
        }
        switch($script:clipboardBackup.Kind){
            'Empty' {[Windows.Forms.Clipboard]::Clear()}
            'Text' {if($script:clipboardBackup.Text.Length -eq 0){[Windows.Forms.Clipboard]::Clear()}else{[Windows.Forms.Clipboard]::SetText($script:clipboardBackup.Text)}}
            'Template' {Stage-ThrowTemplate $script:clipboardBackup.Template}
        }
        Append-Log 'Previous clipboard restored.'
    }catch{Append-Log 'Clipboard restoration failed; current contents left as-is where possible.'}
    finally{$script:clipboardBackup=$null;$script:stagedTemplate=$null;$script:stagedSequence=[uint32]0}
}
function Prepare-SessionClipboard($t){
    $script:clipboardBackup=Backup-Clipboard
    if([SnowballDesktop]::GetClipboardSequenceNumber() -ne $script:clipboardBackup.Sequence){throw 'Clipboard changed before staging.'}
    Stage-ThrowTemplate $t -SessionStage
}
function Set-Running([bool]$running) {
    $start.IsEnabled=-not $running
    $new.IsEnabled=-not $running
    $copy.IsEnabled=-not $running
    $stop.IsEnabled=$running
    $mode.IsEnabled=-not $running
    $templates.IsEnabled=(-not $running -and $mode.SelectedIndex -gt 0)
    foreach($c in @($import,$remove,$saveTemplates,$loadTemplates)){ $c.IsEnabled=-not $running }
    foreach($c in @($plan,$own,$target,$consent)){ $c.IsEnabled=(-not $running -and $mode.SelectedIndex -gt 0) }
    $gap.IsEnabled=(-not $running -and $mode.SelectedIndex -eq 1)
    $gap.Visibility=if($mode.SelectedIndex -eq 1){'Visible'}else{'Collapsed'}
    $gapLabel.Visibility=$gap.Visibility
    $actionsLabel.Text=if($mode.SelectedIndex -eq 2){'Step limit (1–16)'}else{'Actions (1–8)'}
    if($running){$state.Text='Running'}else{$state.Text='Idle'}
}
$mode.Add_SelectionChanged({
    if($mode.SelectedIndex -eq 2){$plan.Text='8'}elseif($mode.SelectedIndex -eq 1){$plan.Text='collect,throw'}
    Set-Running ($null -ne $script:worker)
})
$copy.Add_Click({
    try{
        [Windows.Forms.Clipboard]::SetText($script:pairingKey)
        $pairStatus.Text='Key copied. Paste into Sunbird plugin settings.'
        Append-Log 'Pairing key copied. No need to repeat unless it changes.'
    }catch{Append-Log 'Could not copy pairing key.'}
})
$new.Add_Click({
    if([Windows.MessageBox]::Show($form,'Rotate the pairing key? You will need to update Sunbird settings.','Rotate key','YesNo','Warning') -ne 'Yes'){return}
    $previous=$script:pairingKey
    $script:pairingKey=[guid]::NewGuid().ToString('N')
    try{
        Save-PairingKey
        $pairStatus.Text='Key rotated. Copy it into Sunbird before starting.'
        Append-Log 'Pairing key rotated.'
    }catch{
        $script:pairingKey=$previous
        Append-Log 'Key rotation could not be saved; previous key retained.'
    }
})
$clearLog.Add_Click({$log.Clear()})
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
$start.Add_Click({
    try {
        $argv=@('--bridge')
        $selectedTemplate=$null
        if($mode.SelectedIndex -gt 0) {
            if(-not $consent.IsChecked){throw 'Confirm authorized testing first.'}
            $isCycle=$mode.SelectedIndex -eq 2
            $actions=$plan.Text
            if($isCycle){
                [int]$steps=0
                if(-not [int]::TryParse($plan.Text,[ref]$steps) -or $steps -lt 1 -or $steps -gt 16){throw 'Cycle step limit must be 1–16.'}
                if($templates.SelectedIndex -le 0){throw 'Import and select a verified human test template.'}
                $actions='throw'
            }
            [int]$gapSeconds=5
            if(-not $isCycle -and (-not [int]::TryParse($gap.Text,[ref]$gapSeconds) -or $gapSeconds -lt 1 -or $gapSeconds -gt 60)){throw 'Gap must be 1–60 seconds.'}
            $argv=@('--run-plan',$actions,'--allow-submit','--capture-composer','--self-display',$own.Text,'--target-display',$target.Text,'--gap-seconds',[string]$gapSeconds)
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
        $info.Environment['SNOWBALL_BRIDGE_KEY']=$script:pairingKey
        if($null -ne $selectedTemplate){
            $info.Environment['SNOWBALL_TEMPLATE_TEXT']=$selectedTemplate.Text
            $info.Environment['SNOWBALL_TEMPLATE_HASH']=[Convert]::ToHexString($selectedTemplate.Hash)
            $info.Environment['SNOWBALL_TEMPLATE_METADATA']=$selectedTemplate.Decoded
        }
        foreach($a in $argv){$info.ArgumentList.Add($a)}
        $log.Clear()
        $inventory.Text='—';$coins.Text='—';$progress.Text='—'
        $label.Text='Detected after /stats'
        if($null -ne $selectedTemplate){
            Prepare-SessionClipboard $selectedTemplate
            Append-Log 'Template staged and verified. Do not copy other content during the session.'
        }
        $script:worker=[Diagnostics.Process]::Start($info)
        $script:stdout=$script:worker.StandardOutput.ReadLineAsync()
        $script:stderr=$script:worker.StandardError.ReadLineAsync()
        Set-Running $true
        if($null -ne $selectedTemplate){
            if($mode.SelectedIndex -eq 2){
                Append-Log 'Start the diagnostic stream in Sunbird, run /stats; if asked, run /upgrade without arguments. Focus the empty composer. Stop by changing foreground or Stop.'
            }else{
                Append-Log 'Start diagnostic stream, run /stats and focus the empty composer. Inspect pasted throw and press Enter manually.'
            }
        }else{
            Append-Log 'Start the diagnostic stream in Sunbird. For a test plan, manually request self /stats and focus the empty composer.'
        }
    } catch {
        Append-Log $_.Exception.Message
        if($null -eq $script:worker){Restore-Clipboard}
        else{
            try{if(-not $script:worker.HasExited){$script:worker.Kill()}}catch{}
            Set-Running $true
        }
    }
})
$stop.Add_Click({
    if($null -ne $script:worker -and -not $script:worker.HasExited){
        try{$script:worker.Kill()}catch{Append-Log 'Stop request failed; check the process.'}
    }
})
$timer=[Windows.Threading.DispatcherTimer]::new()
$timer.Interval=[TimeSpan]::FromMilliseconds(100)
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
            $exitCode=$script:worker.ExitCode
            $script:worker.Dispose()
            $script:worker=$null
            Restore-Clipboard
            $consent.IsChecked=$false
            Set-Running $false
            $state.Text=if($exitCode -eq 0){'Completed'}else{'Stopped'}
        }
    } catch { Append-Log $_.Exception.Message }
})
$form.Add_Closing({
    $timer.Stop()
    if($null -ne $script:worker){
        try{if(-not $script:worker.HasExited){$script:worker.Kill()}}catch{}
        try{[void]$script:worker.WaitForExit(2000)}catch{}
        if($script:worker.HasExited){Restore-Clipboard}
        $script:worker.Dispose()
    }else{Restore-Clipboard}
})
$mode.SelectedIndex=0
Set-Running $false
if($ValidateUi){
    $mode.SelectedIndex=2
    if($gap.Visibility -ne 'Collapsed' -or $plan.Text -ne '8' -or -not $templates.IsEnabled){throw 'Cycle UI state incorrect'}
    Set-Running $true
    if($start.IsEnabled -or -not $stop.IsEnabled -or $copy.IsEnabled){throw 'Running UI state incorrect'}
    Set-Running $false
    $mode.SelectedIndex=1
    if($gap.Visibility -ne 'Visible' -or -not $gap.IsEnabled){throw 'Explicit plan UI state incorrect'}
    $form.Measure([Windows.Size]::new(1060,790))
    $form.Arrange([Windows.Rect]::new(0,0,1060,790))
    $form.UpdateLayout()
    Write-Host 'WPF XAML, layout and mode state loaded successfully.'
    return
}
Initialize-PairingKey
if($dpiPrevious -eq [IntPtr]::Zero){Append-Log 'Per-monitor DPI context could not be set; Windows default scaling applies.'}
$timer.Start()
try{[void]$form.ShowDialog()}finally{$timer.Stop()}
