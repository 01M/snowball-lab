using System.Runtime.InteropServices;
using Forms = System.Windows.Forms;

namespace Snowball.Desktop.Services;

// The WinForms dependency is solely the Windows OLE clipboard adapter;
// no WinForms windows are created. GPUI hash is copied, never synthesized.
internal static class TemplateClipboard
{
    private const string HashFormat = "GPUI internal text hash";
    private const string MetaFormat = "GPUI internal metadata";
    private static readonly HashSet<string> Supported = new(StringComparer.Ordinal)
    { "UnicodeText", "System.String", "Text", "Locale", "OEMText", HashFormat, MetaFormat };
    [DllImport("user32.dll")] private static extern uint GetClipboardSequenceNumber();
    private static uint Sequence => GetClipboardSequenceNumber();

    private static byte[] Bytes(object? value)
    {
        if (value is byte[] data && data.Length <= 1024) return (byte[])data.Clone();
        if (value is Stream stream && stream.CanSeek && stream.Length <= 1024)
        {
            stream.Position = 0;
            using var reader = new BinaryReader(stream, System.Text.Encoding.UTF8, leaveOpen: true);
            return reader.ReadBytes(checked((int)stream.Length));
        }
        throw new InvalidDataException("Unsupported Phoenix clipboard format.");
    }
    internal static ThrowTemplate Read()
    {
        var before = Sequence;
        var data = Forms.Clipboard.GetDataObject() ?? throw new InvalidDataException("Clipboard empty.");
        var result = Read(data);
        if (before == 0 || Sequence != before) throw new InvalidDataException("Clipboard changed during import.");
        return result;
    }
    private static ThrowTemplate Read(Forms.IDataObject data)
    {
        var text = data.GetData("UnicodeText", false) as string ?? throw new InvalidDataException("No copied command.");
        return ThrowTemplate.Parse(text, Bytes(data.GetData(HashFormat, false)), Bytes(data.GetData(MetaFormat, false)));
    }
    internal static void CopyKey(string key) => Forms.Clipboard.SetText(key);
    internal sealed record Backup(string? Text, ThrowTemplate? Template, bool Empty, uint Sequence,
        bool CannotRestore = false);
    // Inspect an in-memory data object without writing the system clipboard.
    internal static Backup DescribeBackup(Forms.IDataObject? data, uint seq)
    {
        var formats = data?.GetFormats(false) ?? Array.Empty<string>();
        if (formats.Length == 0) return new(null, null, true, seq);
        if (formats.Any(f => !Supported.Contains(f)))
            return new(null, null, false, seq, true);
        try
        {
            if (formats.Contains(HashFormat) || formats.Contains(MetaFormat))
                return new(null, Read(data!), false, seq);
            var text = data!.GetData("UnicodeText", true) as string;
            return text is null ? new(null, null, false, seq, true) : new(text, null, false, seq);
        }
        catch (InvalidDataException) { return new(null, null, false, seq, true); }
        catch (FormatException) { return new(null, null, false, seq, true); }
        catch (System.Text.DecoderFallbackException) { return new(null, null, false, seq, true); }
    }
    private static Backup Capture()
    {
        for (int attempt = 0; ; attempt++)
        {
            try
            {
                var seq = Sequence;
                if (seq == 0) throw new InvalidDataException("Clipboard sequence unavailable.");
                var backup = DescribeBackup(Forms.Clipboard.GetDataObject(), seq);
                if (Sequence != seq) throw new InvalidDataException("Clipboard changed during capture; retry Start.");
                return backup;
            }
            catch (ExternalException) when (attempt < 2)
            {
                // Retry reading only; no clipboard write has occurred.
                Thread.Sleep(100);
            }
        }
    }
    private static uint Write(ThrowTemplate template)
    {
        var data = new Forms.DataObject();
        using var hash = new MemoryStream(template.HashBytes, false);
        using var meta = new MemoryStream(template.MetaBytes, false);
        data.SetData("UnicodeText", false, template.Text);
        data.SetData(HashFormat, false, hash);
        data.SetData(MetaFormat, false, meta);
        Forms.Clipboard.SetDataObject(data, true, 5, 50);
        return Sequence;
    }
    internal sealed class Lease
    {
        private readonly Backup backup;
        private readonly ThrowTemplate staged;
        private readonly uint sequence;
        private bool restored;
        internal bool OriginalCannotBeRestored => backup.CannotRestore;
        private Lease(Backup backup, ThrowTemplate staged, uint sequence)
            => (this.backup, this.staged, this.sequence) = (backup, staged, sequence);

        // Only a transient clipboard access failure before the write may be
        // retried. Once a write has been attempted, its outcome can be unknown.
        private RestoreResult TryRestore()
        {
            if (backup.CannotRestore) return RestoreResult.NotBackedUp;
            try
            {
                if (sequence == 0 || Sequence != sequence ||
                    !Read().SamePayload(staged) || Sequence != sequence)
                    return RestoreResult.Changed;
            }
            catch (ExternalException) { return RestoreResult.Busy; }
            catch { return RestoreResult.Failed; }
            try
            {
                if (Sequence != sequence) return RestoreResult.Changed;
                if (backup.Empty) Forms.Clipboard.Clear();
                else if (backup.Template is not null) Write(backup.Template);
                else if (string.IsNullOrEmpty(backup.Text)) Forms.Clipboard.Clear();
                else Forms.Clipboard.SetText(backup.Text);
                return RestoreResult.Restored;
            }
            catch { return RestoreResult.Failed; }
        }
        internal async Task<string> RestoreAsync()
        {
            if (restored) return "Clipboard lease closed.";
            restored = true;
            // Keep the STA synchronization context; never use Task.Run for OLE.
            var result = await ClipboardRecovery.RunAsync(TryRestore);
            return ClipboardRecovery.Message(result);
        }
        private void RestoreOnce()
        {
            if (restored) return;
            restored = true;
            _ = TryRestore();
        }
        internal static Lease Stage(ThrowTemplate template)
        {
            var backup = Capture();
            if (Sequence != backup.Sequence) throw new InvalidDataException("Clipboard changed before staging.");
            var sequence = Write(template);
            var lease = new Lease(backup, template, sequence);
            try
            {
                if (sequence == 0 || !Read().SamePayload(template) || Sequence != sequence)
                    throw new InvalidDataException("Staged template verification failed.");
                return lease;
            }
            catch { lease.RestoreOnce(); throw; }
        }
    }
}
