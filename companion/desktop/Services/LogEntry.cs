using Avalonia.Media;
namespace Snowball.Desktop.Services;

public sealed record LogEntry(string Time, string Level, string Message)
{
    public IBrush Tone => Level switch
    {
        "ERROR" => Brushes.LightCoral,
        "WARN" => Brushes.SandyBrown,
        "EVENT" => Brushes.LightSkyBlue,
        _ => Brushes.LightSlateGray
    };
    internal static LogEntry Create(string message)
    {
        var level = message.StartsWith("Error:") || message.StartsWith("Worker:") || message.StartsWith("Session:") ? "ERROR" :
            message.StartsWith("Input suspended: ") || message.StartsWith("Passive receiver unavailable:") ||
            message.StartsWith("Rejected bridge request") || message.Contains("could not", StringComparison.OrdinalIgnoreCase) ||
            message.Contains("stale", StringComparison.OrdinalIgnoreCase) || message.StartsWith("Log queue overflow") ? "WARN" :
            message.StartsWith("#") || message.StartsWith("Step ") || message.StartsWith("Bridge ") ? "EVENT" : "INFO";
        return new(DateTime.Now.ToString("HH:mm:ss"), level, message);
    }
    public override string ToString() => $"[{Time}] [{Level}] {Message}";
}
