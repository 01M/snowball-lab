using System.Text.Json;

namespace Snowball.Desktop.Services;

// Fixed schema: no raw output, pairing keys, drafts, names, IDs,
// clipboard contents or command-line arguments are persisted.
internal sealed record SessionReport(
    int Version, DateTimeOffset StartedUtc, DateTimeOffset FinishedUtc,
    string Mode, string State, int? ExitCode, int? Expected, ulong Confirmed,
    ulong Hits, ulong Misses, ulong Collects, bool ObservationFault,
    bool CompletionFault, bool UserStopped, bool SawStats, bool SawShop,
    string? FirstInventory, string? FirstCoins, string? LastInventory,
    string? LastCoins, string? LastCooldown, string? LastBatch, string FailureKind);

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
    internal void Observe(Observation observation)
    {
        if (observation.Inventory == "—") return;
        first ??= observation;
        last = observation;
        if (observation.Header.EndsWith(" | stats / stats", StringComparison.Ordinal)) sawStats = true;
        if (observation.Header.EndsWith(" | upgrade / shop", StringComparison.Ordinal)) sawShop = true;
    }

    internal SessionReport Finish(string state, int? exitCode, SessionOutcome outcome, bool observationFault, string failureKind)
        => new(2, started, DateTimeOffset.UtcNow, mode, state, exitCode, expected,
            outcome.Confirmed, outcome.Hits, outcome.Misses, outcome.Collects,
            observationFault, outcome.Faulted, outcome.UserStopped, sawStats, sawShop,
            first?.Inventory, first?.Coins, last?.Inventory, last?.Coins, last?.Cooldown, last?.Batch, failureKind);
}
