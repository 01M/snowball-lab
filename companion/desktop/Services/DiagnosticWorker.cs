using System.Collections.Concurrent;
using System.Diagnostics;
using System.Text;

namespace Snowball.Desktop.Services;

internal sealed class DiagnosticWorker(string executable)
{
    private Process? process;
    private readonly ConcurrentQueue<string> output = new();
    private int queued, dropped;
    private readonly object logLock = new();
    private RollingSessionLog? sessionLog;
    private string[] logSecrets = [];
    private volatile bool logFailed;
    private volatile bool logRotated;
    private void DisposeLog()
    {
        try { sessionLog?.Dispose(); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { logFailed = true; }
        finally { sessionLog = null; }
    }
    internal static string LogPath => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "SnowballLab", "Companion", "reports", "last-session.log");
    internal string LogStatus => logFailed ? "Disk log unavailable or incomplete" :
        logRotated ? "Recent worker log: " + LogPath + " (+ .1, .2 archives; older data may expire)" :
        "Full worker log: " + LogPath;
    internal static string Redact(string line, IEnumerable<string> secrets)
    {
        foreach (var secret in secrets.Where(s => !string.IsNullOrEmpty(s)))
            line = line.Replace(secret, "[redacted]", StringComparison.OrdinalIgnoreCase);
        return line;
    }
    private void OpenLog(string key, SessionRequest request)
    {
        lock (logLock)
        {
            logFailed = false;
            logRotated = false;
            logSecrets = request.Template is { } template ? [key, template.Hash, template.Decoded] : [key];
            try
            {
                sessionLog = new RollingSessionLog(LogPath);
                sessionLog.WriteLine($"[{DateTimeOffset.Now:O}] Session started");
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            { logFailed = true; DisposeLog(); }
        }
    }
    private void CloseLog()
    {
        lock (logLock)
        {
            DisposeLog();
            logSecrets = [];
        }
    }
    private void Persist(string line)
    {
        lock (logLock)
        {
            if (sessionLog is null) return;
            try
            {
                sessionLog.WriteLine($"[{DateTimeOffset.Now:O}] {Redact(line, logSecrets)}");
                logRotated = sessionLog.Rotated;
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            { logFailed = true; DisposeLog(); }
        }
    }
    internal bool IsRunning => process is not null;
    internal bool Available => File.Exists(executable);
    internal void Enqueue(string line)
    {
        if (Interlocked.Increment(ref queued) > 1024)
        {
            Interlocked.Decrement(ref queued);
            Interlocked.Increment(ref dropped);
            return;
        }
        output.Enqueue(line.Length > 4096 ? line[..4096] : line);
    }
    internal IEnumerable<string> Drain()
    {
        var lost = Interlocked.Exchange(ref dropped, 0);
        if (lost != 0) yield return $"Log queue overflow: {lost} lines omitted.";
        for (var i = 0; i < 128 && output.TryDequeue(out var line); i++)
        {
            Interlocked.Decrement(ref queued);
            yield return line;
        }
    }
    internal async Task<int> RunAsync(string key, SessionRequest request)
    {
        if (process is not null) throw new InvalidOperationException("Worker already running");
        if (!Available) throw new FileNotFoundException("Native diagnostic worker not found");
        if (!PairingStore.Valid(key)) throw new InvalidDataException("Pairing key invalid");
        var info = new ProcessStartInfo(executable)
        {
            UseShellExecute = false, CreateNoWindow = true,
            RedirectStandardOutput = true, RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8, StandardErrorEncoding = Encoding.UTF8
        };
        foreach (var argument in request.Arguments) info.ArgumentList.Add(argument);
        info.Environment["SNOWBALL_BRIDGE_KEY"] = key;
        foreach (var name in new[] { "SNOWBALL_TEMPLATE_TEXT", "SNOWBALL_TEMPLATE_HASH", "SNOWBALL_TEMPLATE_METADATA" })
            info.Environment.Remove(name);
        if (request.Template is { } template)
        {
            info.Environment["SNOWBALL_TEMPLATE_TEXT"] = template.Text;
            info.Environment["SNOWBALL_TEMPLATE_HASH"] = template.Hash;
            info.Environment["SNOWBALL_TEMPLATE_METADATA"] = template.Decoded;
        }
        using var job = new OwnedWorkerJob();
        using var child = new Process { StartInfo = info };
        if (!child.Start()) throw new InvalidOperationException("Worker failed to start");
        process = child;
        bool attached = false;
        try
        {
            OpenLog(key, request);
            job.Attach(child);
            attached = true;
            var stdout = Pump(child.StandardOutput, "");
            var stderr = Pump(child.StandardError, "Error: ");
            await child.WaitForExitAsync();
            await Task.WhenAll(stdout, stderr);
            return child.ExitCode;
        }
        finally
        {
            try
            {
                if (!child.HasExited)
                {
                    if (attached) job.Dispose();
                    else
                    {
                        try { child.Kill(); } catch (InvalidOperationException) when (child.HasExited) { }
                    }
                    await child.WaitForExitAsync();
                }
            }
            finally { CloseLog(); process = null; }
        }
    }
    private async Task Pump(StreamReader reader, string prefix)
    {
        while (await reader.ReadLineAsync().ConfigureAwait(false) is { } line)
        {
            Persist(prefix + line);
            Enqueue(prefix + line);
        }
    }
    internal void Stop()
    {
        var child = process;
        if (child is null || child.HasExited) return;
        try { child.Kill(); }
        catch (InvalidOperationException) when (child.HasExited) { }
    }
}
