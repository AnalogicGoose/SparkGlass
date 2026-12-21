using System.Diagnostics;
using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using SparkGlass.WinUI.Interop;
using Windows.Graphics;

namespace SparkGlass.WinUI.Compare;

public sealed partial class MainWindow : Window
{
    private ShowcaseSceneKind _scene = ShowcaseSceneKind.GoosicShell;
    private bool _darkMode = true;
    private float _tint = 1.0f;
    private int _bgIndex;
    private bool _reducedTransparency;
    private bool _playing = true;
    private bool _syncingUi;
    private readonly bool _initialized;

    private readonly (byte[] Rgba, int Width, int Height)[] _backgrounds = new (byte[], int, int)[4];
    private bool _backgroundsLoaded;
    private byte[]? _lastPureRgba;
    private int _lastPureW;
    private int _lastPureH;

    public MainWindow(string? initialMode = null)
    {
        InitializeComponent();
        _initialized = true;
        AppWindow.Resize(new SizeInt32(1560, 920));

        if (string.Equals(initialMode, "overlay", StringComparison.OrdinalIgnoreCase))
        {
            ApplyMode(overlay: true);
        }

        _ = LoadBackdropsAndRefreshAsync();
    }

    private async Task LoadBackdropsAndRefreshAsync()
    {
        string assetsDir = Path.Combine(AppContext.BaseDirectory, "assets");
        for (int i = 0; i < 4; i++)
        {
            string path = Path.Combine(assetsDir, $"image{i + 1}.jpg");
            _backgrounds[i] = await ReferenceCaptureRunner.DecodeImageRgbaAsync(path);
        }
        _backgroundsLoaded = true;

        ApplyActiveBackdrop();
        SyncOverlayTokens();
        await RefreshPureReferenceAsync();
    }

    private void ApplyActiveBackdrop()
    {
        if (!_backgroundsLoaded)
        {
            return;
        }
        var (rgba, w, h) = _backgrounds[_bgIndex];
        CompareGlassPanel.SetBackdropRgba8(rgba, w, h);
        OverlayGlassPanel.SetBackdropRgba8(rgba, w, h);
    }

    private void RefreshAll()
    {
        if (!_initialized) return;
        CompareGlassPanel.Invalidate();
        OverlayGlassPanel.Invalidate();
        SyncOverlayTokens();
        _ = RefreshPureReferenceAsync();
    }

    private async Task RefreshPureReferenceAsync()
    {
        if (CompareRoot.Visibility != Visibility.Visible)
        {
            return;
        }

        int w = CompareGlassPanel.PixelWidth > 0 ? CompareGlassPanel.PixelWidth : 960;
        int h = CompareGlassPanel.PixelHeight > 0 ? CompareGlassPanel.PixelHeight : 600;
        float scale = CompareGlassPanel.CompositionScale;

        try
        {
            PureStatusText.Text = $"Capturing {w}x{h}...";
            (byte[] rgba, int rw, int rh) = await ReferenceCaptureRunner.CapturePureSparkGlassAsync(
                _scene, w, h, _darkMode, _tint, _bgIndex, _reducedTransparency, scale);
            _lastPureRgba = rgba;
            _lastPureW = rw;
            _lastPureH = rh;
            PureImage.Source = ReferenceCaptureRunner.CreateBitmapFromRgba(rgba, rw, rh);
            PureStatusText.Text = $"{rw}x{rh} WGL";
            ComputeAndShowDiff();
        }
        catch (Exception ex)
        {
            PureStatusText.Text = ex.Message;
        }
    }

    private void ComputeAndShowDiff()
    {
        if (_lastPureRgba is null)
        {
            return;
        }
        byte[]? winUiRgba = CompareGlassPanel.ReadBackRgbaTopDown();
        if (winUiRgba is null ||
            CompareGlassPanel.PixelWidth != _lastPureW ||
            CompareGlassPanel.PixelHeight != _lastPureH)
        {
            MetricsText.Text = "RMSE: size mismatch";
            return;
        }

        PixelDiffMetrics diff = ReferenceCaptureRunner.CompareRgba(_lastPureRgba, winUiRgba, _lastPureW, _lastPureH);
        MetricsText.Text = $"RMSE: {diff.RmsePercent:F4}% | Max Δ: {diff.MaxChannelDelta}";
        HeatmapImage.Source = ReferenceCaptureRunner.CreateBitmapFromBgra(diff.HeatmapBgra, _lastPureW, _lastPureH);
    }

    private void SyncOverlayTokens()
    {
        OverlayAppearanceVal.Text = _darkMode ? "Dark" : "Light";
        OverlayTintVal.Text = $"{MathF.Round(_tint * 100.0f)}%";

        bool showMenu = _scene == ShowcaseSceneKind.GlassMenuDemo;
        OverlayMenuHost.Visibility = showMenu ? Visibility.Visible : Visibility.Collapsed;
        if (showMenu)
        {
            SGMenuStyle menu = GlassMenuStyle.Get(_darkMode);
            MenuRowHighlight.Background = menu.HighlightFill.ToBrush();
            MenuRow0Icon.Foreground = menu.HighlightText.ToBrush();
            MenuRow0Text.Foreground = menu.HighlightText.ToBrush();

            SolidColorBrush textBrush = menu.Text.ToBrush();
            SolidColorBrush glyphBrush = menu.Text.ToBrush(menu.GlyphOpacity);
            MenuRow1Icon.Foreground = glyphBrush;
            MenuRow1Text.Foreground = textBrush;
            MenuRow2Icon.Foreground = glyphBrush;
            MenuRow2Text.Foreground = textBrush;
            MenuRow3Icon.Foreground = glyphBrush;
            MenuRow3Text.Foreground = textBrush;
            MenuRow4Icon.Foreground = glyphBrush;
            MenuRow4Text.Foreground = textBrush;
            MenuSeparator.Background = menu.Separator.ToBrush();
        }
    }

