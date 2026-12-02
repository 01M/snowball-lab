using Avalonia;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Markup.Xaml;
using Avalonia.Markup.Xaml.Styling;
using Snowball.Desktop.Services;

namespace Snowball.Desktop;

public partial class App : Application
{
    public override void Initialize()
    {
        AvaloniaXamlLoader.Load(this);
        if (MotionPolicy.Enabled)
        {
            try
            {
                var motion = new StyleInclude(new Uri("avares://Snowball.Desktop/"))
                {
                    Source = new Uri("avares://Snowball.Desktop/Motion.axaml")
                };
                _ = motion.Loaded;
                Styles.Add(motion);
            }
            catch (Exception ex)
            {
                MotionPolicy.Disable();
                System.Diagnostics.Debug.WriteLine("Motion styles unavailable: " + ex.GetType().Name);
            }
        }
    }
    public override void OnFrameworkInitializationCompleted()
    {
        if (ApplicationLifetime is IClassicDesktopStyleApplicationLifetime desktop)
            desktop.MainWindow = new MainWindow();
        base.OnFrameworkInitializationCompleted();
    }
}
