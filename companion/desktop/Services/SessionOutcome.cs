using System.Globalization;
using System.Text.RegularExpressions;

namespace Snowball.Desktop.Services;

// Exit status alone is not evidence that an authorized test finished.
internal sealed class SessionOutcome(int? expectedSteps)
{
    internal ulong Confirmed { get; private set; }
    internal ulong Hits { get; private set; }
    internal ulong Misses { get; private set; }
    internal ulong Collects { get; private set; }
    internal string ResultCounts => $"Hits {Hits} · Misses {Misses} · Collects {Collects}";
    internal bool Faulted { get; private set; }
    internal bool CompleteMarker { get; private set; }
    internal bool UserStopped { get; private set; }
    internal string? LastError { get; private set; }
    internal void RequestStop() => UserStopped = true;
    // Exact worker messages from the idle readiness check, never from an
    // in-flight send. Keep integrity faults and unexpected errors distinct.
    internal string? ReadinessFailureKind => LastError switch
    {
        "Error: Companion: cycle stopped: foreground changed" => "foreground_changed",
        "Error: Companion: cycle stopped: composer focus lost" => "composer_focus_lost",
        "Error: Companion: cycle stopped: composer label changed" => "composer_label_changed",
        "Error: Companion: cycle stopped: composer read-only" => "composer_read_only",
        "Error: Companion: cycle stopped: composer contains text" => "composer_not_empty",
        "Error: Companion: cycle stopped: composer text inconsistent" => "composer_text_inconsistent",
        "Error: Companion: cycle stopped: slash suggestions visible" => "slash_suggestions_visible",
        "Error: Companion: cycle stopped: argument list visible" => "argument_list_visible",
        "Error: Companion: cycle snapshot unavailable" => "composer_snapshot_unavailable",
        _ => null
    };
    internal void Observe(string line)
    {
        if (line.StartsWith("Error: ", StringComparison.Ordinal)) LastError = line;
        // A broken sequence cannot be repaired by subsequent log lines.
        // Preserve the last confirmed prefix for the diagnostic report.
        if (Faulted) return;
        if (line.StartsWith("Step ", StringComparison.Ordinal))
        {
            var step = Regex.Match(line, @"\AStep ([0-9]+)/([0-9]+|unlimited): matching Tracker event observed \((hit|miss|collected)\)\z");
            var totalMatches = expectedSteps is int limit
                ? limit > 0 && int.TryParse(step.Groups[2].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var total) && total == limit
                : step.Groups[2].Value == "unlimited";
            if (!step.Success || !totalMatches ||
                !ulong.TryParse(step.Groups[1].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var n) ||
                Confirmed == ulong.MaxValue || n != Confirmed + 1 ||
                (expectedSteps is int expected && n > (ulong)expected) || CompleteMarker)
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
                expectedSteps is not int expected || expected <= 0 || count != expected ||
                Confirmed != (ulong)expected || CompleteMarker)
                Faulted = true;
            else CompleteMarker = true;
        }
        if (line.StartsWith("Bridge ended by plugin.", StringComparison.Ordinal) && expectedSteps == 0)
        {
            if (CompleteMarker || !Regex.IsMatch(line, @"\ABridge ended by plugin\. Rejected requests: [0-9]+\z"))
                Faulted = true;
            else CompleteMarker = true;
        }
    }
    internal (string State, string Summary) Finish(int exitCode, bool observationsFaulted)
    {
        var count = expectedSteps is null ? $"Confirmed {Confirmed} steps. {ResultCounts}. " :
            expectedSteps > 0 ? $"Confirmed {Confirmed}/{expectedSteps} steps. {ResultCounts}. " : "";
        if (observationsFaulted || Faulted)
            return ("Error", count + "Observation or completion evidence is incomplete. Start a fresh session.");
        if (UserStopped)
            return ("Stopped", count + "Stopped by user. No automatic retry; any in-flight result may be unknown.");
        if (exitCode == 1 && (ReadinessFailureKind is "foreground_changed" or "composer_focus_lost"))
            return ("Focus lost", count + "Input stopped because the window or composer lost focus. No automatic retry.");
        if (exitCode != 0)
            return ("Error", count + (LastError ?? $"Worker exited: {exitCode}.") + " No automatic retry.");
        if (CompleteMarker)
            return ("Completed", count + (expectedSteps == 0 ? "Plugin ended the stream." : "All test steps confirmed."));
        return (expectedSteps == 0 ? "Stopped" : "Error", count + "Receiver exited without completion evidence. Start a fresh session.");
    }
}
