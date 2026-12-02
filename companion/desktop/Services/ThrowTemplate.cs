using System.Globalization;
using System.Text;
using System.Text.RegularExpressions;

namespace Snowball.Desktop.Services;

public sealed class ThrowTemplate
{
    private static readonly UnicodeEncoding Utf16 = new(false, false, true);
    public string Text { get; }
    public string Hash { get; }
    public string Metadata { get; }
    public string Display => Text["/throw target:@".Length..];
    internal string Decoded { get; }
    internal ulong Id { get; }
    internal byte[] HashBytes => Convert.FromHexString(Hash);
    internal byte[] MetaBytes => Convert.FromBase64String(Metadata);
    private ThrowTemplate(string text, string hash, string metadata, string decoded, ulong id)
        => (Text, Hash, Metadata, Decoded, Id) = (text, hash, metadata, decoded, id);
    internal static ThrowTemplate Parse(string text, byte[] hash, byte[] meta)
    {
        const string prefix = "/throw target:@";
        if (!text.StartsWith(prefix, StringComparison.Ordinal) || text.Length > 256)
            throw new InvalidDataException("Copy a complete Phoenix /throw draft.");
        var label = text[prefix.Length..];
        if (label.Length == 0 || label != label.Trim() || label.Any(c => char.IsControl(c) || c is '<' or '>' or '@'))
            throw new InvalidDataException("Invalid template label.");
        if (hash.Length != 8 || meta.Length is 0 or > 1024 || meta.Length % 2 != 0)
            throw new InvalidDataException("Unexpected clipboard format size.");
        var decoded = Utf16.GetString(meta).TrimEnd('\0');
        var match = Regex.Match(decoded, @"\Amana-rich-text:/throw target:<@([0-9]{17,20})>\z", RegexOptions.CultureInvariant);
        if (!match.Success || !ulong.TryParse(match.Groups[1].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var id) || id == 0)
            throw new InvalidDataException("Unexpected Phoenix mention metadata.");
        return new(text, Convert.ToHexString(hash), Convert.ToBase64String(meta), decoded, id);
    }
    internal static ThrowTemplate ParseStored(string text, string hash, string meta)
    {
        if (hash.Length != 16 || meta.Length > 2048) throw new InvalidDataException("Invalid template encoding.");
        return Parse(text, Convert.FromHexString(hash), Convert.FromBase64String(meta));
    }
    internal bool SamePayload(ThrowTemplate other) =>
        Text == other.Text && Hash == other.Hash && Metadata == other.Metadata;
    public override string ToString() => "@" + Display;
}
