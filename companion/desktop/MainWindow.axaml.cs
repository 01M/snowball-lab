using Avalonia.Controls;
using Avalonia.Interactivity;
using Avalonia.Threading;
using Snowball.Desktop.ViewModels;

namespace Snowball.Desktop;

public partial class MainWindow : Window
{
    private readonly SessionViewModel model;
    private readonly DispatcherTimer timer;
    private bool closing;
    public MainWindow()
    {
        InitializeComponent();
        model = new SessionViewModel();
        DataContext = model;
        Opened += (_, _) => model.UpdateScaling(RenderScaling);
        ScalingChanged += (_, _) => model.UpdateScaling(RenderScaling);
        timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(100) };
        timer.Tick += (_, _) =>
        {
            if (model.Drain() && model.FollowLog && this.FindControl<TextBox>("LogBox") is { } logBox &&
                logBox.IsEffectivelyVisible && logBox.SelectionStart == logBox.SelectionEnd)
                logBox.CaretIndex = logBox.Text?.Length ?? 0;
        };
        timer.Start();
        Closing += OnWindowClosing;
        Closed += (_, _) => { timer.Stop(); model.SaveSettings(); };
    }
    private void CopyKey(object? sender, RoutedEventArgs e) => model.CopyKey();
    private void ImportTemplate(object? sender, RoutedEventArgs e) => model.ImportTemplate();
    private void RemoveTemplate(object? sender, RoutedEventArgs e) => model.RemoveTemplate();
    private void ManualPicker(object? sender, RoutedEventArgs e) => model.UseManualPicker();
    private void SaveSettings(object? sender, RoutedEventArgs e) => model.SaveSettings(true);
    private void RotateKey(object? sender, RoutedEventArgs e) => model.Rotate();
    private async void StartSession(object? sender, RoutedEventArgs e) => await model.StartAsync();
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
