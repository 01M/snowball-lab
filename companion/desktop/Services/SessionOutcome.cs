using System.Globalization;
using System.Text.RegularExpressions;

namespace Snowball.Desktop.Services;

// Exit status alone is not evidence that an authorized test finished.
internal sealed class SessionOutcome(int expectedSteps)
{
    internal int Confirmed { get; private set; }
    internal int Hits { get; private set; }
    internal int Misses { get; private set; }
    internal int Collects { get; private set; }
    internal string ResultCounts => $"Hits {Hits} · Misses {Misses} · Collects {Collects}";
    internal bool Faulted { get; private set; }
    internal bool CompleteMarker { get; private set; }
    internal bool UserStopped { get; private set; }
    internal string? LastError { get; private set; }
    internal void RequestStop() => UserStopped = true;
    internal void Observe(string line)
    {
        if (line.StartsWith("Error: ", StringComparison.Ordinal)) LastError = line;
        if (line.StartsWith("Step ", StringComparison.Ordinal))
        {
            var step = Regex.Match(line, @"\AStep ([0-9]+)/([0-9]+): matching Tracker event observed \((hit|miss|collected)\)\z");
            if (!step.Success ||
                !int.TryParse(step.Groups[1].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var n) ||
                !int.TryParse(step.Groups[2].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var total) ||
                expectedSteps == 0 || total != expectedSteps || n != Confirmed + 1 || n > total || CompleteMarker)
            { Faulted = true; return; }
            Confirmed = n;
            switch (step.Groups[3].Value)
            {
                case "hit": Hits++; break;
                case "miss": Misses++; break;
                case "collected": Collects++; break;
            }
        }
        if (line.StartsWith("Plan finished:", StringComparison.Ordinal) || line.StartsWith("Cycle finished:", StringComparison.Ordinal))
        {
            var marker = Regex.Match(line, @"\A(?:Plan|Cycle) finished: all ([0-9]+) steps matched observed outcomes\.");
            if (!marker.Success || !int.TryParse(marker.Groups[1].Value, out var count) ||
                count != expectedSteps || expectedSteps == 0 || Confirmed != expectedSteps || CompleteMarker)
                Faulted = true;
            else CompleteMarker = true;
        }
        if (line.StartsWith("Bridge ended by plugin.", StringComparison.Ordinal) && expectedSteps == 0)
            CompleteMarker = true;
    }
    internal (string State, string Summary) Finish(int exitCode, bool observationsFaulted)
    {
        var count = expectedSteps > 0 ? $"Confirmed {Confirmed}/{expectedSteps} steps. {ResultCounts}. " : "";
        if (observationsFaulted || Faulted)
            return ("Error", count + "Observation or completion evidence is incomplete. Start a fresh session.");
        if (UserStopped)
            return ("Stopped", count + "Stopped by user. No automatic retry; any in-flight result may be unknown.");
        if (exitCode != 0)
            return ("Error", count + (LastError ?? $"Worker exited: {exitCode}.") + " No automatic retry.");
        if (CompleteMarker)
            return ("Completed", count + (expectedSteps == 0 ? "Plugin ended the stream." : "All test steps confirmed."));
        return (expectedSteps == 0 ? "Stopped" : "Error", count + "Receiver exited without completion evidence. Start a fresh session.");
    }
}
