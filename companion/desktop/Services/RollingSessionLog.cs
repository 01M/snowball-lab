using System.Text;

namespace Snowball.Desktop.Services;

// Only the diagnostic disk sink. Its retention is independent of the live
// observation queue and never changes input, protocol or evidence validation.
internal sealed class RollingSessionLog : IDisposable
{
    internal const long SegmentBytes = 64L * 1024 * 1024;
    internal const int ArchiveCount = 2;
    private static readonly UTF8Encoding Encoding = new(false);
    private readonly string path;
    private readonly long maxBytes;
    private readonly int archives;
    private StreamWriter? writer;
    private long written;
    internal bool Rotated { get; private set; }

    internal RollingSessionLog(string path, long maxBytes = SegmentBytes, int archives = ArchiveCount)
    {
        if (maxBytes <= 0 || archives < 1 || archives > ArchiveCount)
            throw new ArgumentOutOfRangeException(nameof(maxBytes));
        this.path = path;
        this.maxBytes = maxBytes;
        this.archives = archives;
        Directory.CreateDirectory(Path.GetDirectoryName(Path.GetFullPath(path))!);
        // Reports and the active log describe the latest session only.
        // Remove stale archives from a previous session.
        for (int i = 1; i <= ArchiveCount; i++) File.Delete(ArchivePath(i));
        Open();
    }

    private string ArchivePath(int index) => path + "." + index;
    private void Open()
    {
        writer = new StreamWriter(path, false, Encoding) { AutoFlush = true };
        written = 0;
    }
    private void Close()
    {
        var current = writer;
        writer = null;
        current?.Dispose();
    }
    private void Rotate()
    {
        Close();
        for (int i = archives; i >= 2; i--)
        {
            var source = ArchivePath(i - 1);
            if (File.Exists(source)) File.Move(source, ArchivePath(i), true);
            else File.Delete(ArchivePath(i));
        }
        File.Move(path, ArchivePath(1), true);
        Rotated = true;
        Open();
    }
    internal void WriteLine(string line)
    {
        if (writer is null) throw new ObjectDisposedException(nameof(RollingSessionLog));
        var bytes = (long)Encoding.GetByteCount(line) + Encoding.GetByteCount(Environment.NewLine);
        if (bytes > maxBytes) throw new IOException("Diagnostic line exceeds segment size.");
        if (written > maxBytes - bytes) Rotate();
        writer!.WriteLine(line);
        written += bytes;
    }
    public void Dispose() => Close();
}
