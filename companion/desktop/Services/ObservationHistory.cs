using System.Globalization;
using System.Text.RegularExpressions;

namespace Snowball.Desktop.Services;

// The graph reflects received observations, never inferred game actions.
// The x-axis is observation order, not elapsed time.
internal sealed class ObservationHistory
{
    internal const int Limit = 120;
    private readonly List<double?> inventory = [], coins = [];
    private ulong lastSequence;
    private bool pending;
    internal double?[] Inventory => inventory.ToArray();
    internal double?[] Coins => coins.ToArray();
    internal void Reset()
    {
        inventory.Clear(); coins.Clear(); lastSequence = 0; pending = false;
    }
    internal bool BeginStream()
    {
        lastSequence = 0;
        return Gap();
    }
    private void Add(double? fill, double? balance)
    {
        if (inventory.Count >= Limit) { inventory.RemoveAt(0); coins.RemoveAt(0); }
        inventory.Add(fill); coins.Add(balance);
    }
    internal bool Gap()
    {
        pending = false;
        if (inventory.Count == 0 || inventory[^1] is null) return false;
        Add(null, null); return true;
    }
    internal bool Observe(string line)
    {
        var header = Regex.Match(line, @"^#(\d+) (start|snapshot|event|end) \| (observed|missing|stale) \| ");
        if (header.Success && ulong.TryParse(header.Groups[1].Value, NumberStyles.None, CultureInfo.InvariantCulture, out var seq))
        {
            if (seq == 0 || seq <= lastSequence) { pending = false; return Gap(); }
            var changed = false;
            if (pending || (lastSequence != 0 && seq - lastSequence != 1)) changed = Gap();
            lastSequence = seq;
            pending = header.Groups[2].Value != "end" && header.Groups[3].Value == "observed";
            if (!pending) changed |= Gap();
            return changed;
        }
        if (!pending) return false;
        if (line == "inventory: unavailable") return Gap();
        var m = Regex.Match(line, @"^inventory: (\d+)/(\d+) \| coins: (\d+)$");
        if (!m.Success) return false;
        pending = false;
        if (!uint.TryParse(m.Groups[1].Value, out var b) || !uint.TryParse(m.Groups[2].Value, out var c) ||
            !uint.TryParse(m.Groups[3].Value, out var balance) || c == 0 || b > c) return Gap();
        Add(100.0 * b / c, balance);
        return true;
    }
}
