using Avalonia;
using Avalonia.Controls;
using Avalonia.Media;

namespace Snowball.Desktop.Controls;

public sealed class ObservationChart : Control
{
    public static readonly StyledProperty<double?[]?> SamplesProperty =
        AvaloniaProperty.Register<ObservationChart, double?[]?>(nameof(Samples));
    public static readonly StyledProperty<bool> PercentProperty =
        AvaloniaProperty.Register<ObservationChart, bool>(nameof(Percent));
    public double?[]? Samples { get => GetValue(SamplesProperty); set => SetValue(SamplesProperty, value); }
    public bool Percent { get => GetValue(PercentProperty); set => SetValue(PercentProperty, value); }
    private static readonly IBrush GridBrush = new SolidColorBrush(Color.Parse("#2A3548"));
    private static readonly IBrush Blue = new SolidColorBrush(Color.Parse("#82D6FA"));
    private static readonly IBrush Gold = new SolidColorBrush(Color.Parse("#EDBD79"));
    static ObservationChart() => AffectsRender<ObservationChart>(SamplesProperty, PercentProperty);
    public override void Render(DrawingContext context)
    {
        base.Render(context);
        var width = Bounds.Width; var height = Bounds.Height;
        if (width < 16 || height < 16) return;
        const double pad = 6;
        var w = width - 2 * pad; var h = height - 2 * pad;
        var grid = new Pen(GridBrush, 1);
        for (int i = 0; i <= 4; i++)
            context.DrawLine(grid, new Point(pad, pad + i * h / 4), new Point(pad + w, pad + i * h / 4));
        var samples = Samples;
        if (samples is null || samples.Length == 0) return;
        var valid = samples.Where(v => v.HasValue && double.IsFinite(v.Value)).Select(v => v!.Value).ToArray();
        if (valid.Length == 0) return;
        var low = Percent ? 0 : valid.Min();
        var high = Percent ? 100 : valid.Max();
        if (high == low) { low = Math.Max(0, low - 1); high += 1; }
        var brush = Percent ? Blue : Gold;
        var pen = new Pen(brush, 2);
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
        if (previous is Point end) context.DrawEllipse(brush, null, end, 3, 3);
    }
}
