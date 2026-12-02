using Avalonia.Controls;
namespace Snowball.Desktop;
internal static class DesktopIcon
{
    internal static WindowIcon Create()
    {
        using var resource = typeof(DesktopIcon).Assembly.GetManifestResourceStream("Snowball.Desktop.IconData")
            ?? throw new InvalidDataException("Icon resource missing.");
        using var reader = new StreamReader(resource);
        using var stream = new MemoryStream(Convert.FromBase64String(reader.ReadToEnd().Trim()));
        return new WindowIcon(stream);
    }
}
