using Avalonia;
using Snowball.Desktop.Services;

namespace Snowball.Desktop;

internal static class Program
{
    [STAThread]
    public static int Main(string[] args)
    {
        if (args.Length == 2 && args[0] == "--self-test-child")
        {
            // Inert child: signal managed startup with a private named event.
            // No GUI, clipboard, socket or ordinary exit during the test window.
            using var ready = EventWaitHandle.OpenExisting(args[1]);
            ready.Set();
            Thread.Sleep(TimeSpan.FromSeconds(60));
            return 123;
        }
        if (args.SequenceEqual(new[] { "--self-test" }))
            return SmokeTests.Run();
        // Prevent concurrent desktop instances from competing for local settings/clipboard.
        using var instance = new Mutex(true, @"Local\SnowballLab.Desktop", out var first);
        if (!first) return 2;
        return AppBuilder.Configure<App>().UsePlatformDetect()
            .StartWithClassicDesktopLifetime(args);
    }
}
