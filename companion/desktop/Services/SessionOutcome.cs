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
    internal bool InputSuspended { get; private set; }
    internal string? SuspensionReason { get; private set; }
    internal string SuspensionFailureKind => ReadinessFailureKind ?? "input_suspended";
    internal bool DeliveryUnverified => ReadinessFailureKind is "tracker_result_timeout" or "draft_clearance_timeout" or "bridge_recovery_exhausted";
    internal const string SuspensionPrefix = "Input suspended: ";
    internal const string PassiveReset = "Passive stream reset: waiting for fresh authenticated observations.";
    internal string? LastError { get; private set; }
    internal void RequestStop() => UserStopped = true;
    // Exact worker messages only. A focus stop can happen in flight;
    // it does not establish whether the last action reached the server.
    internal string? ReadinessFailureKind => LastError switch
    {
        "Error: Companion: cycle stopped: foreground changed" or
        "Error: Companion: foreground changed during template test" or
        "Error: Companion: setup query foreground changed" or
        "Error: Companion: foreground changed during setup" or
        "Error: Companion: foreground changed during readiness wait" or
        "Error: Companion: plan stopped: foreground changed" or
        "Error: Companion: plan stopped: foreground changed during read" or
        "Error: Companion: plan stopped: foreground changed during gap" => "foreground_changed",
        "Error: Companion: cycle stopped: composer focus lost" or
        "Error: Companion: template composer focus lost" or
        "Error: Companion: setup query composer focus lost" or
        "Error: Companion: plan stopped: composer focus lost while awaiting result" or
        "Error: Companion: plan stopped: composer focus lost during gap" or
        "Error: Companion: plan stopped: empty composer not focused at start" => "composer_focus_lost",
        "Error: Companion: template composer label changed" => "composer_label_changed",
        "Error: Companion: template composer read-only" => "composer_read_only",
        "Error: Companion: template composer text inconsistent" => "composer_text_inconsistent",
        "Error: Companion: cycle stopped: composer label changed" => "composer_label_changed",
        "Error: Companion: cycle stopped: composer read-only" => "composer_read_only",
        "Error: Companion: cycle stopped: composer contains text" => "composer_not_empty",
        "Error: Companion: cycle stopped: composer text inconsistent" => "composer_text_inconsistent",
        "Error: Companion: cycle stopped: slash suggestions visible" => "slash_suggestions_visible",
        "Error: Companion: cycle stopped: argument list visible" => "argument_list_visible",
        "Error: Companion: cycle snapshot unavailable" => "composer_snapshot_unavailable",
        "Error: Companion: Tracker result timed out; delivery may be unknown; no retry" or
        "Error: Companion: plan stopped: timeout in Finished; result may be unknown; no retry" => "tracker_result_timeout",
        "Error: Companion: template draft clearance timed out; delivery may be unknown; no retry" or
        "Error: Companion: plan stopped: timeout in AwaitClear; result may be unknown; no retry" => "draft_clearance_timeout",
        "Error: Companion: Bridge recovery exhausted; delivery unknown; stop and inspect plugin stream" => "bridge_recovery_exhausted",
        "Error: Companion: 0x80040201" => "uia_element_unavailable",
        "Error: Companion: clipboard sequence changed before template submission; no Enter" or
        "Error: Companion: clipboard changed during submit guard; no Enter" => "clipboard_sequence_changed",
        "Error: Companion: clipboard changed before template submission; no Enter" => "clipboard_unverified_legacy",
        "Error: Companion: clipboard sequence unavailable before template submission; no Enter" => "clipboard_sequence_unavailable",
        "Error: Companion: clipboard payload mismatch before template submission; no Enter" => "clipboard_payload_mismatch",
        "Error: Companion: clipboard payload unavailable before template submission; no Enter" => "clipboard_payload_unavailable",
        "Error: Companion: clipboard read busy before template submission; no Enter" => "clipboard_read_busy",
        _ => null
    };
    internal void Observe(string line)
    {
        if (expectedSteps is null && line.StartsWith(SuspensionPrefix, StringComparison.Ordinal))
        {
            if (InputSuspended) { Faulted = true; return; }
            InputSuspended = true;
            SuspensionReason = line[SuspensionPrefix.Length..];
            LastError = "Error: Companion: " + SuspensionReason;
            return;
        }
        // Keep the original suspension cause, even if passive transport fails.
        if (!InputSuspended && line.StartsWith("Error: ", StringComparison.Ordinal)) LastError = line;
        if (InputSuspended && (line.StartsWith("Step ", StringComparison.Ordinal) ||
            line.StartsWith("Plan finished:", StringComparison.Ordinal) || line.StartsWith("Cycle finished:", StringComparison.Ordinal)))
        { Faulted = true; return; }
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
            return ("Stopped", count + (InputSuspended
                ? "Stopped by user after passive observation. Original input suspension: " + SuspensionReason + ". No automatic retry."
                : "Stopped by user. No automatic retry; any in-flight result may be unknown."));
        if (InputSuspended)
            return (DeliveryUnverified ? "Delivery unknown" : "Error", count + "Passive receiver ended. Original input suspension: " + SuspensionReason + ". No automatic retry.");
        if (exitCode == 1 && (ReadinessFailureKind is "foreground_changed" or "composer_focus_lost"))
            return ("Focus lost", count + "Input stopped because the window or composer lost focus. Any in-flight result may be unknown. No automatic retry.");
        if (exitCode == 1 && (ReadinessFailureKind is "tracker_result_timeout" or "draft_clearance_timeout" or "bridge_recovery_exhausted"))
            return ("Delivery unknown", count + "The last action could not be verified. No automatic retry. Check the original interaction and obtain fresh observations before restarting.");
        if (exitCode != 0)
            return ("Error", count + (LastError ?? $"Worker exited: {exitCode}.") + " No automatic retry.");
        if (CompleteMarker)
            return ("Completed", count + (expectedSteps == 0 ? "Plugin ended the stream." : "All test steps confirmed."));
        return (expectedSteps == 0 ? "Stopped" : "Error", count + "Receiver exited without completion evidence. Start a fresh session.");
    }
}
