using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using SparkGlass.WinUI.Interop;

namespace SparkGlass.WinUI;

public sealed class SparkGlassFrameRequest
{
    public required int WidthPx { get; init; }
    public required int HeightPx { get; init; }
    public required float Scale { get; init; }
    public List<SGGlassElement> Elements { get; } = [];
    public GlassQuality Quality { get; set; } = GlassQuality.High;
    public bool ReducedTransparency { get; set; }
    public bool ReducedMotion { get; set; }
}

/// <summary>
/// Reusable WinUI 3 panel that hosts a SparkGlass-rendered SwapChainPanel
/// behind arbitrary XAML overlay Content.
/// </summary>
[ContentProperty(Name = nameof(OverlayContent))]
public sealed class SparkGlassPanel : Grid
{
    private readonly SwapChainPanel _swapChainPanel = new();
    private readonly ContentPresenter _overlayPresenter = new()
    {
        HorizontalAlignment = HorizontalAlignment.Stretch,
        VerticalAlignment = VerticalAlignment.Stretch,
    };

    private SparkGlassHost? _host;
    private byte[]? _pendingBackdropRgba;
    private int _pendingBackdropWidth;
    private int _pendingBackdropHeight;

    public event EventHandler<SparkGlassFrameRequest>? FrameRequested;

    public UIElement? OverlayContent
    {
        get => _overlayPresenter.Content as UIElement;
        set => _overlayPresenter.Content = value;
    }

    public int PixelWidth => _host?.WidthPx ?? 0;
    public int PixelHeight => _host?.HeightPx ?? 0;
    public float CompositionScale => _swapChainPanel.CompositionScaleX > 0 ? _swapChainPanel.CompositionScaleX : 1.0f;

    public SparkGlassPanel()
    {
        Children.Add(_swapChainPanel);
        Children.Add(_overlayPresenter);

        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
        _swapChainPanel.SizeChanged += OnSwapChainSizeChanged;
        _swapChainPanel.CompositionScaleChanged += OnCompositionScaleChanged;
    }

    public void SetBackdropRgba8(ReadOnlySpan<byte> rgbaTopDown, int width, int height)
    {
        _pendingBackdropRgba = rgbaTopDown.ToArray();
        _pendingBackdropWidth = width;
        _pendingBackdropHeight = height;

        if (_host is { IsInitialized: true })
        {
            _host.UploadRgba8Backdrop(_pendingBackdropRgba, _pendingBackdropWidth, _pendingBackdropHeight);
            RenderNow();
        }
    }

    public void Invalidate() => RenderNow();

    public byte[]? ReadBackRgbaTopDown()
        => _host is { IsInitialized: true } ? _host.ReadBackRgbaTopDown() : null;

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        EnsureInitializedAndRender();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _host?.Dispose();
        _host = null;
    }

    private void OnSwapChainSizeChanged(object sender, SizeChangedEventArgs e)
    {
        EnsureInitializedAndRender();
    }

    private void OnCompositionScaleChanged(SwapChainPanel sender, object args)
    {
        EnsureInitializedAndRender();
    }

    private void EnsureInitializedAndRender()
    {
        if (!IsLoaded)
        {
            return;
        }

        float scaleX = Math.Max(1.0f, _swapChainPanel.CompositionScaleX);
        float scaleY = Math.Max(1.0f, _swapChainPanel.CompositionScaleY);
        int widthPx = (int)MathF.Round((float)_swapChainPanel.ActualWidth * scaleX);
        int heightPx = (int)MathF.Round((float)_swapChainPanel.ActualHeight * scaleY);
        if (widthPx <= 0 || heightPx <= 0)
        {
            return;
        }

        if (_host is null)
        {
            _host = new SparkGlassHost();
            _host.Initialize(_swapChainPanel, widthPx, heightPx, scaleX, scaleY);
            if (_pendingBackdropRgba is not null)
            {
                _host.UploadRgba8Backdrop(_pendingBackdropRgba, _pendingBackdropWidth, _pendingBackdropHeight);
            }
        }
        else
        {
            _host.Resize(widthPx, heightPx, scaleX, scaleY);
        }

        RenderNow();
    }

    private void RenderNow()
    {
        if (_host is not { IsInitialized: true })
        {
            return;
        }

        var request = new SparkGlassFrameRequest
        {
            WidthPx = _host.WidthPx,
            HeightPx = _host.HeightPx,
            Scale = Math.Max(1.0f, _host.ScaleX),
        };
        FrameRequested?.Invoke(this, request);
        _host.RenderFrame(
            System.Runtime.InteropServices.CollectionsMarshal.AsSpan(request.Elements),
            request.Quality,
            request.ReducedTransparency,
            request.ReducedMotion);
    }
}
