using System.Runtime.InteropServices;

namespace Snowball.Desktop.Services;

// SPI_GETCLIENTAREAANIMATION is the Windows accessibility setting.
// Read once per process; changing it requires an app restart.
internal static class MotionPolicy
{
    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool SystemParametersInfo(uint action, uint parameter, out int value, uint flags);
    internal static bool Enabled { get; private set; } = Read();
    internal static void Disable() => Enabled = false;
    private static bool Read()
    {
        if (!OperatingSystem.IsWindows()) return false;
        try { return SystemParametersInfo(0x1042, 0, out var value, 0) && value != 0; }
        catch { return false; }
    }
}
