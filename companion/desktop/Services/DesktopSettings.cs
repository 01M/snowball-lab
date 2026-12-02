using System.Security.Cryptography;
using System.Text.Json;

namespace Snowball.Desktop.Services;

internal sealed record StoredTemplate(string Text, string Hash, string Metadata);
internal sealed record DesktopSettings(int Version, int Mode, string Own, string Target, string Actions,
    string Steps, string Gap, string? SelectedId, StoredTemplate[] Templates, string? Composer = null)
{
    internal static DesktopSettings Default => new(1, 0, "", "", "collect,throw", "8", "5", null, []);
}

internal sealed class SettingsStore(string path)
{
    internal static SettingsStore Default() => new(Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "SnowballLab", "Companion", "desktop-settings.dpapi"));
    internal DesktopSettings Read()
    {
        if (!File.Exists(path)) return DesktopSettings.Default;
        if (new FileInfo(path).Length > 262144) throw new InvalidDataException("Settings too large.");
        var raw = ProtectedData.Unprotect(File.ReadAllBytes(path), null, DataProtectionScope.CurrentUser);
        try
        {
            var s = JsonSerializer.Deserialize<DesktopSettings>(raw) ?? throw new InvalidDataException("Empty settings.");
            Validate(s);
            return s;
        }
        finally { CryptographicOperations.ZeroMemory(raw); }
    }
    internal static ThrowTemplate[] Validate(DesktopSettings s)
    {
        if (s.Version != 1 || s.Mode is < 0 or > 3 || s.Own is null || s.Target is null ||
            s.Actions is null || s.Steps is null || s.Gap is null || s.Own.Length > 256 ||
            s.Target.Length > 256 || s.Actions.Length > 128 || s.Steps.Length > 8 || s.Gap.Length > 8 ||
            (s.Composer is { } composer && (composer.Length > 256 || composer.Any(char.IsControl))) ||
            s.Templates is null || s.Templates.Length > 16 ||
            s.Templates.Any(t => t is null || t.Text is null || t.Hash is null || t.Metadata is null))
            throw new InvalidDataException("Invalid settings.");
        var templates = s.Templates.Select(t => ThrowTemplate.ParseStored(t.Text, t.Hash, t.Metadata)).ToArray();
        if (templates.Select(t => t.Id).Distinct().Count() != templates.Length)
            throw new InvalidDataException("Duplicate participant.");
        if (s.SelectedId is not null && !templates.Any(t => t.Id.ToString(System.Globalization.CultureInfo.InvariantCulture) == s.SelectedId))
            throw new InvalidDataException("Unknown selected template.");
        return templates;
    }
    internal void Write(DesktopSettings settings)
    {
        Validate(settings);
        var directory = Path.GetDirectoryName(path)!;
        Directory.CreateDirectory(directory);
        var raw = JsonSerializer.SerializeToUtf8Bytes(settings);
        byte[] cipher;
        try { cipher = ProtectedData.Protect(raw, null, DataProtectionScope.CurrentUser); }
        finally { CryptographicOperations.ZeroMemory(raw); }
        if (cipher.Length > 262144) throw new InvalidDataException("Settings too large.");
        var tmp = Path.Combine(directory, Guid.NewGuid().ToString("N") + ".tmp");
        try { File.WriteAllBytes(tmp, cipher); File.Move(tmp, path, true); }
        finally { if (File.Exists(tmp)) File.Delete(tmp); }
    }
}
