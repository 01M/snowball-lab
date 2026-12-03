using System.Globalization;

namespace Snowball.Desktop.Services;

// The two channel names use different Unicode snowmen.
internal static class TestChannels
{
    internal const string DefaultPrefix = "Написать #";
    internal const string First = "⛄-snowball-bot";
    internal const string Second = "☃\uFE0F-snowball-bot-2";
    internal static (string Prefix, int Index) Restore(string? saved)
    {
        if (string.IsNullOrEmpty(saved)) return (DefaultPrefix, 0);
        foreach (var prefix in new[] { DefaultPrefix, "Message #", "Write to #" })
        {
            if (!saved.StartsWith(prefix, StringComparison.Ordinal)) continue;
            var suffix = saved[prefix.Length..];
            foreach (var emoji in new[] { "⛄", "⛄\uFE0F", "☃", "☃\uFE0F" })
            {
                if (suffix == emoji + "-snowball-bot") return (prefix, 0);
                if (suffix == emoji + "-snowball-bot-2") return (prefix, 1);
            }
        }
        return (DefaultPrefix, 0);
    }
    internal static string Label(string prefix, int index) => prefix + (index switch
    {
        0 => First,
        1 => Second,
        _ => throw new ArgumentOutOfRangeException(nameof(index))
    });
}

// Only explicit authorized test modes are exposed. No arbitrary shell,
// network command, or automatic restart. Null expected steps denotes Unlimited.
internal sealed record SessionRequest(string[] Arguments, ThrowTemplate? Template, int? ExpectedSteps = 0)
{
    internal const int MaxCycleSteps = 64;
    internal static SessionRequest Diagnostic => new(["--bridge"], null);
    internal static SessionRequest Create(int mode, string actions, string steps, string own, string target,
        string gap, ThrowTemplate? template, bool consent, string composer = "")
    {
        if (mode == 0) return Diagnostic;
        if (mode is < 1 or > 3 || !consent) throw new InvalidDataException("Confirm the authorized test before starting.");
        if (string.IsNullOrWhiteSpace(composer) || composer.Length > 256 || composer.Any(char.IsControl))
            throw new InvalidDataException("Specify the exact accessible composer label of the authorized test channel.");
        bool unlimited = mode == 3;
        bool cycle = mode == 2 || unlimited;
        int count = 0, seconds = 5;
        if (cycle)
        {
            if (template is null) throw new InvalidDataException("Cycle requires a selected approved template.");
            if (!unlimited && (!int.TryParse(steps, NumberStyles.None, CultureInfo.InvariantCulture, out count) || count is < 1 or > MaxCycleSteps))
                throw new InvalidDataException($"Bounded cycle requires a 1–{MaxCycleSteps} step limit.");
            actions = "throw";
        }
        else if (!int.TryParse(gap, NumberStyles.None, CultureInfo.InvariantCulture, out seconds) || seconds is < 1 or > 60)
            throw new InvalidDataException("Gap must be 1–60 seconds.");
        var list = actions.Split(',');
        if (list.Length is < 1 or > 8 || list.Any(c => c is not ("collect" or "throw")))
            throw new InvalidDataException("Use 1–8 comma-separated collect/throw actions.");
        var hasThrow = list.Contains("throw");
        static string Normalize(string s) => s.Trim().TrimStart('@').Replace("\uFE0E", "").Replace("\uFE0F", "").ToLowerInvariant();
        if (hasThrow && (string.IsNullOrWhiteSpace(Normalize(own)) || string.IsNullOrWhiteSpace(Normalize(target)) ||
            Normalize(own) == Normalize(target) || own.Length > 256 || target.Length > 256 ||
            own.Any(char.IsControl) || target.Any(char.IsControl)))
            throw new InvalidDataException("Specify distinct own and approved participant display names.");
        // A retained selection must not prevent a collect-only test.
        if (!hasThrow) template = null;
        if (template is not null && Normalize(template.Display) == Normalize(own))
            throw new InvalidDataException("Template does not match the test plan.");
        var argv = new List<string> { "--run-plan", actions, "--allow-submit", "--auto-setup", "--test-composer", composer,
            "--self-display", own, "--target-display", target };
        if (unlimited) argv.Add("--cycle-unlimited");
        else if (cycle) { argv.Add("--cycle-steps"); argv.Add(count.ToString(CultureInfo.InvariantCulture)); }
        else { argv.Add("--gap-seconds"); argv.Add(seconds.ToString(CultureInfo.InvariantCulture)); }
        if (hasThrow) argv.Add(template is null ? "--confirm-target" : "--clipboard-template");
        return new(argv.ToArray(), template, unlimited ? null : cycle ? count : list.Length);
    }
}
