using System.Text.Json;
using System.Diagnostics;
using System.Globalization;

namespace Snowball.Desktop.Services;

// Fixed schema: no raw output, pairing keys, drafts, names, IDs,
// clipboard contents or command-line arguments are persisted.
internal sealed record SessionReport(
    int Version, DateTimeOffset StartedUtc, DateTimeOffset FinishedUtc,
    string Mode, string State, int? ExitCode, int? Expected, ulong Confirmed,
    ulong Hits, ulong Misses, ulong Collects, bool ObservationFault,
    bool CompletionFault, bool UserStopped, bool SawStats, bool SawShop,
    string? FirstInventory, string? FirstCoins, string? LastInventory,
    string? LastCoins, string? LastCooldown, string? LastBatch, string FailureKind,
    long SessionElapsedMs, ulong ResponseSamples, ulong? ResponseMinMs, double? ResponseMeanMs, ulong? ResponseMaxMs,
    ulong TrackerHits, ulong TrackerMisses, ulong TrackerCollects,
    ulong RecoveryStarted, ulong RecoverySettled, ulong RecoveryResynchronized, ulong RecoveryProbeTimeouts,
    ulong FocusPauses, ulong FocusResumes, ulong FocusDraftCleanups);

internal sealed class SessionReportStore(string directory)
{
    internal static SessionReportStore Default() => new(Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "SnowballLab", "Companion", "reports"));
    internal void Write(SessionReport report)
    {
        Directory.CreateDirectory(directory);
        var bytes = JsonSerializer.SerializeToUtf8Bytes(report, new JsonSerializerOptions { WriteIndented = true });
        WriteFile("last-session.json", bytes);
        if (report.State == "Error") WriteFile("last-error.json", bytes);
        if (report.State == "Delivery unknown") WriteFile("last-uncertain.json", bytes);
    }
    internal void WritePaused(SessionReport report)
    {
        Directory.CreateDirectory(directory);
        var bytes = JsonSerializer.SerializeToUtf8Bytes(report, new JsonSerializerOptions { WriteIndented = true });
        WriteFile("last-paused.json", bytes);
        if (report.State == "Delivery unknown") WriteFile("last-uncertain.json", bytes);
    }
    private void WriteFile(string name, byte[] bytes)
    {
        var temp = Path.Combine(directory, Guid.NewGuid().ToString("N") + ".tmp");
        try { File.WriteAllBytes(temp, bytes); File.Move(temp, Path.Combine(directory, name), true); }
        finally { if (File.Exists(temp)) File.Delete(temp); }
    }
}

internal sealed class SessionReportBuilder(DateTimeOffset started, string mode, int? expected)
{
    private Observation? first, last;
    private bool sawStats, sawShop;
    internal ulong TrackerHits { get; private set; }
    internal ulong TrackerMisses { get; private set; }
    internal ulong TrackerCollects { get; private set; }
    internal ulong TrackerEvents => TrackerHits + TrackerMisses + TrackerCollects;
    private readonly Stopwatch elapsed = Stopwatch.StartNew();
    private ulong samples, minimum = ulong.MaxValue, maximum;
    private double mean;
    private ulong recoveryStarted, recoverySettled, recoveryResynchronized, recoveryProbeTimeouts, focusPauses, focusResumes, focusDraftCleanups;
    internal void ObserveLine(string line)
    {
        switch (line)
        {
            case "Recovery started: original result unverified; gameplay input paused.": recoveryStarted++; break;
            case "Recovery settled: original result verified.": recoverySettled++; break;
            case "Recovery resynchronized: fresh stats verified; original result remains unverified.": recoveryResynchronized++; break;
            case "Recovery probe timed out: no gameplay input.": recoveryProbeTimeouts++; break;
            case "Focus pause: input suspended; return to the same empty composer.": focusPauses++; break;
            case "Focus resumed: same window and empty composer verified.": focusResumes++; break;
            case "Focus draft cleanup verified: empty composer.": focusDraftCleanups++; break;
        }
        const string prefix = "Observed response latency: ";
        const string suffix = " ms";
        if (!line.StartsWith(prefix, StringComparison.Ordinal) || !line.EndsWith(suffix, StringComparison.Ordinal) ||
            line.Length <= prefix.Length + suffix.Length ||
            !ulong.TryParse(line.AsSpan(prefix.Length, line.Length - prefix.Length - suffix.Length),
                NumberStyles.None, CultureInfo.InvariantCulture, out var value) || samples == ulong.MaxValue) return;
        samples++;
        minimum = Math.Min(minimum, value);
        maximum = Math.Max(maximum, value);
        mean += ((double)value - mean) / samples;
    }
    internal void Observe(Observation observation)
    {
        if (observation.Inventory == "—") return;
        first ??= observation;
        last = observation;
        // ObservationReader publishes one complete, sequence-checked frame.
        // Count observed gameplay events independently of local step completion.
        if (observation.Header.EndsWith(" event | observed | throw / hit", StringComparison.Ordinal)) TrackerHits++;
        if (observation.Header.EndsWith(" event | observed | throw / miss", StringComparison.Ordinal)) TrackerMisses++;
        if (observation.Header.EndsWith(" event | observed | collect / collected", StringComparison.Ordinal)) TrackerCollects++;
        if (observation.Header.EndsWith(" | stats / stats", StringComparison.Ordinal)) sawStats = true;
        if (observation.Header.EndsWith(" | upgrade / shop", StringComparison.Ordinal)) sawShop = true;
    }

    internal SessionReport Finish(string state, int? exitCode, SessionOutcome outcome, bool observationFault, string failureKind)
        => new(7, started, DateTimeOffset.UtcNow, mode, state, exitCode, expected,
            outcome.Confirmed, outcome.Hits, outcome.Misses, outcome.Collects,
            observationFault, outcome.Faulted, outcome.UserStopped, sawStats, sawShop,
            first?.Inventory, first?.Coins, last?.Inventory, last?.Coins, last?.Cooldown, last?.Batch, failureKind,
            elapsed.ElapsedMilliseconds, samples, samples == 0 ? null : minimum, samples == 0 ? null : mean, samples == 0 ? null : maximum,
            TrackerHits, TrackerMisses, TrackerCollects,
            recoveryStarted, recoverySettled, recoveryResynchronized, recoveryProbeTimeouts, focusPauses, focusResumes, focusDraftCleanups);
}