    private void ApplyMode(bool overlay)
    {
        ModeCompareBtn.IsChecked = !overlay;
        ModeOverlayBtn.IsChecked = overlay;
        CompareRoot.Visibility = overlay ? Visibility.Collapsed : Visibility.Visible;
        OverlayRoot.Visibility = overlay ? Visibility.Visible : Visibility.Collapsed;
    }

    private void OnModeCompareClick(object sender, RoutedEventArgs e)
    {
        ApplyMode(overlay: false);
        RefreshAll();
    }

    private void OnModeOverlayClick(object sender, RoutedEventArgs e)
    {
        ApplyMode(overlay: true);
        RefreshAll();
    }

    private void OnSceneChanged(object sender, SelectionChangedEventArgs e)
    {
        if (!_initialized) return;
        if (SceneCombo.SelectedItem is ComboBoxItem item && item.Tag is string tag &&
            Enum.TryParse<ShowcaseSceneKind>(tag, out var parsed))
        {
            _scene = parsed;
            RefreshAll();
        }
    }

    private void OnDarkToggleClick(object sender, RoutedEventArgs e)
    {
        _darkMode = !_darkMode;
        DarkToggle.IsChecked = _darkMode;
        DarkToggle.Content = _darkMode ? "Dark" : "Light";
        RefreshAll();
    }

    private void OnTintChanged(object sender, RangeBaseValueChangedEventArgs e)
    {
        if (!_initialized || _syncingUi) return;
        _syncingUi = true;
        _tint = (float)(e.NewValue / 100.0);
        TintLabel.Text = $"{e.NewValue:0}%";
        OverlayTintSlider.Value = e.NewValue;
        _syncingUi = false;
        RefreshAll();
    }

    private void OnOverlayTintChanged(object sender, RangeBaseValueChangedEventArgs e)
    {
        if (!_initialized || _syncingUi) return;
        _syncingUi = true;
        _tint = (float)(e.NewValue / 100.0);
        TintSlider.Value = e.NewValue;
        TintLabel.Text = $"{e.NewValue:0}%";
        _syncingUi = false;
        RefreshAll();
    }

    private void OnBgChanged(object sender, SelectionChangedEventArgs e)
    {
        if (!_initialized || BgCombo.SelectedIndex < 0) return;
        _bgIndex = BgCombo.SelectedIndex % 4;
        ApplyActiveBackdrop();
        RefreshAll();
    }

    private void OnRtToggleClick(object sender, RoutedEventArgs e)
    {
        _reducedTransparency = RtToggle.IsChecked == true;
        _syncingUi = true;
        OverlayRtSwitch.IsOn = _reducedTransparency;
        _syncingUi = false;
        RefreshAll();
    }

    private void OnOverlayRtToggled(object sender, RoutedEventArgs e)
    {
        if (!_initialized || _syncingUi) return;
        _reducedTransparency = OverlayRtSwitch.IsOn;
        RtToggle.IsChecked = _reducedTransparency;
        RefreshAll();
    }

    private async void OnCompareClick(object sender, RoutedEventArgs e)
    {
        await RefreshPureReferenceAsync();
    }

    private void OnHeatmapToggleClick(object sender, RoutedEventArgs e)
    {
        bool show = HeatmapToggle.IsChecked == true;
        HeatmapPane.Visibility = show ? Visibility.Visible : Visibility.Collapsed;
        HeatmapColumn.Width = show ? new GridLength(1, GridUnitType.Star) : new GridLength(0);
    }

    private void OnLaunchSandboxClick(object sender, RoutedEventArgs e)
    {
        string? exe = ReferenceCaptureRunner.FindSandboxExe();
        if (exe is null)
        {
            PureStatusText.Text = "sandbox.exe not found";
            return;
        }
        Process.Start(new ProcessStartInfo(exe) { UseShellExecute = true });
    }

    private void OnOverlaySceneButtonClick(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && btn.Tag is string tag && Enum.TryParse<ShowcaseSceneKind>(tag, out var parsed))
        {
            _scene = parsed;
            SceneCombo.SelectedIndex = (int)parsed;
            RefreshAll();
        }
    }

    private void OnOverlayDarkClick(object sender, RoutedEventArgs e)
    {
        _darkMode = true;
        DarkToggle.IsChecked = true;
        DarkToggle.Content = "Dark";
        RefreshAll();
    }

    private void OnOverlayLightClick(object sender, RoutedEventArgs e)
    {
        _darkMode = false;
        DarkToggle.IsChecked = false;
        DarkToggle.Content = "Light";
        RefreshAll();
    }

    private void OnOverlayCycleBgClick(object sender, RoutedEventArgs e)
    {
        _bgIndex = (_bgIndex + 1) % 4;
        BgCombo.SelectedIndex = _bgIndex;
    }

    private void OnOverlayPlayClick(object sender, RoutedEventArgs e)
    {
        _playing = !_playing;
        OverlayPlayIcon.Glyph = _playing ? "\uE769" : "\uE768";
    }

    private void OnCompareFrameRequested(object? sender, SparkGlassFrameRequest e)
    {
        e.ReducedTransparency = _reducedTransparency;
        e.Elements.AddRange(ShowcaseScenes.Build(_scene, e.WidthPx, e.HeightPx, _darkMode, _tint, e.Scale));
    }

    private void OnOverlayFrameRequested(object? sender, SparkGlassFrameRequest e)
    {
        e.ReducedTransparency = _reducedTransparency;
        e.Elements.AddRange(ShowcaseScenes.Build(_scene, e.WidthPx, e.HeightPx, _darkMode, _tint, e.Scale));
    }
}
