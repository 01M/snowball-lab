using Avalonia;
using Avalonia.Controls;
using Avalonia.Media;
using Avalonia.VisualTree;
using Snowball.Desktop.Services;

namespace Snowball.Desktop.Controls;

public sealed class ObservationChart : Control
{
    public static readonly StyledProperty<double?[]?> SamplesProperty =
        AvaloniaProperty.Register<ObservationChart, double?[]?>(nameof(Samples));
    public static readonly StyledProperty<bool> PercentProperty =
        AvaloniaProperty.Register<ObservationChart, bool>(nameof(Percent));
    public double?[]? Samples { get => GetValue(SamplesProperty); set => SetValue(SamplesProperty, value); }
    public bool Percent { get => GetValue(PercentProperty); set => SetValue(PercentProperty, value); }
    private static readonly StyledProperty<double> PointGlowProperty =
        AvaloniaProperty.Register<ObservationChart, double>("PointGlow", 0);
    private readonly MotionPlayer motion = new();
    private static readonly IBrush GridBrush = new SolidColorBrush(Color.Parse("#2A3548"));
    private static readonly IBrush Blue = new SolidColorBrush(Color.Parse("#82D6FA"));
    private static readonly IBrush Gold = new SolidColorBrush(Color.Parse("#EDBD79"));
    private static readonly Pen GridPen = new(GridBrush, 1);
    private static readonly Pen InventoryPen = new(Blue, 2);
    private static readonly Pen CoinPen = new(Gold, 2);
    static ObservationChart() => AffectsRender<ObservationChart>(SamplesProperty, PercentProperty, PointGlowProperty);
    protected override void OnPropertyChanged(AvaloniaPropertyChangedEventArgs change)
    {
        base.OnPropertyChanged(change);
        if (change.Property != SamplesProperty) return;
        motion.Cancel(this);
        if (IsLoaded && IsEffectivelyVisible && Samples is { Length: > 0 } samples &&
            samples[^1] is double value && double.IsFinite(value))
            motion.Play(this, 150, (PointGlowProperty, 1d, 0d));
    }
    protected override void OnDetachedFromVisualTree(VisualTreeAttachmentEventArgs e)
    {
        motion.CancelAll();
        base.OnDetachedFromVisualTree(e);
    }
    public override void Render(DrawingContext context)
    {
        base.Render(context);
        var width = Bounds.Width; var height = Bounds.Height;
        if (width < 16 || height < 16) return;
        const double pad = 6;
        var w = width - 2 * pad; var h = height - 2 * pad;
        var grid = GridPen;
        for (int i = 0; i <= 4; i++)
            context.DrawLine(grid, new Point(pad, pad + i * h / 4), new Point(pad + w, pad + i * h / 4));
        var samples = Samples;
        if (samples is null || samples.Length == 0) return;
        double low = double.PositiveInfinity, high = double.NegativeInfinity;
        foreach (var sample in samples)
            if (sample is double v && double.IsFinite(v)) { low = Math.Min(low, v); high = Math.Max(high, v); }
        if (!double.IsFinite(low)) return;
        if (Percent) { low = 0; high = 100; }
        if (high == low) { low = Math.Max(0, low - 1); high += 1; }
        var brush = Percent ? Blue : Gold;
        var pen = Percent ? InventoryPen : CoinPen;
        Point? previous = null;
        for (var i = 0; i < samples.Length; i++)
        {
            if (samples[i] is not double value || !double.IsFinite(value)) { previous = null; continue; }
            var point = new Point(pad + (samples.Length == 1 ? w / 2 : i * w / (samples.Length - 1)),
                pad + h * (1 - Math.Clamp((value - low) / (high - low), 0, 1)));
            if (previous is Point last) context.DrawLine(pen, last, point);
            else context.DrawEllipse(brush, null, point, 2.5, 2.5);
            previous = point;
        }
        if (previous is Point end)
        {
            var glow = Math.Clamp(GetValue(PointGlowProperty), 0, 1);
            if (glow > 0)
            {
                using (context.PushOpacity(glow * .36))
                    context.DrawEllipse(brush, null, end, 4 + 2 * glow, 4 + 2 * glow);
            }
            context.DrawEllipse(brush, null, end, 3, 3);
        }
    }
}
