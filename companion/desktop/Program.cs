using Avalonia;
using Snowball.Desktop.Services;

namespace Snowball.Desktop;

internal static class Program
{
    [STAThread]
    public static int Main(string[] args)
    {
        if (args.SequenceEqual(new[] { "--self-test" }))
            return SmokeTests.Run();
        // Prevent concurrent desktop instances from competing for local settings/clipboard.
        using var instance = new Mutex(true, @"Local\SnowballLab.Desktop", out var first);
        if (!first) return 2;
        return AppBuilder.Configure<App>().UsePlatformDetect()
            .StartWithClassicDesktopLifetime(args);
    }
}
