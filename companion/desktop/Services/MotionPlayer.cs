using Avalonia;
using Avalonia.Animation;
using Avalonia.Animation.Easings;
using Avalonia.Media;
using Avalonia.Styling;

namespace Snowball.Desktop.Services;

// At most one finite animation per target. Rapid navigation replaces
// the previous transition instead of delaying or queuing navigation.
internal sealed class MotionPlayer
{
    private readonly Dictionary<Visual, CancellationTokenSource> active = new();
    internal void Page(Visual visual) => Play(visual, 150,
        (Visual.OpacityProperty, .82, 1d),
        (TranslateTransform.YProperty, 5d, 0d));
    internal void Metric(Visual visual) => Play(visual, 200,
        (Visual.OpacityProperty, .72, 1d));

    internal async void Play(Visual target, int milliseconds,
        params (AvaloniaProperty Property, double From, double To)[] values)
    {
        Cancel(target);
        if (!MotionPolicy.Enabled || !target.IsEffectivelyVisible) return;
        var source = new CancellationTokenSource();
        active[target] = source;
        try
        {
            var start = new KeyFrame { Cue = new Cue(0) };
            var end = new KeyFrame { Cue = new Cue(1) };
            foreach (var value in values)
            {
                start.Setters.Add(new Setter(value.Property, value.From));
                end.Setters.Add(new Setter(value.Property, value.To));
            }
            var animation = new Animation
            {
                Duration = TimeSpan.FromMilliseconds(milliseconds),
                Easing = new CubicEaseOut(),
                FillMode = FillMode.None
            };
            animation.Children.Add(start);
            animation.Children.Add(end);
            await animation.RunAsync(target, source.Token);
        }
        catch (Exception ex)
        {
            System.Diagnostics.Debug.WriteLine("Motion: " + ex.GetType().Name);
        }
        finally
        {
            if (active.TryGetValue(target, out var current) && ReferenceEquals(current, source))
                active.Remove(target);
            source.Dispose();
        }
    }

    internal void Cancel(Visual visual)
    {
        if (active.Remove(visual, out var source)) source.Cancel();
    }

    internal void CancelAll()
    {
        foreach (var visual in active.Keys.ToArray()) Cancel(visual);
    }
}
