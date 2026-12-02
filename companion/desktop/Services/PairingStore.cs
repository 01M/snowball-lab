using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace Snowball.Desktop.Services;

internal sealed class PairingStore(string path)
{
    internal static PairingStore Default() => new(Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "SnowballLab", "Companion", "pairing.dpapi"));

    internal static string Generate() => Guid.NewGuid().ToString("N");
    internal static bool Valid(string value) => Regex.IsMatch(value, @"\A[0-9a-f]{32}\z", RegexOptions.CultureInvariant);

    // Compatible with Windows PowerShell ConvertFrom-SecureString with no
    // explicit key: hex DPAPI CurrentUser bytes of UTF-16LE plaintext.
    internal string? Read()
    {
        if (!File.Exists(path)) return null;
        if (new FileInfo(path).Length > 8192) throw new InvalidDataException("Key file size");
        var cipher = Convert.FromHexString(File.ReadAllText(path).Trim());
        var plain = ProtectedData.Unprotect(cipher, null, DataProtectionScope.CurrentUser);
        try
        {
            var key = Encoding.Unicode.GetString(plain);
            if (!Valid(key)) throw new InvalidDataException("Key file format");
            return key;
        }
        finally { CryptographicOperations.ZeroMemory(plain); }
    }

    // A concurrent first launch may have created the file after our read.
    // Reuse that key rather than falling back to an unrelated session key.
    internal (string Key, bool Created) ReadOrCreate(string candidate)
    {
        if (Read() is { } existing) return (existing, false);
        try { Write(candidate, false); return (candidate, true); }
        catch (IOException) when (File.Exists(path))
        {
            return (Read() ?? throw new InvalidDataException("Pairing key disappeared."), false);
        }
    }

    internal void Write(string key, bool overwrite)
    {
        if (!Valid(key)) throw new ArgumentException("Invalid key");
        var directory = Path.GetDirectoryName(path)!;
        Directory.CreateDirectory(directory);
        var plain = Encoding.Unicode.GetBytes(key);
        byte[] cipher;
        try { cipher = ProtectedData.Protect(plain, null, DataProtectionScope.CurrentUser); }
        finally { CryptographicOperations.ZeroMemory(plain); }
        var tmp = Path.Combine(directory, Guid.NewGuid().ToString("N") + ".tmp");
        try
        {
            File.WriteAllText(tmp, Convert.ToHexString(cipher).ToLowerInvariant(), new UTF8Encoding(false));
            File.Move(tmp, path, overwrite);
        }
        finally { if (File.Exists(tmp)) File.Delete(tmp); }
    }
}
