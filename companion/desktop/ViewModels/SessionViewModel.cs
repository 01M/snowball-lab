using System.ComponentModel;
using System.Collections.ObjectModel;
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
        cooldown = "—", counters = "No counters received", activity = "Ready to connect";
    private bool running, finalizing, settingsWritable = true;
    private string bridgeStatus = "Not connected";
    public string BridgeStatus { get => bridgeStatus; private set => Set(ref bridgeStatus, value); }
    public string DiskLogStatus => worker.LogStatus;
    private readonly SettingsStore settingsStore = SettingsStore.Default();
    private int modeIndex;
    private string own = "", target = "", actions = "collect,throw", steps = "8", gap = "5";
    private string composerPrefix = TestChannels.DefaultPrefix;
    private int testChannelIndex;
    private ThrowTemplate? selectedTemplate;
    private string progress = "—", channel = "Not bound", batch = "—";
    private readonly ObservationHistory history = new();
    private readonly ObservationReader observationReader = new();
    private SessionOutcome? sessionOutcome;
    private TemplateClipboard.Lease? activeLease;
    private Task? pauseCleanup;
    private Observation? lastObserved;
    private bool metricsHistorical;
    public bool MetricsHistorical => metricsHistorical;
    private void SetMetricsHistorical(bool value)
    {
        Set(ref metricsHistorical, value, nameof(MetricsHistorical));
        Changed(nameof(PageSubtitle));
    }
    private SessionReportBuilder? reportBuilder;
    private double inventoryPercent, progressPercent;
    private bool followLog = true;
    private int pageIndex, logFilter;
    private readonly List<LogEntry> logEntries = [];
    public ObservableCollection<LogEntry> VisibleLog { get; } = new();
    public string[] LogFilters { get; } = ["All entries", "Events", "Warnings", "Errors"];
    public int LogFilter
    {
        get => logFilter;
        set
        {
            if (value is < 0 or > 3 || value == logFilter) return;
            Set(ref logFilter, value); RefilterLog();
        }
    }
    private bool Matches(LogEntry entry) => LogFilter switch
    {
        1 => entry.Level == "EVENT", 2 => entry.Level == "WARN", 3 => entry.Level == "ERROR", _ => true
    };
    private void RefilterLog()
    {
        VisibleLog.Clear();
        foreach (var entry in logEntries.Where(Matches)) VisibleLog.Add(entry);
        LogChanged();
    }
    private void AddLog(string line)
    {
        if (logEntries.Count == 800)
        {
            var first = logEntries[0]; logEntries.RemoveAt(0);
            if (Matches(first) && VisibleLog.Count > 0) VisibleLog.RemoveAt(0);
        }
        var entry = LogEntry.Create(line); logEntries.Add(entry);
        if (Matches(entry)) VisibleLog.Add(entry);
    }
    internal string FullLog => string.Join(Environment.NewLine, logEntries);
    public bool CanCopyLog => !running && HasLog;
    public bool HasLog => logEntries.Count > 0;
    public bool HasVisibleLog => VisibleLog.Count > 0;
    public string LogSummary => $"{VisibleLog.Count} of {logEntries.Count} entries";
    public string LogEmptyTitle => HasLog ? "No matching entries" : "No activity yet";
    public string LogEmptyHint => HasLog ? "Choose another filter to view the remaining entries." : "Receiver output will appear here when a session starts.";
    private void LogChanged()
    {
        Changed(nameof(HasLog)); Changed(nameof(HasVisibleLog)); Changed(nameof(LogSummary));
        Changed(nameof(LogEmptyTitle)); Changed(nameof(LogEmptyHint)); Changed(nameof(CanCopyLog));
    }
    public int PageIndex
    {
        get => pageIndex;
        set
        {
            if (value is < 0 or > 4 || value == pageIndex) return;
            Set(ref pageIndex, value);
            foreach (var name in new[] { nameof(PageTitle), nameof(PageSubtitle), nameof(ShowOverview),
                nameof(ShowSession), nameof(ShowTemplates), nameof(ShowActivity), nameof(ShowConnection) }) Changed(name);
        }
    }
    public bool ShowOverview => PageIndex == 0;
    public bool ShowSession => PageIndex == 1;
    public bool ShowTemplates => PageIndex == 2;
    public bool ShowActivity => PageIndex == 3;
    public bool ShowConnection => PageIndex == 4;
    public string PageTitle => new[] { "Overview", "Session", "Templates", "Activity", "Connection" }[PageIndex];
    public string PageSubtitle => PageIndex == 0 && MetricsHistorical
        ? "Last observed values · session ended · not live"
        : new[] { "Observed game state and session status", "Configure a local session", "Manage saved GPUI drafts", "Review local receiver output", "Manage the protected pairing key" }[PageIndex];
    public string CurrentMode => Modes[ModeIndex];
    public bool HasTemplates => Templates.Count > 0;
    public bool HasSelectedTemplate => SelectedTemplate is not null;
    private string displayScaling = "DPI —";
    public string DisplayScaling { get => displayScaling; private set => Set(ref displayScaling, value); }
    internal void UpdateScaling(double scale) => DisplayScaling = $"DPI {scale * 100:0}%";
    public bool FollowLog { get => followLog; set => Set(ref followLog, value); }
    public double InventoryPercent { get => inventoryPercent; private set => Set(ref inventoryPercent, value); }
    public double ProgressPercent { get => progressPercent; private set => Set(ref progressPercent, value); }
    public double?[] InventoryHistory { get; private set; } = [];
    public double?[] CoinHistory { get; private set; } = [];
    public bool HasHistory { get; private set; }
    public string CoinRange { get; private set; } = "Awaiting observation";
    public string ConnectionDetail => State switch
    {
        "Listening" => "Waiting for plugin stream",
        "Receiving" => "Tracker observations received",
        "Idle stream" => "Observation may be stale",
        "Connecting" => "Starting local receiver",
        "Stopping" => "Stopping local process",
        "Completed" or "Stopped" => "Local receiver stopped",
        "Focus lost" => "Input stopped; no automatic restart",
        "Awaiting late result" => "Waiting for original response; no new input",
        "Monitoring only" => sessionOutcome?.SuspensionReason is { } reason
            ? "Input suspended: " + reason + ". Passive observation only."
            : "Input suspended; passive observations only. Stop to start a new session.",
        "Recovering" => "Waiting for service; gameplay paused",
        "Paused" => "Return to the same empty composer",
        "Delivery unknown" => "Result unverified; check original interaction",
        "Error" => "Check session activity",
        "Ending" => "Plugin stream ending",
        _ => "Local receiver offline"
    };
    public Avalonia.Media.IBrush StateBrush => new Avalonia.Media.SolidColorBrush(Avalonia.Media.Color.Parse(State switch
    {
        "Receiving" => "#6FD9B0", "Error" => "#F2A5A9", "Idle stream" or "Stopping" or "Focus lost" or "Awaiting late result" or "Delivery unknown" or "Recovering" or "Paused" or "Monitoring only" => "#EDBD79",
        "Listening" or "Connecting" => "#82D6FA", _ => "#8491A7"
    }));
    private void HistoryChanged()
    {
        InventoryHistory = history.Inventory; CoinHistory = history.Coins;
        HasHistory = InventoryHistory.Any(v => v.HasValue);
        double lo = double.PositiveInfinity, hi = double.NegativeInfinity;
        foreach (var value in CoinHistory) if (value is double n) { lo = Math.Min(lo, n); hi = Math.Max(hi, n); }
        CoinRange = double.IsFinite(lo) ? $"{lo:0}–{hi:0} coins" : "Awaiting observation";
        Changed(nameof(InventoryHistory)); Changed(nameof(CoinHistory)); Changed(nameof(HasHistory)); Changed(nameof(CoinRange));
    }
    public string[] Modes { get; } = ["Diagnostic stream", "Explicit test plan", "Bounded cooldown test cycle", "Unlimited test cycle"];
    public ObservableCollection<ThrowTemplate> Templates { get; } = new();
    public int ModeIndex
    {
        get => modeIndex;
        set
        {
            if (running || value is < 0 or > 3 || value == modeIndex) return;
            Set(ref modeIndex, value);
            Changed(nameof(IsTest)); Changed(nameof(IsCycle)); Changed(nameof(IsBoundedCycle)); Changed(nameof(IsUnlimited)); Changed(nameof(ShowFiniteProgress)); Changed(nameof(IsPlan)); Changed(nameof(CurrentMode)); Changed(nameof(StartLabel));
        }
    }
    public bool IsTest => ModeIndex > 0;
    public bool IsBoundedCycle => ModeIndex == 2;
    public bool IsUnlimited => ModeIndex == 3;
    public bool IsCycle => IsBoundedCycle || IsUnlimited;
    public bool ShowFiniteProgress => !IsUnlimited;
    public bool IsPlan => ModeIndex == 1;
    public string[] TestChannelNames { get; } = ["#" + TestChannels.First, "#" + TestChannels.Second];
    public int TestChannelIndex
    {
        get => testChannelIndex;
        set
        {
            if (running || value is < 0 or > 1 || value == testChannelIndex) return;
            Set(ref testChannelIndex, value);
            Changed(nameof(Composer));
            SaveSettings();
        }
    }
    public string Composer => TestChannels.Label(composerPrefix, TestChannelIndex);
    public string StartLabel => IsTest ? "Start authorized test" : "Start session";
    public string Own { get => own; set { if (running || own == (value ?? "")) return; Set(ref own, value ?? ""); } }
    public string Target { get => target; set { if (running || target == (value ?? "")) return; Set(ref target, value ?? ""); } }
    public string Actions { get => actions; set { if (running || actions == (value ?? "")) return; Set(ref actions, value ?? ""); } }
    public string Steps { get => steps; set { if (running || steps == (value ?? "")) return; Set(ref steps, value ?? ""); } }
    public string Gap { get => gap; set { if (running || gap == (value ?? "")) return; Set(ref gap, value ?? ""); } }
    public ThrowTemplate? SelectedTemplate
    {
        get => selectedTemplate;
        set
        {
            if (running || ReferenceEquals(selectedTemplate, value)) return;
            if (value is not null && !Templates.Contains(value)) return;
            Set(ref selectedTemplate, value);
            if (value is not null) Target = value.Display;
            Changed(nameof(TemplateStatus)); Changed(nameof(HasSelectedTemplate));
        }
    }
    public string TemplateStatus => SelectedTemplate is null ? "No template selected · manual picker in explicit plan" :
        "Selected: @" + SelectedTemplate.Display;
    public string Progress { get => progress; private set => Set(ref progress, value); }
    public string Channel { get => channel; private set => Set(ref channel, value); }
    public string Batch { get => batch; private set { Set(ref batch, value); Changed(nameof(RefillThreshold)); Changed(nameof(RefillDetail)); } }
    public string RefillThreshold => RefillDisplay(Inventory, Batch).Threshold;
    public string RefillDetail => RefillDisplay(Inventory, Batch).Detail;
    internal static (string Threshold, string Detail) RefillDisplay(string inventory, string batch)
    {
        var parts = inventory.Split('/');
        if (parts.Length != 2 || !uint.TryParse(parts[0], out var balls) || !uint.TryParse(parts[1], out var capacity) ||
            !uint.TryParse(batch, out var yieldCount) || capacity == 0 || yieldCount == 0 || balls > capacity)
            return ("—", "Waiting for validated inventory and yield.");
        var threshold = capacity - Math.Min(capacity, yieldCount);
        var detail = balls > threshold ? $"Spend {balls - threshold} more for a full refill." :
            "Enough room for full refill · cooldown still applies.";
        return ($"{threshold}/{capacity}", detail);
    }
    public event PropertyChangedEventHandler? PropertyChanged;
    private void Set<T>(ref T field, T value, [CallerMemberName] string? name = null)
    {
        if (EqualityComparer<T>.Default.Equals(field, value)) return;
        field = value; Changed(name);
    }
    private void Changed(string? name) => PropertyChanged?.Invoke(this, new(name));
    internal string Key => key;
    public string State
    {
        get => state;
        private set { if (state == value) return; Set(ref state, value); Changed(nameof(ConnectionDetail)); Changed(nameof(StateBrush)); }
    }
    public string PairStatus { get => pairStatus; private set => Set(ref pairStatus, value); }
    public string Inventory { get => inventory; private set { Set(ref inventory, value); Changed(nameof(RefillThreshold)); Changed(nameof(RefillDetail)); } }
    public string Coins { get => coins; private set => Set(ref coins, value); }
    public string Cooldown { get => cooldown; private set => Set(ref cooldown, value); }
    public string Counters { get => counters; private set => Set(ref counters, value); }
    public string Activity { get => activity; private set => Set(ref activity, value); }
    public string WorkerStatus => worker.Available ? "Native worker found · v3" : "Missing snowball-companion.exe next to this app";
    public bool CanStart => !running;
    public bool CanStop => running && !finalizing;
    internal bool IsRunning => running;
    private void SetRunning(bool value)
    {
        running = value; Changed(nameof(CanStart)); Changed(nameof(CanStop)); Changed(nameof(CanCopyLog));
    }
    public SessionViewModel()
    {
        Templates.CollectionChanged += (_, _) => Changed(nameof(HasTemplates));
        try
        {
            var pairing = store.ReadOrCreate(key);
            key = pairing.Key;
            PairStatus = pairing.Created ? "New protected key. Copy into Sunbird once." : "Saved protected key. Reuse in Sunbird.";
        }
        catch
        {
            PairStatus = "Key file unavailable; copy this session key. Existing file preserved.";
        }
        try
        {
            var s = settingsStore.Read();
            var loaded = SettingsStore.Validate(s);
            ModeIndex = s.Mode; Own = s.Own; Target = s.Target;
            (composerPrefix, testChannelIndex) = TestChannels.Restore(s.Composer);
            Changed(nameof(TestChannelIndex)); Changed(nameof(Composer));
            Actions = s.Actions; Steps = s.Steps; Gap = s.Gap;
            foreach (var t in loaded) Templates.Add(t);
            SelectedTemplate = loaded.FirstOrDefault(t => t.Id.ToString(System.Globalization.CultureInfo.InvariantCulture) == s.SelectedId);
            Target = s.Target;
            if (IsCycle && SelectedTemplate is null && SessionPreflight.SoleMatchingTemplate(loaded, Target) is { } sole)
                SelectedTemplate = sole;
        }
        catch
        {
            settingsWritable = false;
            Report("Saved settings could not be validated. Existing file preserved; changes are session-only.");
        }
    }
    internal void SaveSettings(bool announce = false)
    {
        if (!settingsWritable) { if (announce) Report("Settings are session-only; existing file preserved."); return; }
        try
        {
            settingsStore.Write(new DesktopSettings(1, ModeIndex, Own, Target, Actions, Steps, Gap,
                SelectedTemplate?.Id.ToString(System.Globalization.CultureInfo.InvariantCulture), Templates.Select(t => new StoredTemplate(t.Text, t.Hash, t.Metadata)).ToArray(), Composer));
            if (announce) Report("Settings saved locally.");
        }
        catch { Report("Settings could not be saved; changes remain in memory."); }
    }
    internal void ImportTemplate()
    {
        if (running) return;
        try
        {
            var t = TemplateClipboard.Read();
            var existing = Templates.FirstOrDefault(x => x.Id == t.Id);
            if (existing is not null) { SelectedTemplate = existing; Report("Participant already imported; selected existing template."); SaveSettings(); return; }
            if (Templates.Count >= 16) throw new InvalidDataException("Template library limit: 16.");
            Templates.Add(t); SelectedTemplate = t;
            if (string.IsNullOrWhiteSpace(Target)) Target = t.Display;
            Report("Template imported. Confirm the visible participant before the next test."); SaveSettings();
        }
        catch (Exception ex) { Report(ex is InvalidDataException ? ex.Message : "Template import failed: " + ex.GetType().Name); }
    }
    internal void RemoveTemplate()
    {
        if (running || SelectedTemplate is null) return;
        Templates.Remove(SelectedTemplate);
        SelectedTemplate = null;
        Report("Selected template removed.");
        SaveSettings();
    }
    internal void UseManualPicker() { if (!running) { SelectedTemplate = null; SaveSettings(); } }
    internal void CopyKey()
    {
        if (running) return;
        try { TemplateClipboard.CopyKey(key); KeyCopied(); }
        catch (Exception ex) { Report("Clipboard: " + ex.GetType().Name); }
    }
    internal void KeyCopied() { PairStatus = "Key copied. Paste into Sunbird settings."; Report("Pairing key copied."); }
    internal void Rotate()
    {
        if (running) return;
        var next = PairingStore.Generate();
        try { store.Write(next, true); key = next; PairStatus = "Key rotated. Update Sunbird before starting."; }
        catch { Report("Key rotation failed; previous key retained."); }
    }
    internal async Task StartAsync(bool authorizedTestStart)
    {
        if (running) return;
        if (!worker.Available) { State = "Error"; Report("Error: " + WorkerStatus); return; }
        SessionRequest request;
        try
        {
            if (!PairingStore.Valid(key)) throw new InvalidDataException("Pairing key invalid.");
            request = SessionRequest.Create(ModeIndex, Actions, Steps, Own, Target, Gap, SelectedTemplate, authorizedTestStart, Composer);
            SessionPreflight.CheckPort();
        }
        catch (Exception ex) { State = "Error"; Report("Error: " + (ex is InvalidDataException ? ex.Message : "Preflight failed: " + ex.GetType().Name)); return; }
        Clear(); observationReader.Reset(); history.Reset(); HistoryChanged();
        var outcome = new SessionOutcome(request.ExpectedSteps);
        sessionOutcome = outcome;
        reportBuilder = new SessionReportBuilder(DateTimeOffset.UtcNow, CurrentMode, request.ExpectedSteps);
        int? exitCode = null;
        string failureKind = "none";
        lastObserved = null;
        SetMetricsHistorical(false);
        InventoryPercent = ProgressPercent = 0;
        Inventory = Coins = Cooldown = Batch = Progress = "—"; Channel = "Not bound"; Counters = "Waiting for observation";
        finalizing = false;
        SetRunning(true); State = "Connecting"; BridgeStatus = "Waiting for stream";
        activeLease = null;
        pauseCleanup = null;
        try
        {
            SaveSettings();
            failureKind = "clipboard_stage";
            if (request.Template is { } template)
            {
                activeLease = TemplateClipboard.Lease.Stage(template);
                if (activeLease.OriginalCannotBeRestored)
                    Report("Unsupported original clipboard contents replaced by saved template; no backup available.");
                Report("Template staged. Do not copy other content during the session.");
            }
            failureKind = "worker_start_or_run";
            Report(IsTest ? "Start plugin stream, close its panel, then focus the authorized empty composer. Setup queries run once."
                : "Start or leave the plugin diagnostic stream running. If no observation arrives, use Send Tracker snapshot in the plugin.");
            exitCode = await worker.RunAsync(key, request);
            failureKind = "none";
            while (Drain()) { }
            var result = outcome.Finish(exitCode.Value, observationReader.Faulted || observationReader.HasIncompleteFrame);
            if (result.State is "Focus lost" or "Delivery unknown") failureKind = outcome.ReadinessFailureKind ?? "worker_exit";
            if (result.State == "Error") failureKind = observationReader.Faulted || observationReader.HasIncompleteFrame ? "observation_integrity" : outcome.Faulted ? "completion_integrity" : exitCode != 0 ? outcome.ReadinessFailureKind ?? "worker_exit" : "missing_completion";
            if (outcome.InputSuspended && failureKind == "none") failureKind = outcome.SuspensionFailureKind;
            State = result.State;
            var evidence = reportBuilder is { } builder && request.ExpectedSteps != 0 && builder.TrackerEvents != outcome.Confirmed
                ? $" Tracker observed {builder.TrackerEvents} gameplay events; {outcome.Confirmed} steps fully confirmed."
                : "";
            var restartHint = request.ExpectedSteps == 0
                ? "A still-live v3 publisher can reconnect in diagnostic mode with the same key; otherwise start a fresh plugin stream."
                : "Stop the plugin stream before restarting.";
            Report($"Worker exited: {exitCode}. {result.Summary}{evidence} {restartHint}");
        }
        catch (Exception ex) { while (Drain()) { } if (failureKind == "none") failureKind = "session_exception"; State = "Error"; Report(ex is InvalidDataException ? ex.Message : "Session: " + ex.GetType().Name); }
        finally
        {
            finalizing = true;
            Changed(nameof(CanStop));
            // Display only the last complete observation from this session.
            // Historical data is not live and never feeds the worker.
            if (lastObserved is { } last)
            {
                Inventory = last.Inventory; Coins = last.Coins;
                InventoryPercent = last.Percent; Cooldown = last.Cooldown; Batch = last.Batch;
                SetMetricsHistorical(true);
            }
            else InvalidateObservation();
            if (history.Gap()) HistoryChanged();
            try
            {
                if (pauseCleanup is not null) await pauseCleanup;
                await SessionCleanup.RunAsync(
                    activeLease is null ? null : activeLease.RestoreAsync,
                    () =>
                    {
                        if (reportBuilder is not { } builder) throw new InvalidOperationException("Report builder missing.");
                        SessionReportStore.Default().Write(builder.Finish(State, exitCode, outcome,
                            observationReader.Faulted || observationReader.HasIncompleteFrame, failureKind));
                    },
                    AddLog);
                LogChanged();
            }
            finally
            {
                reportBuilder = null;
                activeLease = null;
                pauseCleanup = null;
                BridgeStatus = BridgeStatus == "Observation lost" ? "Disconnected · observation lost" : "Disconnected";
                Changed(nameof(DiskLogStatus));
                SetRunning(false);
                finalizing = false;
            }
        }
    }
    internal void Stop()
    {
        if (!CanStop || !worker.IsRunning) return;
        sessionOutcome?.RequestStop();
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
    private async Task ReleaseSuspendedClipboardAsync()
    {
        var lease = activeLease;
        activeLease = null;
        if (lease is null) return;
        try { Report(await lease.RestoreAsync()); }
        catch (Exception ex) { Report("Could not finish clipboard restoration: " + ex.GetType().Name); }
    }
    internal bool Drain()
    {
        var lines = worker.Drain().ToArray();
        if (lines.Length == 0) return false;
        bool graphChanged = false;
        foreach (var line in lines)
        {
            var completionWasFaulted = sessionOutcome?.Faulted == true;
            var wasFaulted = observationReader.Faulted;
            var wasSuspended = sessionOutcome?.InputSuspended == true;
            sessionOutcome?.Observe(line);
            reportBuilder?.ObserveLine(line);
            if (!wasSuspended && sessionOutcome is { InputSuspended: true } suspended)
            {
                if (!suspended.UserStopped) State = "Monitoring only";
                Activity = line;
                InvalidateObservation();
                graphChanged |= history.Gap();
                // Persist the confirmed prefix immediately, not hours later
                // when the passive receiver is stopped by the user.
                try
                {
                    if (reportBuilder is { } builder)
                        SessionReportStore.Default().WritePaused(builder.Finish(
                            suspended.DeliveryUnverified ? "Delivery unknown" : "Monitoring only", null, suspended,
                            observationReader.Faulted, suspended.SuspensionFailureKind));
                }
                catch (Exception ex) { AddLog("Could not save pause summary: " + ex.GetType().Name); }
                pauseCleanup = ReleaseSuspendedClipboardAsync();
            }
            if (line == SessionOutcome.PassiveReset && sessionOutcome?.InputSuspended == true &&
                !observationReader.Faulted && !sessionOutcome.Faulted)
            {
                if (observationReader.HasIncompleteFrame)
                    observationReader.Fault();
                else
                {
                    observationReader.Reset();
                    graphChanged |= history.BeginStream();
                    InvalidateObservation();
                    lastObserved = null;
                    BridgeStatus = "Waiting for fresh stream";
                }
            }
            if (!completionWasFaulted && sessionOutcome?.Faulted == true)
            {
                State = "Error";
                Report("Error: completion evidence is inconsistent. Stopping receiver.");
                try { worker.Stop(); }
                catch (Exception ex) { Report("Error: stop failed: " + ex.GetType().Name); }
            }
            var observation = observationReader.Read(line);
            if (!wasFaulted && observationReader.Faulted)
            {
                InvalidateObservation();
                graphChanged |= history.Gap();
                State = "Error";
                Report("Error: incomplete observation stream. Stopping receiver; restart to restore live metrics.");
                // Do not continue a session whose displayed evidence is lost.
                try { worker.Stop(); }
                catch (Exception ex) { Report("Error: stop failed: " + ex.GetType().Name); }
            }
            if (observation is not null)
            {
                reportBuilder?.Observe(observation);
                ApplyObservation(observation);
                graphChanged |= history.Observe(observation.Header);
                if (observation.Inventory != "—")
                    graphChanged |= history.Observe($"inventory: {observation.Inventory} | coins: {observation.Coins}");
                else graphChanged |= history.Gap();
            }
            if (line.StartsWith("No snapshot for 60s") || line.Contains("Bridge recovery exhausted")) graphChanged |= history.Gap();
            Observe(line);
        }
        if (graphChanged) HistoryChanged();
        foreach (var line in lines) AddLog(line);
        LogChanged();
        Changed(nameof(DiskLogStatus));
        return true;
    }
    internal void Clear() { logEntries.Clear(); VisibleLog.Clear(); LogChanged(); }
    internal void Report(string line)
    {
        Activity = line;
        AddLog(line);
        LogChanged();
    }

    private void InvalidateObservation()
    {
        Inventory = Coins = Cooldown = Batch = "—";
        InventoryPercent = 0;
    }
    private void ApplyObservation(Observation observation)
    {
        if (observation.Inventory != "—" && !observationReader.Faulted && sessionOutcome?.Faulted != true)
            lastObserved = observation;
        BridgeStatus = observation.Counters == "Stream ended" ? "Stream ended" : "Observation received";
        Inventory = observation.Inventory; Coins = observation.Coins;
        InventoryPercent = observation.Percent; Cooldown = observation.Cooldown; Batch = observation.Batch;
        Counters = observation.Counters;
        if (sessionOutcome?.InputSuspended == true)
        {
            if (State != "Stopping") State = "Monitoring only";
        }
        else State = observation.Counters == "Stream ended" ? "Ending" :
            (State is "Recovering" or "Paused" or "Awaiting late result") ? State : observation.Inventory == "—" ? "Idle stream" : "Receiving";
        Activity = observation.Header;
    }
    private void Observe(string line)
    {
        if (sessionOutcome?.InputSuspended == true)
        {
            if (sessionOutcome.Faulted || observationReader.Faulted) return;
            if (State != "Stopping") State = "Monitoring only";
            if (line == SessionOutcome.PassiveReset || line.StartsWith("Bridge v3 listening"))
            { BridgeStatus = "Waiting for fresh stream"; Activity = line; }
            if (line.StartsWith("Passive receiver unavailable:") || line.Contains("No snapshot for 60s"))
            { BridgeStatus = "Observation lost"; InvalidateObservation(); Activity = line; }
            if (line.StartsWith("Passive stream ended") || line.StartsWith("Bridge ended"))
            { BridgeStatus = "Stream ended"; InvalidateObservation(); Activity = line; }
            if (line.StartsWith("Rejected bridge request")) { BridgeStatus = "Request rejected · awaiting evidence"; Activity = line; }
            if (line.Contains("pairing key mismatch")) PairStatus = "Key mismatch. Stop, copy the key and update Sunbird.";
            return;
        }
        if (line.StartsWith("Bridge v3 listening")) { State = "Listening"; Activity = line; }
        if (line.StartsWith("Bound composer: ")) Channel = line["Bound composer: ".Length..];
        if (sessionOutcome?.Faulted == true || observationReader.Faulted) return;
        var step = Regex.Match(line, @"^Step (\d+)/(\d+|unlimited): matching Tracker");
        if (step.Success && sessionOutcome is { } outcome)
        {
            Progress = step.Groups[2].Value == "unlimited" ? step.Groups[1].Value + " confirmed" :
                step.Groups[1].Value + " / " + step.Groups[2].Value;
            if (int.TryParse(step.Groups[2].Value, out var total) && total > 0)
                ProgressPercent = Math.Clamp(outcome.Confirmed * 100.0 / total, 0, 100);
        }
        if (line.StartsWith("Setup query:") || line.StartsWith("Bridge start observed") || line.StartsWith("phase: ") || line.StartsWith("Fresh stats") || line.StartsWith("Validated shop") || line.StartsWith("Plan step") ||
            line.StartsWith("Cycle waiting") || line.StartsWith("Cycle timing") || line.StartsWith("Step "))
            Activity = line;
        if (line.StartsWith("Rejected bridge request") || line.StartsWith("Error:")) Activity = line;
        if (line.StartsWith("Rejected bridge request")) BridgeStatus = "Request rejected · awaiting evidence";
        if (line.StartsWith("No snapshot for 60s") || line.Contains("Bridge recovery exhausted")) BridgeStatus = "Observation lost";
        if (line.Contains("pairing key mismatch")) PairStatus = "Key mismatch. Stop, copy the key and update Sunbird.";
        if (line.StartsWith("Focus pause:", StringComparison.Ordinal))
        {
            State = "Paused"; Activity = line;
        }
        if (line == "Focus resumed: same window and empty composer verified.")
        {
            State = "Receiving"; Activity = line;
        }
        if (line == "Recovery started: original result unverified; gameplay input paused." ||
            line.StartsWith("Recovery waiting:", StringComparison.Ordinal) ||
            line.StartsWith("Recovery probe:", StringComparison.Ordinal) ||
            line == "Recovery probe timed out: no gameplay input.")
        {
            State = "Recovering"; Activity = line;
            InvalidateObservation();
        }
        if (line.StartsWith("Recovery settled:", StringComparison.Ordinal) ||
            line.StartsWith("Recovery resynchronized:", StringComparison.Ordinal))
        {
            State = "Receiving"; Activity = line;
            if (lastObserved is { } fresh) ApplyObservation(fresh);
        }
        if (line == "Awaiting late Tracker result: no further input; delivery unknown.")
        {
            InvalidateObservation();
            State = "Awaiting late result"; Activity = line;
        }
        if (line == "Late Tracker result verified; original action settled.")
        {
            State = "Receiving"; Activity = line;
        }
        if (line.Contains("No snapshot for 60s"))
        {
            InvalidateObservation();
            State = observationReader.Faulted ? "Error" : (State is "Awaiting late result" or "Recovering" or "Paused") ? State : "Idle stream";
            if (State is not ("Awaiting late result" or "Recovering" or "Paused")) Activity = line;
        }
        if (line.Contains("Bridge ended") || line.Contains("Bridge session stopped")) { State = observationReader.Faulted ? "Error" : "Ending"; Activity = line; }
    }
}
