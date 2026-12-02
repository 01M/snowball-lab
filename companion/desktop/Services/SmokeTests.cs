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
            return 0;
        }
        catch { return 5; }
        finally { if (Directory.Exists(dir)) Directory.Delete(dir, true); }
    }
}
