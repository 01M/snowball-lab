using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.CompilerServices;
using System.Text.RegularExpressions;
using Snowball.Desktop.Services;

namespace Snowball.Desktop.ViewModels;

public sealed class SessionViewModel : INotifyPropertyChanged
{
    private readonly PairingStore store = PairingStore.Default();
    private readonly DiagnosticWorker worker = new(Path.Combine(AppContext.BaseDirectory, "snowball-companion.exe"));
    private string key = PairingStore.Generate();
    private string state = "Idle", pairStatus = "", inventory = "—", coins = "—",
        cooldown = "—", counters = "No counters received", activity = "Ready to connect", log = "";
    private bool running;
    public event PropertyChangedEventHandler? PropertyChanged;
    private void Set<T>(ref T field, T value, [CallerMemberName] string? name = null)
    {
        if (EqualityComparer<T>.Default.Equals(field, value)) return;
        field = value; Changed(name);
    }
    private void Changed(string? name) => PropertyChanged?.Invoke(this, new(name));
    internal string Key => key;
    public string State { get => state; private set => Set(ref state, value); }
    public string PairStatus { get => pairStatus; private set => Set(ref pairStatus, value); }
    public string Inventory { get => inventory; private set => Set(ref inventory, value); }
    public string Coins { get => coins; private set => Set(ref coins, value); }
    public string Cooldown { get => cooldown; private set => Set(ref cooldown, value); }
    public string Counters { get => counters; private set => Set(ref counters, value); }
    public string Activity { get => activity; private set => Set(ref activity, value); }
    public string Log { get => log; private set => Set(ref log, value); }
    public string WorkerStatus => worker.Available ? "Native worker found · v3" : "Missing snowball-companion.exe next to this app";
    public bool CanStart => !running;
    public bool CanStop => running;
    internal bool IsRunning => running;
    private void SetRunning(bool value)
    {
        running = value; Changed(nameof(CanStart)); Changed(nameof(CanStop));
    }
    public SessionViewModel()
    {
        try
        {
            var existing = store.Read();
            if (existing is null)
            {
                store.Write(key, false);
                PairStatus = "New protected key. Copy into Sunbird once.";
            }
            else { key = existing; PairStatus = "Saved protected key. Reuse in Sunbird."; }
        }
        catch
        {
            PairStatus = "Key file unavailable; copy this session key. Existing file preserved.";
        }
    }
    internal void KeyCopied() { PairStatus = "Key copied. Paste into Sunbird settings."; Report("Pairing key copied."); }
    internal void Rotate()
    {
        if (running) return;
        var next = PairingStore.Generate();
        try { store.Write(next, true); key = next; PairStatus = "Key rotated. Update Sunbird before starting."; }
        catch { Report("Key rotation failed; previous key retained."); }
    }
    internal async Task StartAsync()
    {
        if (running) return;
        if (!worker.Available) { Report(WorkerStatus); return; }
        Clear(); Inventory = Coins = Cooldown = "—"; Counters = "Waiting for observation";
        SetRunning(true); State = "Connecting";
        try
        {
            var exitCode = await worker.RunAsync(key);
            while (Drain()) { }
            State = exitCode == 0 ? "Completed" : "Stopped";
            Report($"Worker exited: {exitCode}. Stop the plugin stream before restarting.");
        }
        catch (Exception ex) { State = "Error"; Report("Worker: " + ex.GetType().Name); }
        finally { SetRunning(false); }
    }
    internal void Stop()
    {
        if (!running) return;
        State = "Stopping";
        try { worker.Stop(); }
        catch (Exception ex) { Report("Stop failed: " + ex.GetType().Name); }
    }
    internal async Task<bool> WaitStoppedAsync(TimeSpan timeout)
    {
        var elapsed = Stopwatch.StartNew();
        while (running && elapsed.Elapsed < timeout) await Task.Delay(50);
        return !running;
    }
    internal bool Drain()
    {
        var lines = worker.Drain().ToArray();
        if (lines.Length == 0) return false;
        foreach (var line in lines) Observe(line);
        var text = Log + string.Join(Environment.NewLine, lines.Select(Stamp)) + Environment.NewLine;
        Log = text.Length > 80000 ? text[^50000..] : text;
        return true;
    }
    internal void Clear() => Log = "";
    internal void Report(string line)
    {
        Activity = line;
        var text = Log + Stamp(line) + Environment.NewLine;
        Log = text.Length > 80000 ? text[^50000..] : text;
    }
    private static string Stamp(string line) => $"[{DateTime.Now:HH:mm:ss}] {line}";
    private void Observe(string line)
    {
        if (line.StartsWith("Bridge v3 listening")) { State = "Listening"; Activity = line; }
        if (line.StartsWith("#")) { State = "Receiving"; Activity = line; }
        if (line.Contains(" end |")) { Inventory = Coins = Cooldown = "—"; Counters = "Stream ended"; }
        if (line.StartsWith("inventory: unavailable")) { Inventory = Coins = Cooldown = "—"; }
        var inv = Regex.Match(line, @"^inventory: (\d+/\d+) \| coins: (\d+)$");
        if (inv.Success) { Inventory = inv.Groups[1].Value; Coins = inv.Groups[2].Value; Cooldown = "—"; }
        var time = Regex.Match(line, @"^collect cooldown: (\d+)s \| refill threshold: (\d+)$");
        if (time.Success) Cooldown = time.Groups[1].Value + "s";
        if (line.StartsWith("accepted:")) Counters = line;
        if (line.StartsWith("Rejected bridge request") || line.StartsWith("Error:")) Activity = line;
        if (line.Contains("pairing key mismatch")) PairStatus = "Key mismatch. Stop, copy the key and update Sunbird.";
        if (line.Contains("No snapshot for 60s")) { State = "Idle stream"; Activity = line; }
        if (line.Contains("Bridge ended") || line.Contains("Bridge session stopped")) { State = "Ending"; Activity = line; }
    }
}
