using System.Net;
using System.Net.Sockets;

namespace Snowball.Desktop.Services;

internal static class SessionPreflight
{
    // Bind only; no connection, data transmission, process termination,
    // or guarantee that the port will still be free when the worker starts.
    internal static void CheckPort(int port = 48761)
    {
        try
        {
            using var socket = new Socket(AddressFamily.InterNetwork, SocketType.Stream, ProtocolType.Tcp);
            socket.ExclusiveAddressUse = true;
            socket.Bind(new IPEndPoint(IPAddress.Loopback, port));
        }
        catch (SocketException ex)
        {
            throw new InvalidDataException($"Local Bridge port {port} is unavailable ({ex.SocketErrorCode}). Stop the previous receiver or check local port usage.");
        }
    }

    internal static ThrowTemplate? SoleMatchingTemplate(IReadOnlyList<ThrowTemplate> templates, string target)
    {
        if (templates.Count != 1) return null;
        var template = templates[0];
        // Never replace a different configured target.
        return string.IsNullOrWhiteSpace(target) ||
            string.Equals(target.Trim().TrimStart('@'), template.Display, StringComparison.OrdinalIgnoreCase)
            ? template : null;
    }
}
