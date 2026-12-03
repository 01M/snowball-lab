using Avalonia.Controls;
using Avalonia.Interactivity;
using Avalonia.Threading;
using Snowball.Desktop.ViewModels;
using Snowball.Desktop.Services;

namespace Snowball.Desktop;

public partial class MainWindow : Window
{
    private readonly SessionViewModel model;
    private readonly DispatcherTimer timer;
    private bool closing;
    private readonly MotionPlayer motion = new();
    private readonly Dictionary<string, string> lastMetric = new();
    public MainWindow()
    {
        InitializeComponent();
        model = new SessionViewModel();
        try { Icon = DesktopIcon.Create(); }
        catch (Exception ex) { model.Report("Window icon unavailable: " + ex.GetType().Name); }
        DataContext = model;
        if (this.FindControl<TextBlock>("MotionStatus") is { } status) status.Text = MotionPolicy.Enabled ? "Motion on" : "Motion off";
        if (this.FindControl<Grid>("PageHost") is { } host) host.RenderTransform = new Avalonia.Media.TranslateTransform();
        Opened += (_, _) => model.UpdateScaling(RenderScaling);
        ScalingChanged += (_, _) => model.UpdateScaling(RenderScaling);
        timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(100) };
        timer.Tick += (_, _) =>
        {
            model.Drain();
        };
        // Drain only while a session owns the worker. Final drain happens in StartAsync.
        model.PropertyChanged += (_, e) =>
        {
            if (e.PropertyName == nameof(SessionViewModel.PageIndex) && this.FindControl<Grid>("PageHost") is { } page)
                motion.Page(page);
            if (MotionPolicy.Enabled)
            {
                (string? Name, string Value) metricInfo = e.PropertyName switch
                {
                    nameof(SessionViewModel.Inventory) => ("InventoryMetric", model.Inventory),
                    nameof(SessionViewModel.Coins) => ("CoinsMetric", model.Coins),
                    nameof(SessionViewModel.Cooldown) => ("CooldownMetric", model.Cooldown),
                    _ => (null, "")
                };
                if (metricInfo.Name is string metricName && metricInfo.Value != "—" &&
                    (!lastMetric.TryGetValue(metricName, out var previous) || previous != metricInfo.Value))
                {
                    lastMetric[metricName] = metricInfo.Value;
                    if (model.ShowOverview && this.FindControl<TextBlock>(metricName) is { } metric)
                        motion.Metric(metric);
                }
            }
            if (e.PropertyName == nameof(SessionViewModel.CanStop))
            {
                if (model.CanStop) { lastMetric.Clear(); timer.Start(); } else timer.Stop();
            }
            if (e.PropertyName is nameof(SessionViewModel.ShowActivity) or nameof(SessionViewModel.LogSummary) or nameof(SessionViewModel.FollowLog))
                FollowActivity();
        };
        Closing += OnWindowClosing;
        Closed += (_, _) => { timer.Stop(); motion.CancelAll(); model.SaveSettings(); };
    }
    private void FollowActivity()
    {
        if (model.FollowLog && model.ShowActivity &&
            this.FindControl<ListBox>("ActivityList") is { } list && model.VisibleLog.Count > 0)
            list.ScrollIntoView(model.VisibleLog.Count - 1);
    }
    private void CopyKey(object? sender, RoutedEventArgs e) => model.CopyKey();
    private void ImportTemplate(object? sender, RoutedEventArgs e) => model.ImportTemplate();
    private void RemoveTemplate(object? sender, RoutedEventArgs e) => model.RemoveTemplate();
    private void ManualPicker(object? sender, RoutedEventArgs e) => model.UseManualPicker();
    private void SaveSettings(object? sender, RoutedEventArgs e) => model.SaveSettings(true);
    private async void RotateKey(object? sender, RoutedEventArgs e)
    {
        if (!model.CanStart) return;
        var dialog = new Window
        {
            Title = "Rotate pairing key?", Width = 430, SizeToContent = SizeToContent.Height,
            CanResize = false, WindowStartupLocation = WindowStartupLocation.CenterOwner,
            Background = Avalonia.Media.Brush.Parse("#181F2B")
        };
        var cancel = new Button { Content = "Cancel", MinWidth = 90 };
        var rotate = new Button { Content = "Rotate key", MinWidth = 110 };
        rotate.Classes.Add("danger");
        cancel.Click += (_, _) => dialog.Close(false);
        rotate.Click += (_, _) => dialog.Close(true);
        var buttons = new StackPanel { Orientation = Avalonia.Layout.Orientation.Horizontal, Spacing = 8,
            HorizontalAlignment = Avalonia.Layout.HorizontalAlignment.Right };
        buttons.Children.Add(cancel); buttons.Children.Add(rotate);
        var body = new StackPanel { Margin = new Avalonia.Thickness(22), Spacing = 16 };
        body.Children.Add(new TextBlock { Text = "The existing key will stop working. You will need to update the Sunbird plugin settings.",
            TextWrapping = Avalonia.Media.TextWrapping.Wrap });
        body.Children.Add(buttons); dialog.Content = body;
        if (await dialog.ShowDialog<bool>(this)) model.Rotate();
    }
    private void CopyLog(object? sender, RoutedEventArgs e)
    {
        if (!model.CanStart || string.IsNullOrEmpty(model.FullLog)) return;
        try { System.Windows.Forms.Clipboard.SetText(model.FullLog); model.Report("Log copied."); }
        catch (Exception ex) { model.Report("Error: clipboard " + ex.GetType().Name); }
    }
    private async void StartSession(object? sender, RoutedEventArgs e) => await model.StartAsync(model.IsTest);
    private void StopSession(object? sender, RoutedEventArgs e) => model.Stop();
    private void ClearLog(object? sender, RoutedEventArgs e) => model.Clear();
    private async void OnWindowClosing(object? sender, WindowClosingEventArgs e)
    {
        if (!model.IsRunning) return;
        e.Cancel = true;
        if (closing) return;
        closing = true;
        model.Stop();
        // Keep the window alive until the owned worker has actually exited.
        if (await model.WaitStoppedAsync(TimeSpan.FromSeconds(5))) Close();
        else { closing = false; model.Report("Worker has not exited; retry Stop before closing."); }
    }
}
