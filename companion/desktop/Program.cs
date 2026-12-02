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
        return AppBuilder.Configure<App>().UsePlatformDetect()
            .StartWithClassicDesktopLifetime(args);
    }
}
