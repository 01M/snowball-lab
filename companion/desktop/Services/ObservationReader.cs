using System.Globalization;
using System.Text.RegularExpressions;

namespace Snowball.Desktop.Services;

// The worker prints a header, inventory, optional timing and counters.
// Publish only complete observations. A dropped line must never combine
// fields from two different frames.
internal sealed record Observation(string Header, string Inventory, string Coins,
    double Percent, string Cooldown, string Batch, string Counters);
internal sealed class ObservationReader
{
    private ulong lastSequence;
    private string? header, inventory, coins, cooldown, batch;
    private double percent;
    private bool observed, receivedInventory, receivedTiming, ended, faulted;
    internal bool Faulted => faulted;
    internal bool HasIncompleteFrame => header is not null;
    internal void Reset()
    {
        lastSequence = 0; ended = faulted = false; ClearPending();
    }
    private void ClearPending()
    {
        header = inventory = coins = cooldown = batch = null;
        percent = 0; observed = receivedInventory = receivedTiming = false;
    }
    internal void Fault() { faulted = true; ClearPending(); }
    internal Observation? Read(string line)
    {
        // A queue loss can also hide completion evidence after an End frame.
        if (line.StartsWith("Log queue overflow", StringComparison.Ordinal)) { Fault(); return null; }
        if (faulted || ended) return null;
        if (line.StartsWith('#'))
        {
            var match = Regex.Match(line, @"\A#([0-9]+) (start|snapshot|event|end) \| (observed|missing|stale) \| [a-z_]+ / [a-z_]+\z");
            if (!match.Success || header is not null ||
                !ulong.TryParse(match.Groups[1].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var seq) ||
                lastSequence == ulong.MaxValue || seq != lastSequence + 1 ||
                (seq == 1) != (match.Groups[2].Value == "start"))
            { Fault(); return null; }
            lastSequence = seq;
            var kind = match.Groups[2].Value;
            observed = match.Groups[3].Value == "observed";
            if (kind == "end")
            {
                if (match.Groups[3].Value != "missing") { Fault(); return null; }
                ended = true;
                return new(line, "—", "—", 0, "—", "—", "Stream ended");
            }
            header = line; return null;
        }
        if (line.StartsWith("inventory:", StringComparison.Ordinal))
        {
            if (header is null || receivedInventory) { Fault(); return null; }
            if (!observed)
            {
                if (line != "inventory: unavailable") { Fault(); return null; }
                inventory = coins = "—";
            }
            else
            {
                var m = Regex.Match(line, @"\Ainventory: ([0-9]+)/([0-9]+) \| coins: ([0-9]+)\z");
                if (!m.Success || !uint.TryParse(m.Groups[1].Value, out var b) ||
                    !uint.TryParse(m.Groups[2].Value, out var c) ||
                    !uint.TryParse(m.Groups[3].Value, out var money) || c == 0 || b > c)
                { Fault(); return null; }
                inventory = $"{b}/{c}"; coins = money.ToString(CultureInfo.InvariantCulture);
                percent = b * 100.0 / c;
            }
            receivedInventory = true; return null;
        }
        if (line.StartsWith("collect cooldown:", StringComparison.Ordinal))
        {
            var m = Regex.Match(line, @"\Acollect cooldown: ([0-9]+)s \| refill threshold: ([0-9]+)\z");
            if (header is null || !observed || !receivedInventory || receivedTiming || !m.Success ||
                !uint.TryParse(m.Groups[1].Value, out var cd) || cd is < 1 or > 600 ||
                !uint.TryParse(m.Groups[2].Value, out var n) || n is < 1 or > 100)
            { Fault(); return null; }
            cooldown = $"{cd}s"; batch = n.ToString(CultureInfo.InvariantCulture);
            receivedTiming = true; return null;
        }
        if (line.StartsWith("accepted:", StringComparison.Ordinal))
        {
            var m = Regex.Match(line, @"\Aaccepted: ([0-9]+) \| rejected: ([0-9]+) \| cooldowns: ([0-9]+) \| duplicates: ([0-9]+)\z");
            if (header is null || !receivedInventory || !m.Success ||
                Enumerable.Range(1,4).Any(i => !uint.TryParse(m.Groups[i].Value, out _)))
            { Fault(); return null; }
            var result = new Observation(header, inventory!, coins!, percent, cooldown ?? "—", batch ?? "—", line);
            ClearPending(); return result;
        }
        return null;
    }
}
