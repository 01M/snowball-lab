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
            try { SessionRequest.Create(2, "", "17", "Self", "Example", "", template, true); return 9; }
            catch (InvalidDataException) { }
            try { SessionRequest.Create(2, "", "8", "Self", "Example", "", template, false); return 10; }
            catch (InvalidDataException) { }
            var plan = SessionRequest.Create(2, "", "8", "Self", "Example", "", template, true);
            if (!plan.Arguments.Contains("--cycle-steps") || !plan.Arguments.Contains("--clipboard-template")) return 11;
            try { ThrowTemplate.Parse("/throw target:@bad@label", new byte[8], template.MetaBytes); return 12; }
            catch (InvalidDataException) { }
            return 0;
        }
        catch { return 5; }
        finally { if (Directory.Exists(dir)) Directory.Delete(dir, true); }
    }
}
