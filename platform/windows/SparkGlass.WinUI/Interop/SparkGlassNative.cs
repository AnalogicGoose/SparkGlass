using System.Runtime.InteropServices;

namespace SparkGlass.WinUI.Interop;

public enum SGResult : int
{
    Ok = 0,
    ErrorNullPointer = -1,
    ErrorInvalidStructSize = -2,
    ErrorPanic = -3,
    ErrorInvalidTexture = -4,
    ErrorInvalidArgument = -5,
}

public enum SGQuality : int
{
    Ultra = 0,
    High = 1,
    Medium = 2,
    Low = 3,
    Fallback = 4,
}

public enum SGPreset : int
{
    Sidebar = 0,
    SidebarOverlay = 1,
    SidePanel = 2,
    PlayerPill = 3,
    PlayerStacked = 4,
    SearchPill = 5,
    SegmentedPill = 6,
    Capsule = 7,
    Circle = 8,
    ClearCapsule = 9,
    ClearCircle = 10,
    Card = 11,
    Menu = 12,
}

public enum SGStyle : int
{
    Thin = 0,
    Regular = 1,
    Prominent = 2,
    Control = 3,
    Navigation = 4,
}

[StructLayout(LayoutKind.Sequential)]
public struct SGGlassElement
{
    public ulong Id;
    public float CenterX;
    public float CenterY;
    public float SizeX;
    public float SizeY;
    public float Radius;
    public float Smoothing;
    public float RefractionStrength;
    public float Depth;
    public float Dispersion;
    public float FrostRadius;
    public float LightIntensity;
    public float LightAngleDegrees;
    public float LightSplay;
    public float TintOpacity;
    public byte DarkTint;
    public float ShadowStrength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct SGFrame
{
    public nuint StructSize;
    public float Width;
    public float Height;
    public SGQuality Quality;
    public byte ReducedTransparency;
    public byte ReducedMotion;
    public SGGlassElement* Elements;
    public nuint ElementCount;
}

[StructLayout(LayoutKind.Sequential)]
public struct SGColor
{
    public float R;
    public float G;
    public float B;
    public float A;
}

[StructLayout(LayoutKind.Sequential)]
public struct SGMenuShadow
{
    public float OffsetX;
    public float OffsetY;
    public float Blur;
    public float Spread;
    public SGColor Color;
}

[StructLayout(LayoutKind.Sequential)]
public struct SGMenuMetrics
{
    public float PanelRadius;
    public float PanelInset;
    public float MinWidth;
    public float RowPaddingX;
    public float RowPaddingY;
    public float RowMinHeight;
    public float GlyphSize;
    public float GlyphGap;
    public float HighlightRadius;
    public float SeparatorInsetX;
    public float SeparatorInsetY;
    public float SeparatorThickness;
}

[StructLayout(LayoutKind.Sequential)]
public struct SGMenuStyle
{
    public nuint StructSize;
    public byte DarkMode;
    public SGColor Text;
    public float GlyphOpacity;
    public float DisabledOpacity;
    public SGColor Separator;
    public SGColor HighlightFill;
    public SGColor HighlightText;
    public float HighlightRadius;
    public SGMenuShadow Shadow0;
    public SGMenuShadow Shadow1;
    public SGColor FallbackTint;
    public float FallbackBlurRadius;
    public SGMenuMetrics Metrics;
}

[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
public unsafe delegate nint SGGlProc(byte* name);

internal static unsafe class SparkGlassNative
{
    private const string DllName = "spark_glass.dll";

    static SparkGlassNative()
    {
        if (sizeof(SGFrame) != 40)
        {
            throw new InvalidOperationException($"Unexpected SGFrame size: {sizeof(SGFrame)} (expected 40 on x64).");
        }
    }

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern nint sg_create(nint loader, float width, float height);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern void sg_destroy(nint ctx);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_resize(nint ctx, float width, float height);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern ulong sg_import_gl_texture(nint ctx, uint glTextureId, float width, float height);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern void sg_release_texture(nint ctx, ulong handle);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_set_backdrop(nint ctx, ulong texture);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_render_frame(nint ctx, SGFrame* frame);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_present(nint ctx, int dstWidth, int dstHeight);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern byte* sg_last_error(nint ctx);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern byte* sg_last_create_error();

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_preset_element(
        SGPreset preset,
        ulong id,
        float centerX,
        float centerY,
        float sizeX,
        float sizeY,
        byte darkMode,
        float tint,
        float scale,
        SGGlassElement* outElement);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_style_element(
        SGStyle style,
        ulong id,
        float centerX,
        float centerY,
        float sizeX,
        float sizeY,
        float radius,
        float smoothing,
        byte darkMode,
        float tint,
        float scale,
        SGGlassElement* outElement);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    public static extern SGResult sg_menu_style(byte darkMode, SGMenuStyle* outStyle);

    public static string? GetLastError(nint ctx)
    {
        byte* ptr = sg_last_error(ctx);
        return ptr == null ? null : Marshal.PtrToStringUTF8((nint)ptr);
    }

    public static string? GetLastCreateError()
    {
        byte* ptr = sg_last_create_error();
        return ptr == null ? null : Marshal.PtrToStringUTF8((nint)ptr);
    }
}
