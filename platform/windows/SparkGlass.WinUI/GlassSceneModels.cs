using Microsoft.UI;
using Microsoft.UI.Xaml.Media;
using SparkGlass.WinUI.Interop;
using Windows.UI;

namespace SparkGlass.WinUI;

public enum GlassQuality
{
    Ultra = SGQuality.Ultra,
    High = SGQuality.High,
    Medium = SGQuality.Medium,
    Low = SGQuality.Low,
    Fallback = SGQuality.Fallback,
}

public enum GlassPreset
{
    Sidebar = SGPreset.Sidebar,
    SidebarOverlay = SGPreset.SidebarOverlay,
    SidePanel = SGPreset.SidePanel,
    PlayerPill = SGPreset.PlayerPill,
    PlayerStacked = SGPreset.PlayerStacked,
    SearchPill = SGPreset.SearchPill,
    SegmentedPill = SGPreset.SegmentedPill,
    Capsule = SGPreset.Capsule,
    Circle = SGPreset.Circle,
    ClearCapsule = SGPreset.ClearCapsule,
    ClearCircle = SGPreset.ClearCircle,
    Card = SGPreset.Card,
    Menu = SGPreset.Menu,
}

public enum GlassStyle
{
    Thin = SGStyle.Thin,
    Regular = SGStyle.Regular,
    Prominent = SGStyle.Prominent,
    Control = SGStyle.Control,
    Navigation = SGStyle.Navigation,
}

public static unsafe class GlassElement
{
    public static SGGlassElement FromPreset(
        GlassPreset preset,
        ulong id,
        float centerX,
        float centerY,
        float sizeX,
        float sizeY,
        bool darkMode,
        float tint = 1.0f,
        float scale = 1.0f)
    {
        SGGlassElement element = default;
        SGResult res = SparkGlassNative.sg_preset_element(
            (SGPreset)preset,
            id,
            centerX,
            centerY,
            sizeX,
            sizeY,
            darkMode ? (byte)1 : (byte)0,
            tint,
            scale,
            &element);
        if (res != SGResult.Ok)
        {
            throw new InvalidOperationException($"sg_preset_element failed: {res}");
        }
        return element;
    }

    public static SGGlassElement FromStyle(
        GlassStyle style,
        ulong id,
        float centerX,
        float centerY,
        float sizeX,
        float sizeY,
        float radius,
        float smoothing,
        bool darkMode,
        float tint = 1.0f,
        float scale = 1.0f)
    {
        SGGlassElement element = default;
        SGResult res = SparkGlassNative.sg_style_element(
            (SGStyle)style,
            id,
            centerX,
            centerY,
            sizeX,
            sizeY,
            radius,
            smoothing,
            darkMode ? (byte)1 : (byte)0,
            tint,
            scale,
            &element);
        if (res != SGResult.Ok)
        {
            throw new InvalidOperationException($"sg_style_element failed: {res}");
        }
        return element;
    }
}

public static unsafe class GlassMenuStyle
{
    public static SGMenuStyle Get(bool darkMode)
    {
        SGMenuStyle style = new() { StructSize = (nuint)sizeof(SGMenuStyle) };
        SGResult res = SparkGlassNative.sg_menu_style(darkMode ? (byte)1 : (byte)0, &style);
        if (res != SGResult.Ok)
        {
            throw new InvalidOperationException($"sg_menu_style failed: {res}");
        }
        return style;
    }

    public static Color ToWinUIColor(this SGColor color, float alphaScale = 1.0f)
    {
        byte ClampByte(float v) => (byte)Math.Clamp((int)MathF.Round(v * 255.0f), 0, 255);
        return ColorHelper.FromArgb(
            ClampByte(color.A * alphaScale),
            ClampByte(color.R),
            ClampByte(color.G),
            ClampByte(color.B));
    }

    public static SolidColorBrush ToBrush(this SGColor color, float alphaScale = 1.0f)
        => new(color.ToWinUIColor(alphaScale));
}
