using System.Security.Cryptography;
using System.Text;

namespace Snowball.Desktop.Services;

internal static class SmokeTests
{
    internal static int Run()
    {
        var dir = Path.Combine(Path.GetTempPath(), "snowball-desktop-test-" + Guid.NewGuid().ToString("N"));
        try
        {
            Directory.CreateDirectory(dir);
            var file = Path.Combine(dir, "key.dpapi");
            var store = new PairingStore(file);
            var key = PairingStore.Generate();
            if (store.Read() is not null || !PairingStore.Valid(key)) return 1;
            store.Write(key, false);
            if (store.Read() != key || File.ReadAllText(file).Contains(key)) return 2;
            var next = PairingStore.Generate();
            store.Write(next, true);
            if (store.Read() != next) return 3;
            // Validate interop encoding without touching the actual profile.
            File.WriteAllText(file, Convert.ToHexString(ProtectedData.Protect(
                Encoding.Unicode.GetBytes(key), null, DataProtectionScope.CurrentUser)));
            if (store.Read() != key) return 4;
            var template = ThrowTemplate.Parse("/throw target:@Example", new byte[8],
                Encoding.Unicode.GetBytes("mana-rich-text:/throw target:<@123456789012345678>\0"));
            var settingsPath = Path.Combine(dir, "settings.dpapi");
            var settings = new SettingsStore(settingsPath);
            var s = DesktopSettings.Default with { Mode = 2, Own = "Self", Target = "Example", SelectedId = template.Id.ToString(System.Globalization.CultureInfo.InvariantCulture),
                Templates = [new(template.Text, template.Hash, template.Metadata)] };
            settings.Write(s);
            var loaded = SettingsStore.Validate(settings.Read());
            if (loaded.Length != 1 || !loaded[0].SamePayload(template)) return 6;
            try { SettingsStore.Validate(s with { SelectedId = "999" }); return 13; }
            catch (InvalidDataException) { }
            if (Encoding.UTF8.GetString(File.ReadAllBytes(settingsPath)).Contains(template.Text)) return 7;
            var diagnostic = SessionRequest.Create(0, "", "", "", "", "", null, false);
            if (!diagnostic.Arguments.SequenceEqual(new[] { "--bridge" })) return 8;
            try { SessionRequest.Create(2, "", "65", "Self", "Example", "", template, true, "Write to #fixture"); return 9; }
            catch (InvalidDataException) { }
            try { SessionRequest.Create(2, "", "8", "Self", "Example", "", template, false, "Write to #fixture"); return 10; }
            catch (InvalidDataException) { }
            var plan = SessionRequest.Create(2, "", "8", "Self", "Example", "", template, true, "Write to #fixture");
            if (!plan.Arguments.Contains("--cycle-steps") || !plan.Arguments.Contains("--clipboard-template")) return 11;
            try { ThrowTemplate.Parse("/throw target:@bad@label", new byte[8], template.MetaBytes); return 12; }
            catch (InvalidDataException) { }
            var h = new ObservationHistory();
            if (h.Observe("inventory: 2/20 | coins: 100")) return 14;
            h.Observe("#1 start | observed | none / none");
            if (!h.Observe("inventory: 20/20 | coins: 351") || h.Inventory.Single() != 100) return 15;
            h.Observe("#2 event | observed | throw / hit");
            h.Observe("inventory: 19/20 | coins: 361");
            if (h.Inventory[^1] != 95 || h.Coins[^1] != 361) return 16;
            h.Observe("#3 snapshot | stale | none / none");
            if (h.Coins[^1] is not null) return 17;
            h.Observe("#4 event | observed | stats / stats");
            h.Observe("inventory: 18/20 | coins: 361");
            if (h.Coins[^2] is not null || h.Inventory[^1] != 90) return 18;
            for (int i = 5; i < 140; i++)
            {
                h.Observe($"#{i} snapshot | observed | none / none");
                h.Observe("inventory: 1/20 | coins: 361");
            }
            if (h.Inventory.Length != ObservationHistory.Limit) return 19;
            h.Reset();
            if (h.Coins.Length != 0) return 20;
            if (LogEntry.Create("Error: fixture").Level != "ERROR" ||
                LogEntry.Create("#1 start | observed | none / none").Level != "EVENT" ||
                LogEntry.Create("Rejected bridge request #1: fixture").Level != "WARN") return 21;
            using var iconResource = typeof(Snowball.Desktop.DesktopIcon).Assembly.GetManifestResourceStream("Snowball.Desktop.IconData");
            if (iconResource is null) return 22;
            using var iconReader = new StreamReader(iconResource);
            var icon = Convert.FromBase64String(iconReader.ReadToEnd().Trim());
            if (icon.Length != 4286 || icon[2] != 1 || icon[4] != 1 || icon[6] != 32 || icon[7] != 32 ||
                BitConverter.ToUInt32(icon, 14) + 22 != icon.Length) return 23;
            var reader = new ObservationReader();
            if (reader.Read("#1 start | observed | none / none") is not null ||
                reader.Read("inventory: 18/20 | coins: 424") is not null ||
                reader.Read("collect cooldown: 18s | refill threshold: 6") is not null) return 24;
            var current = reader.Read("accepted: 1 | rejected: 0 | cooldowns: 0 | duplicates: 0");
            if (current is null || current.Inventory != "18/20" || current.Batch != "6" || current.Percent != 90) return 25;
            reader.Read("#2 event | observed | stats / stats");
            reader.Read("inventory: 18/20 | coins: 424");
            current = reader.Read("accepted: 2 | rejected: 0 | cooldowns: 0 | duplicates: 0");
            if (current is null || current.Cooldown != "—" || current.Batch != "—") return 26;
            reader.Read("#3 snapshot | stale | none / none");
            reader.Read("inventory: unavailable");
            current = reader.Read("accepted: 2 | rejected: 0 | cooldowns: 0 | duplicates: 0");
            if (current is null || current.Inventory != "—") return 27;
            current = reader.Read("#4 end | missing | none / none");
            if (current?.Counters != "Stream ended") return 28;
            reader.Reset();
            reader.Read("#1 start | observed | none / none");
            reader.Read("inventory: 18/20 | coins: 424");
            reader.Read("#2 event | observed | stats / stats");
            if (!reader.Faulted || reader.Read("accepted: 2 | rejected: 0 | cooldowns: 0 | duplicates: 0") is not null) return 29;
            reader.Reset();
            reader.Read("#1 start | observed | none / none");
            reader.Read("Log queue overflow: 2 lines omitted.");
            if (!reader.Faulted) return 30;
            reader.Reset();
            reader.Read("#1 start | observed | none / none");
            reader.Read("inventory: 21/20 | coins: 424");
            if (!reader.Faulted) return 31;
            reader.Reset();
            reader.Read("#2 event | observed | stats / stats");
            if (!reader.Faulted) return 32;
            reader.Reset();
            reader.Read("#1 start | observed | none / none");
            reader.Read("inventory: 18/20 | coins: 424");
            reader.Read("collect cooldown: 0s | refill threshold: 6");
            if (!reader.Faulted) return 33;
            // Pure bounded queue stress, no child process or clipboard.
            var queue = new DiagnosticWorker(Path.Combine(dir,"unused.exe"));
            for (int i = 0; i < 1100; i++) queue.Enqueue("fixture");
            var drained = new List<string>();
            for (int i = 0; i < 10; i++) drained.AddRange(queue.Drain());
            if (drained.Count != 1025 || drained[0] != "Log queue overflow: 76 lines omitted." ||
                drained.Skip(1).Any(s => s != "fixture") || queue.Drain().Any()) return 34;
            var collectOnly = SessionRequest.Create(1, "collect", "", "", "", "5", template, true, "Write to #fixture");
            if (collectOnly.Template is not null || collectOnly.ExpectedSteps != 1 ||
                collectOnly.Arguments.Contains("--clipboard-template") || collectOnly.Arguments.Contains("--confirm-target")) return 35;
            var outcome = new SessionOutcome(2);
            outcome.Observe("Step 1/2: matching Tracker event observed (collected)");
            if (outcome.Finish(0, false).State != "Error") return 36;
            outcome.Observe("Step 2/2: matching Tracker event observed (hit)");
            outcome.Observe("Plan finished: all 2 steps matched observed outcomes. No further input.");
            if (outcome.Finish(0, false).State != "Completed" || outcome.Finish(0, true).State != "Error") return 37;
            var stopped = new SessionOutcome(2);
            stopped.RequestStop();
            if (stopped.Finish(1, false).State != "Stopped") return 38;
            var bad = new SessionOutcome(2);
            bad.Observe("Step 2/2: matching Tracker event observed (hit)");
            if (bad.Finish(0, false).State != "Error" || !bad.Faulted) return 39;
            var stream = new SessionOutcome(0);
            if (stream.Finish(0, false).State != "Stopped") return 40;
            stream.Observe("Bridge ended by plugin. Rejected requests: 0");
            if (stream.Finish(0, false).State != "Completed") return 41;
            // A job-close exit code is not part of the Windows API contract.
            // Prove the child actually reached its inert wait, was alive in the
            // configured job, and exited only after we close the job handle.
            var eventName = @"Local\SnowballLab.SelfTest." + Guid.NewGuid().ToString("N");
            using (var ready = new EventWaitHandle(false, EventResetMode.ManualReset, eventName))
            using (var job = new OwnedWorkerJob())
            using (var child = new System.Diagnostics.Process())
            {
                child.StartInfo = new System.Diagnostics.ProcessStartInfo(
                    Environment.ProcessPath ?? throw new InvalidOperationException("Missing executable path"))
                    { UseShellExecute = false, CreateNoWindow = true };
                child.StartInfo.ArgumentList.Add("--self-test-child");
                child.StartInfo.ArgumentList.Add(eventName);
                if (!child.Start()) return 42;
                try
                {
                    job.Attach(child);
                    if (!ready.WaitOne(TimeSpan.FromSeconds(15)) || child.HasExited)
                    {
                        Console.Error.WriteLine("Job self-test: child did not reach its live ready state.");
                        return 59;
                    }
                    if (!job.Contains(child))
                    {
                        Console.Error.WriteLine("Job self-test: child is not a member of its owned job.");
                        return 60;
                    }
                    job.Dispose();
                    if (!child.WaitForExit(10000))
                    {
                        Console.Error.WriteLine("Job self-test: child still running 10 seconds after closing job.");
                        return 43;
                    }
                    if (child.ExitCode == 123)
                    {
                        Console.Error.WriteLine("Job self-test: child reached its normal timeout instead of being terminated.");
                        return 61;
                    }
                    Console.WriteLine($"Job self-test: live member terminated on job close; exit code {child.ExitCode}.");
                }
                finally
                {
                    if (!child.HasExited) { child.Kill(); child.WaitForExit(); }
                }
            }
            if (outcome.Hits != 1 || outcome.Misses != 0 || outcome.Collects != 1 ||
                !outcome.Finish(0, false).Summary.Contains("Hits 1")) return 44;
            var attempts = 0;
            var recovered = ClipboardRecovery.RunAsync(() => ++attempts == 1 ? RestoreResult.Busy : RestoreResult.Restored,
                () => Task.CompletedTask).GetAwaiter().GetResult();
            if (recovered != RestoreResult.Restored || attempts != 2) return 45;
            attempts = 0;
            recovered = ClipboardRecovery.RunAsync(() => ++attempts == 1 ? RestoreResult.Busy : RestoreResult.Changed,
                () => Task.CompletedTask).GetAwaiter().GetResult();
            if (recovered != RestoreResult.Changed || attempts != 2) return 46;
            attempts = 0;
            recovered = ClipboardRecovery.RunAsync(() => { attempts++; return RestoreResult.Failed; },
                () => Task.CompletedTask).GetAwaiter().GetResult();
            if (recovered != RestoreResult.Failed || attempts != 1) return 47;
            attempts = 0;
            recovered = ClipboardRecovery.RunAsync(() => { attempts++; return RestoreResult.Busy; },
                () => Task.CompletedTask).GetAwaiter().GetResult();
            if (recovered != RestoreResult.Busy || attempts != 3) return 48;
            var automaticTiming = SessionRequest.Create(2, "", "8", "Self", "Example", "unused", template, true, "Write to #fixture");
            if (automaticTiming.Arguments.Contains("--gap-seconds") || !automaticTiming.Arguments.Contains("--auto-setup") || automaticTiming.ExpectedSteps != 8) return 49;
            var explicitTiming = SessionRequest.Create(1, "collect", "", "", "", "7", null, true, "Write to #fixture");
            var gapIndex = Array.IndexOf(explicitTiming.Arguments, "--gap-seconds");
            if (gapIndex < 0 || explicitTiming.Arguments[gapIndex + 1] != "7") return 50;
            try { SessionRequest.Create(1, "collect", "", "", "", "5", null, true); return 51; }
            catch (InvalidDataException) { }
            var labelIndex = Array.IndexOf(explicitTiming.Arguments, "--test-composer");
            if (labelIndex < 0 || explicitTiming.Arguments[labelIndex + 1] != "Write to #fixture" ||
                explicitTiming.Arguments.Contains("--capture-composer")) return 52;
            settings.Write(s with { Composer = "Write to #fixture" });
            if (settings.Read().Composer != "Write to #fixture") return 53;
            var (defaultPrefix, defaultIndex) = TestChannels.Restore(null);
            if (defaultIndex != 0 || defaultPrefix != "Написать #") return 105;
            foreach (var prefix in new[] { defaultPrefix, "Message #", "Write to #" })
            {
                for (int i = 0; i < 2; i++)
                {
                    var selected = TestChannels.Label(prefix, i);
                    if (selected != prefix + (i == 0 ? "⛄-snowball-bot" : "☃\uFE0F-snowball-bot-2")) return 106;
                    settings.Write(s with { Composer = selected });
                    var (restored, index) = TestChannels.Restore(settings.Read().Composer);
                    if (restored != prefix || index != i) return 107;
                    var channelRequest = SessionRequest.Create(1, "collect", "", "", "", "5", null, true, selected);
                    var position = Array.IndexOf(channelRequest.Arguments, "--test-composer");
                    if (position < 0 || channelRequest.Arguments[position + 1] != selected) return 108;
                }
            }
            if (TestChannels.Restore("Message #other") != (defaultPrefix, 0)) return 109;
            // Migrate the incorrect second-channel emoji from 0.11.7.
            var legacy = TestChannels.Restore("Написать #⛄-snowball-bot-2");
            if (legacy != (defaultPrefix, 1) || TestChannels.Label(legacy.Prefix, legacy.Index) != "Написать #☃\uFE0F-snowball-bot-2") return 110;
            try { SessionRequest.Create(1, "collect", "", "", "", "5", null, false, TestChannels.Label(defaultPrefix, 0)); return 111; }
            catch (InvalidDataException) { }
            if (SessionPreflight.SoleMatchingTemplate(new[] { template }, "") != template ||
                SessionPreflight.SoleMatchingTemplate(new[] { template }, "Other") is not null ||
                SessionPreflight.SoleMatchingTemplate(new[] { template, template }, "") is not null) return 54;
            using (var occupied = new System.Net.Sockets.Socket(System.Net.Sockets.AddressFamily.InterNetwork,
                System.Net.Sockets.SocketType.Stream, System.Net.Sockets.ProtocolType.Tcp))
            {
                occupied.ExclusiveAddressUse = true;
                occupied.Bind(new System.Net.IPEndPoint(System.Net.IPAddress.Loopback, 0));
                var port = ((System.Net.IPEndPoint)occupied.LocalEndPoint!).Port;
                try { SessionPreflight.CheckPort(port); return 55; }
                catch (InvalidDataException) { }
            }
            var reports = new SessionReportStore(Path.Combine(dir, "reports"));
            var builder = new SessionReportBuilder(DateTimeOffset.UtcNow, "Explicit test plan", 2);
            builder.Observe(new Observation("#2 event | observed | stats / stats", "18/20", "424", 90, "18s", "6", "fixture"));
            var summary = builder.Finish("Completed", 0, outcome, false, "none");
            reports.Write(summary);
            var reportPath = Path.Combine(dir, "reports", "last-session.json");
            var reportText = File.ReadAllText(reportPath);
            if (!reportText.Contains("\"SawStats\": true") || reportText.Contains(template.Text) ||
                reportText.Contains(key) || reportText.Contains("fixture") || !reportText.Contains("\"Confirmed\": 2")) return 56;
            reports.Write(summary with { State = "Error", FailureKind = "worker_exit" });
            if (!File.Exists(Path.Combine(dir, "reports", "last-error.json"))) return 57;
            reports.Write(summary);
            if (!File.ReadAllText(Path.Combine(dir, "reports", "last-error.json")).Contains("worker_exit")) return 58;
            var extended = SessionRequest.Create(2, "", "64", "Self", "Example", "", template, true, "Write to #fixture");
            if (extended.ExpectedSteps != SessionRequest.MaxCycleSteps || extended.ExpectedSteps != 64) return 62;
            var unsupported = new System.Windows.Forms.DataObject();
            unsupported.SetData("SnowballLab.Test.Unsupported", false, new byte[] { 1, 2, 3 });
            if (!TemplateClipboard.DescribeBackup(unsupported, 1).CannotRestore) return 63;
            var plain = new System.Windows.Forms.DataObject();
            plain.SetData("UnicodeText", false, "plain fixture");
            var plainBackup = TemplateClipboard.DescribeBackup(plain, 1);
            if (plainBackup.CannotRestore || plainBackup.Text != "plain fixture") return 64;
            if (!TemplateClipboard.DescribeBackup(null, 1).Empty) return 65;
            var broken = new System.Windows.Forms.DataObject();
            broken.SetData("UnicodeText", false, "invalid draft");
            broken.SetData("GPUI internal text hash", false, new byte[8]);
            if (!TemplateClipboard.DescribeBackup(broken, 1).CannotRestore) return 66;
            if (ClipboardRecovery.Message(RestoreResult.NotBackedUp).Contains("restored.")) return 67;
            var unlimited = SessionRequest.Create(3, "", "", "Self", "Example", "", template, true, "Write to #fixture");
            if (unlimited.ExpectedSteps is not null || !unlimited.Arguments.Contains("--cycle-unlimited") ||
                unlimited.Arguments.Contains("--cycle-steps") || !unlimited.Arguments.Contains("--auto-setup")) return 68;
            try { SessionRequest.Create(3, "", "", "Self", "Example", "", template, false, "Write to #fixture"); return 69; }
            catch (InvalidDataException) { }
            try { SessionRequest.Create(3, "", "", "Self", "Example", "", null, true, "Write to #fixture"); return 70; }
            catch (InvalidDataException) { }
            var continuous = new SessionOutcome(null);
            for (int i = 1; i <= 128; i++) continuous.Observe($"Step {i}/unlimited: matching Tracker event observed (hit)");
            if (continuous.Faulted || continuous.Confirmed != 128 || continuous.Hits != 128 ||
                continuous.Finish(0, false).State != "Error") return 71;
            continuous.RequestStop();
            if (continuous.Finish(1, false).State != "Stopped") return 72;
            var badUnlimited = new SessionOutcome(null);
            badUnlimited.Observe("Step 2/unlimited: matching Tracker event observed (hit)");
            if (!badUnlimited.Faulted) return 73;
            var wrongLimit = new SessionOutcome(null);
            wrongLimit.Observe("Step 1/64: matching Tracker event observed (hit)");
            if (!wrongLimit.Faulted) return 74;
            var finiteWrongLimit = new SessionOutcome(64);
            finiteWrongLimit.Observe("Step 1/unlimited: matching Tracker event observed (hit)");
            if (!finiteWrongLimit.Faulted) return 75;
            settings.Write(s with { Mode = 3 });
            if (settings.Read().Mode != 3) return 76;
            var continuousReport = new SessionReportBuilder(DateTimeOffset.UtcNow, "Unlimited test cycle", null)
                .Finish("Stopped", 1, continuous, false, "none");
            if (continuousReport.Expected is not null || continuousReport.Confirmed != 128 || !continuousReport.UserStopped) return 77;
            var latencyBuilder = new SessionReportBuilder(DateTimeOffset.UtcNow, "Offline fixture", null);
            foreach (var line in new[] { "Observed response latency: 100 ms", "Observed response latency: 300 ms",
                "Observed response latency: 200 ms", "Observed response latency: -1 ms", "Observed response latency: bad ms" })
                latencyBuilder.ObserveLine(line);
            var latencyReport = latencyBuilder.Finish("Stopped", 0, continuous, false, "none");
            if (latencyReport.ResponseSamples != 3 || latencyReport.ResponseMinMs != 100 ||
                latencyReport.ResponseMaxMs != 300 || latencyReport.ResponseMeanMs != 200 ||
                latencyReport.SessionElapsedMs < 0 || latencyReport.Version != 7) return 78;
            if (continuousReport.ResponseSamples != 0 || continuousReport.ResponseMeanMs is not null) return 79;
            var cleanupLogs = new List<string>();
            bool reportWritten = false;
            SessionCleanup.RunAsync(() => Task.FromException<string>(new InvalidOperationException()),
                () => reportWritten = true, cleanupLogs.Add).GetAwaiter().GetResult();
            if (!reportWritten || cleanupLogs.Count != 2 || !cleanupLogs[0].Contains("restoration") ||
                !cleanupLogs[1].Contains("summary saved")) return 80;
            cleanupLogs.Clear();
            SessionCleanup.RunAsync(null, () => throw new IOException(), cleanupLogs.Add).GetAwaiter().GetResult();
            if (cleanupLogs.Count != 1 || !cleanupLogs[0].Contains("Could not save local summary")) return 81;
            var endedReader = new ObservationReader();
            endedReader.Read("#1 start | missing | none / none");
            endedReader.Read("inventory: unavailable");
            endedReader.Read("accepted: 0 | rejected: 0 | cooldowns: 0 | duplicates: 0");
            if (endedReader.Read("#2 end | missing | none / none") is null || endedReader.Faulted) return 82;
            endedReader.Read("Log queue overflow: 1 lines omitted.");
            if (!endedReader.Faulted) return 83;
            var existingPair = store.ReadOrCreate(next);
            if (existingPair.Created || existingPair.Key != key || store.Read() != key) return 84;
            var freshPairStore = new PairingStore(Path.Combine(dir, "new-pair.dpapi"));
            var freshPair = freshPairStore.ReadOrCreate(next);
            if (!freshPair.Created || freshPair.Key != next || freshPairStore.Read() != next) return 85;
            try { SettingsStore.Validate(s with { Templates = [null!] }); return 86; }
            catch (InvalidDataException) { }
            try { SettingsStore.Validate(s with { Templates = [new(null!, template.Hash, template.Metadata)] }); return 87; }
            catch (InvalidDataException) { }
            if (LogEntry.Create("Session: IOException").Level != "ERROR") return 88;
            var brokenPrefix = new SessionOutcome(3);
            brokenPrefix.Observe("Step 1/3: matching Tracker event observed (hit)");
            brokenPrefix.Observe("Step 3/3: matching Tracker event observed (miss)");
            brokenPrefix.Observe("Step 2/3: matching Tracker event observed (collected)");
            brokenPrefix.Observe("Step 3/3: matching Tracker event observed (hit)");
            brokenPrefix.Observe("Plan finished: all 3 steps matched observed outcomes. No further input.");
            if (!brokenPrefix.Faulted || brokenPrefix.Confirmed != 1 || brokenPrefix.Hits != 1 ||
                brokenPrefix.Misses != 0 || brokenPrefix.Collects != 0 || brokenPrefix.CompleteMarker) return 89;
            var malformedEnd = new SessionOutcome(0);
            malformedEnd.Observe("Bridge ended by plugin. unexpected");
            if (!malformedEnd.Faulted || malformedEnd.CompleteMarker) return 90;
            var duplicateEnd = new SessionOutcome(0);
            duplicateEnd.Observe("Bridge ended by plugin. Rejected requests: 0");
            duplicateEnd.Observe("Bridge ended by plugin. Rejected requests: 0");
            if (!duplicateEnd.Faulted || duplicateEnd.Finish(0, false).State != "Error") return 91;
            foreach (var (message, kind) in new[] {
                ("foreground changed", "foreground_changed"),
                ("composer focus lost", "composer_focus_lost") })
            {
                var focus = new SessionOutcome(null);
                focus.Observe("Step 1/unlimited: matching Tracker event observed (hit)");
                focus.Observe("Error: Companion: cycle stopped: " + message);
                if (focus.ReadinessFailureKind != kind || focus.Finish(1, false).State != "Focus lost" ||
                    focus.Finish(1, true).State != "Error" || focus.Confirmed != 1) return 92;
                focus.RequestStop();
                if (focus.Finish(1, false).State != "Stopped") return 93;
            }
            var invalidDraft = new SessionOutcome(null);
            invalidDraft.Observe("Error: Companion: cycle stopped: composer contains text");
            if (invalidDraft.ReadinessFailureKind != "composer_not_empty" ||
                invalidDraft.Finish(1, false).State != "Error") return 94;
            var unknownStop = new SessionOutcome(null);
            unknownStop.Observe("Error: Companion: cycle stopped: composer not ready");
            if (unknownStop.ReadinessFailureKind is not null || unknownStop.Finish(1, false).State != "Error") return 95;
            foreach (var (message, kind) in new[] {
                ("foreground changed during template test", "foreground_changed"),
                ("template composer focus lost", "composer_focus_lost"),
                ("setup query foreground changed", "foreground_changed"),
                ("plan stopped: foreground changed during gap", "foreground_changed"),
                ("plan stopped: composer focus lost while awaiting result", "composer_focus_lost") })
            {
                var inFlight = new SessionOutcome(null);
                inFlight.Observe("Error: Companion: " + message);
                if (inFlight.ReadinessFailureKind != kind || inFlight.Finish(1, false).State != "Focus lost" ||
                    !inFlight.Finish(1, false).Summary.Contains("in-flight")) return 96;
            }
            var inconsistent = new SessionOutcome(null);
            inconsistent.Observe("Error: Companion: template composer text inconsistent");
            if (inconsistent.ReadinessFailureKind != "composer_text_inconsistent" ||
                inconsistent.Finish(1, false).State != "Error") return 97;
            var evidenceBuilder = new SessionReportBuilder(DateTimeOffset.UtcNow, "Offline fixture", null);
            foreach (var header in new[] { "#1 start | observed | none / none", "#2 event | observed | throw / hit",
                "#3 event | observed | throw / miss", "#4 event | observed | collect / collected",
                "#5 snapshot | observed | throw / hit", "#6 event | observed | stats / stats" })
                evidenceBuilder.Observe(new Observation(header, "16/20", "865", 80, "18s", "6", "fixture"));
            var evidenceOutcome = new SessionOutcome(null);
            evidenceOutcome.Observe("Step 1/unlimited: matching Tracker event observed (hit)");
            var evidenceReport = evidenceBuilder.Finish("Focus lost", 1, evidenceOutcome, false, "composer_focus_lost");
            if (evidenceReport.Confirmed != 1 || evidenceReport.TrackerHits != 1 || evidenceReport.TrackerMisses != 1 ||
                evidenceReport.TrackerCollects != 1 || evidenceBuilder.TrackerEvents != 3) return 98;
            foreach (var (message, kind) in new[] {
                ("Tracker result timed out; delivery may be unknown; no retry", "tracker_result_timeout"),
                ("plan stopped: timeout in Finished; result may be unknown; no retry", "tracker_result_timeout"),
                ("template draft clearance timed out; delivery may be unknown; no retry", "draft_clearance_timeout"),
                ("plan stopped: timeout in AwaitClear; result may be unknown; no retry", "draft_clearance_timeout") })
            {
                var uncertain = new SessionOutcome(null);
                uncertain.Observe("Step 1/unlimited: matching Tracker event observed (hit)");
                uncertain.Observe("Error: Companion: " + message);
                if (uncertain.ReadinessFailureKind != kind || uncertain.Finish(1, false).State != "Delivery unknown" ||
                    uncertain.Finish(1, true).State != "Error" || uncertain.Confirmed != 1) return 99;
                var uncertainReport = evidenceBuilder.Finish("Delivery unknown", 1, uncertain, false, kind);
                reports.Write(uncertainReport);
                if (!File.ReadAllText(Path.Combine(dir, "reports", "last-uncertain.json")).Contains(kind)) return 100;
                uncertain.RequestStop();
                if (uncertain.Finish(1, false).State != "Stopped") return 101;
            }
            var unverified = new SessionOutcome(null);
            unverified.Observe("Error: Companion: Tracker result timed out; delivery may be unknown; no retry");
            if (unverified.Finish(2, false).State != "Error") return 102;
            var recoveryBuilder = new SessionReportBuilder(DateTimeOffset.UtcNow, "Offline fixture", null);
            foreach (var line in new[] {
                "Recovery started: original result unverified; gameplay input paused.",
                "Recovery probe timed out: no gameplay input.",
                "Recovery resynchronized: fresh stats verified; original result remains unverified.",
                "Recovery started: original result unverified; gameplay input paused.",
                "Recovery settled: original result verified." }) recoveryBuilder.ObserveLine(line);
            var recoveryReport = recoveryBuilder.Finish("Stopped", 1, new SessionOutcome(null), false, "none");
            if (recoveryReport.Version != 7 || recoveryReport.RecoveryStarted != 2 || recoveryReport.RecoverySettled != 1 ||
                recoveryReport.RecoveryResynchronized != 1 || recoveryReport.RecoveryProbeTimeouts != 1 ||
                recoveryReport.Confirmed != 0) return 103;
            var pauseBuilder = new SessionReportBuilder(DateTimeOffset.UtcNow, "Offline focus fixture", null);
            pauseBuilder.ObserveLine("Focus pause: input suspended; return to the same empty composer.");
            pauseBuilder.ObserveLine("Focus pause: leave any existing draft unsent; clear it manually to resume.");
            pauseBuilder.ObserveLine("Focus draft cleanup verified: empty composer.");
            pauseBuilder.ObserveLine("Focus resumed: same window and empty composer verified.");
            pauseBuilder.ObserveLine("Focus pause: input suspended; return to the same empty composer.");
            var pauseReport = pauseBuilder.Finish("Stopped", 1, new SessionOutcome(null), false, "none");
            if (pauseReport.FocusPauses != 2 || pauseReport.FocusResumes != 1 || pauseReport.FocusDraftCleanups != 1 || pauseReport.Confirmed != 0) return 104;
            var refill = Snowball.Desktop.ViewModels.SessionViewModel.RefillDisplay("32/35", "6");
            if (refill.Threshold != "29/35" || refill.Detail != "Spend 3 more for a full refill.") return 112;
            if (Snowball.Desktop.ViewModels.SessionViewModel.RefillDisplay("29/35", "6").Detail != "Enough room for full refill · cooldown still applies.") return 113;
            if (Snowball.Desktop.ViewModels.SessionViewModel.RefillDisplay("5/5", "6").Threshold != "0/5" ||
                Snowball.Desktop.ViewModels.SessionViewModel.RefillDisplay("—", "6").Threshold != "—") return 114;
            if (DiagnosticWorker.Redact("key=secret hash=ABC", ["secret", "abc"]) != "key=[redacted] hash=[redacted]") return 115;
            if (!DiagnosticWorker.LogPath.EndsWith(Path.Combine("reports", "last-session.log"), StringComparison.Ordinal)) return 116;
            var exhaustedBridge = new SessionOutcome(null);
            exhaustedBridge.Observe("Error: Companion: Bridge recovery exhausted; delivery unknown; stop and inspect plugin stream");
            if (exhaustedBridge.ReadinessFailureKind != "bridge_recovery_exhausted" ||
                exhaustedBridge.Finish(1, false).State != "Delivery unknown") return 117;
            // Passive continuation cannot confirm additional local actions,
            // even if new tracker observations arrive in another stream.
            var paused = new SessionOutcome(null);
            paused.Observe("Step 1/unlimited: matching Tracker event observed (hit)");
            paused.Observe("Input suspended: Tracker result timed out; delivery may be unknown; no retry");
            if (!paused.InputSuspended || !paused.DeliveryUnverified || paused.Confirmed != 1 ||
                paused.SuspensionFailureKind != "tracker_result_timeout") return 118;
            paused.Observe("Error: Bridge: fixture transport failure");
            paused.Observe(SessionOutcome.PassiveReset);
            if (paused.SuspensionFailureKind != "tracker_result_timeout" || paused.Faulted) return 119;
            var passiveReader = new ObservationReader();
            var passiveHistory = new ObservationHistory();
            for (var epoch = 0; epoch < 2; epoch++)
            {
                if (epoch != 0) { passiveReader.Reset(); passiveHistory.BeginStream(); }
                passiveReader.Read("#1 start | observed | none / none");
                passiveReader.Read("inventory: 19/20 | coins: 434");
                var obs = passiveReader.Read("accepted: 1 | rejected: 0 | cooldowns: 0 | duplicates: 0");
                if (obs is null || passiveReader.Faulted) return 120;
                passiveHistory.Observe(obs.Header);
                passiveHistory.Observe($"inventory: {obs.Inventory} | coins: {obs.Coins}");
            }
            if (passiveHistory.Coins.Length != 3 || passiveHistory.Coins[1] is not null) return 121;
            paused.RequestStop();
            if (paused.Finish(1, false).State != "Stopped") return 122;
            paused.Observe("Step 2/unlimited: matching Tracker event observed (hit)");
            if (!paused.Faulted || paused.Confirmed != 1) return 123;
            var clipboardCases = new (string reason, string kind)[]
            {
                ("clipboard sequence changed before template submission; no Enter", "clipboard_sequence_changed"),
                ("clipboard changed during submit guard; no Enter", "clipboard_sequence_changed"),
                ("clipboard changed before template submission; no Enter", "clipboard_unverified_legacy"),
                ("clipboard sequence unavailable before template submission; no Enter", "clipboard_sequence_unavailable"),
                ("clipboard payload mismatch before template submission; no Enter", "clipboard_payload_mismatch"),
                ("clipboard payload unavailable before template submission; no Enter", "clipboard_payload_unavailable"),
                ("clipboard read busy before template submission; no Enter", "clipboard_read_busy"),
            };
            foreach (var (reason, kind) in clipboardCases)
            {
                var guarded = new SessionOutcome(null);
                guarded.Observe("Input suspended: " + reason);
                guarded.Observe("Error: Bridge: fixture transport failure");
                guarded.Observe(SessionOutcome.PassiveReset);
                if (!guarded.InputSuspended || guarded.DeliveryUnverified || guarded.Faulted ||
                    guarded.SuspensionFailureKind != kind || guarded.Confirmed != 0) return 124;
            }
            // A full virtual day of passive samples through the production
            // parser and bounded graph. Explicit epoch resets only.
            var dayReader = new ObservationReader();
            var dayHistory = new ObservationHistory();
            var dayOutcome = new SessionOutcome(null);
            dayOutcome.Observe("Input suspended: clipboard read busy before template submission; no Enter");
            ulong observedSamples = 0;
            for (int epoch = 0; epoch < 24; epoch++)
            {
                if (epoch != 0)
                {
                    if (dayReader.HasIncompleteFrame || dayReader.Faulted) return 125;
                    dayOutcome.Observe(SessionOutcome.PassiveReset);
                    dayReader.Reset();
                    dayHistory.BeginStream();
                    if (dayHistory.Coins[^1] is not null) return 126;
                }
                for (int seq = 1; seq <= 3600; seq++)
                {
                    var kind = seq == 1 ? "start" : "snapshot";
                    var header = $"#{seq} {kind} | observed | none / none";
                    if (dayReader.Read(header) is not null) return 127;
                    if (dayReader.Read("inventory: 19/20 | coins: 434") is not null) return 128;
                    if (dayReader.Read("collect cooldown: 18s | refill threshold: 6") is not null) return 129;
                    var sample = dayReader.Read("accepted: 0 | rejected: 0 | cooldowns: 0 | duplicates: 0");
                    if (sample is null || dayReader.Faulted || dayReader.HasIncompleteFrame ||
                        sample.Header != header || sample.Inventory != "19/20" || sample.Coins != "434") return 130;
                    dayHistory.Observe(sample.Header);
                    dayHistory.Observe($"inventory: {sample.Inventory} | coins: {sample.Coins}");
                    observedSamples++;
                    if (seq % 60 == 0 &&
                        (dayHistory.Coins.Length > ObservationHistory.Limit ||
                         dayHistory.Inventory.Length != dayHistory.Coins.Length)) return 131;
                }
            }
            if (observedSamples != 86_400 || dayHistory.Coins.Length != ObservationHistory.Limit ||
                dayOutcome.Faulted || !dayOutcome.InputSuspended || dayOutcome.Confirmed != 0 ||
                dayOutcome.SuspensionFailureKind != "clipboard_read_busy") return 132;
            // A truncated frame followed by a new header remains a fault.
            dayReader.Read("#3601 snapshot | observed | none / none");
            dayReader.Read("#3602 snapshot | observed | none / none");
            if (!dayReader.Faulted || dayReader.HasIncompleteFrame ||
                dayReader.Read("inventory: 19/20 | coins: 434") is not null) return 133;
            // Exercise the real disk sink using small segments. Test UTF-8 byte
            // accounting, retention order, redaction, and a new session reset.
            var rollingPath = Path.Combine(dir, "rolling.log");
            const int segmentSize = 96;
            var expectedLines = new List<string>();
            using (var rolling = new RollingSessionLog(rollingPath, segmentSize, 2))
            {
                for (int i = 0; i < 80; i++)
                {
                    var line = DiagnosticWorker.Redact($"fixture {i:D3} café снег secret", ["secret"]);
                    rolling.WriteLine(line);
                    expectedLines.Add(line);
                }
                if (!rolling.Rotated) return 134;
            }
            var retained = new List<string>();
            foreach (var suffix in new[] { ".2", ".1", "" })
            {
                var segment = rollingPath + suffix;
                if (!File.Exists(segment) || new FileInfo(segment).Length > segmentSize) return 135;
                retained.AddRange(File.ReadAllLines(segment));
            }
            if (retained.Count == 0 || retained.Count >= expectedLines.Count ||
                !retained.SequenceEqual(expectedLines.Skip(expectedLines.Count - retained.Count)) ||
                retained.Any(line => line.Contains("secret"))) return 136;
            using (var rolling = new RollingSessionLog(rollingPath, segmentSize, 2))
            {
                if (rolling.Rotated || File.Exists(rollingPath + ".1") ||
                    File.Exists(rollingPath + ".2")) return 137;
                rolling.WriteLine("new session");
                try { rolling.WriteLine(new string('x', segmentSize + 1)); return 138; }
                catch (IOException) { }
            }
            if (!File.ReadAllLines(rollingPath).SequenceEqual(new[] { "new session" })) return 139;
            return 0;
        }
        catch (Exception ex) { Console.Error.WriteLine($"Self-test exception: {ex.GetType().Name}: {ex.Message}"); return 5; }
        finally { if (Directory.Exists(dir)) Directory.Delete(dir, true); }
    }
}
