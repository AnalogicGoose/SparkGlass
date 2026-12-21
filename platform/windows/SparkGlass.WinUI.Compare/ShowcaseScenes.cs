using SparkGlass.WinUI.Interop;

namespace SparkGlass.WinUI.Compare;

public enum ShowcaseSceneKind
{
    GoosicShell,
    GoosicFullPlayer,
    GoosicPresetGallery,
    ClassicReference,
    GlassMenuDemo,
}

public static class ShowcaseScenes
{
    public static string EnvName(this ShowcaseSceneKind kind) => kind switch
    {
        ShowcaseSceneKind.GoosicShell => "goosic_shell",
        ShowcaseSceneKind.GoosicFullPlayer => "goosic_full_player",
        ShowcaseSceneKind.GoosicPresetGallery => "goosic_preset_gallery",
        ShowcaseSceneKind.ClassicReference => "classic_reference",
        ShowcaseSceneKind.GlassMenuDemo => "goosic_shell",
        _ => "goosic_shell",
    };

    public static string Label(this ShowcaseSceneKind kind) => kind switch
    {
        ShowcaseSceneKind.GoosicShell => "Goosic Shell",
        ShowcaseSceneKind.GoosicFullPlayer => "Full Player",
        ShowcaseSceneKind.GoosicPresetGallery => "Preset Gallery",
        ShowcaseSceneKind.ClassicReference => "Classic Reference",
        ShowcaseSceneKind.GlassMenuDemo => "Glass Menu",
        _ => "Goosic Shell",
    };

    public static List<SGGlassElement> Build(
        ShowcaseSceneKind kind,
        float width,
        float height,
        bool darkMode,
        float tint,
        float scale)
    {
        scale = Math.Max(1.0f, scale);
        return kind switch
        {
            ShowcaseSceneKind.GoosicShell => BuildGoosicShell(width, height, darkMode, tint, scale),
            ShowcaseSceneKind.GoosicFullPlayer => BuildGoosicFullPlayer(width, height, darkMode, tint, scale),
            ShowcaseSceneKind.GoosicPresetGallery => BuildGoosicPresetGallery(width, height, darkMode, tint, scale),
            ShowcaseSceneKind.ClassicReference => BuildClassicReference(width, height, darkMode),
            ShowcaseSceneKind.GlassMenuDemo => BuildGlassMenuDemo(width, height, darkMode, tint, scale),
            _ => BuildGoosicShell(width, height, darkMode, tint, scale),
        };
    }

    private static List<SGGlassElement> BuildGoosicShell(float width, float height, bool darkMode, float tint, float scale)
    {
        float sidebarW = 240.0f * scale;
        float contentCx = sidebarW + (width - sidebarW) * 0.5f;
        float topY = 46.0f * scale;
        return
        [
            GlassElement.FromPreset(GlassPreset.Sidebar, 1, sidebarW * 0.5f, height * 0.5f, sidebarW, height, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.SearchPill, 2, contentCx, topY, 360.0f * scale, 44.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.Circle, 3, width - 88.0f * scale, topY, 40.0f * scale, 40.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.Circle, 4, width - 36.0f * scale, topY, 40.0f * scale, 40.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.Card, 5, contentCx, height * 0.5f, 460.0f * scale, 260.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.PlayerPill, 6, contentCx, height - 62.0f * scale, 560.0f * scale, 68.0f * scale, darkMode, tint, scale),
        ];
    }

    private static List<SGGlassElement> BuildGoosicFullPlayer(float width, float height, bool darkMode, float tint, float scale)
    {
        float topY = 46.0f * scale;
        float bottomY = height - 68.0f * scale;
        return
        [
            GlassElement.FromPreset(GlassPreset.ClearCapsule, 1, 84.0f * scale, topY, 112.0f * scale, 40.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCircle, 2, width - 96.0f * scale, topY, 40.0f * scale, 40.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCircle, 3, width - 44.0f * scale, topY, 40.0f * scale, 40.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCircle, 4, width * 0.5f - 208.0f * scale, bottomY, 48.0f * scale, 48.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCapsule, 5, width * 0.5f, bottomY, 320.0f * scale, 64.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCircle, 6, width * 0.5f + 208.0f * scale, bottomY, 48.0f * scale, 48.0f * scale, darkMode, tint, scale),
        ];
    }

    private static List<SGGlassElement> BuildGoosicPresetGallery(float width, float height, bool darkMode, float tint, float scale)
    {
        float row1Y = height * 0.34f;
        float row2Y = height * 0.70f;
        return
        [
            GlassElement.FromPreset(GlassPreset.Sidebar, 1, width * 0.16f, row1Y, 170.0f * scale, 220.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.Card, 2, width * 0.39f, row1Y, 260.0f * scale, 180.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.PlayerStacked, 3, width * 0.64f, row1Y, 260.0f * scale, 112.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.Circle, 4, width * 0.85f, row1Y, 64.0f * scale, 64.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.PlayerPill, 5, width * 0.22f, row2Y, 300.0f * scale, 64.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.SearchPill, 6, width * 0.48f, row2Y, 230.0f * scale, 46.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.SegmentedPill, 7, width * 0.69f, row2Y, 190.0f * scale, 42.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCapsule, 8, width * 0.86f, row2Y - 34.0f * scale, 140.0f * scale, 44.0f * scale, darkMode, tint, scale),
            GlassElement.FromPreset(GlassPreset.ClearCircle, 9, width * 0.86f, row2Y + 34.0f * scale, 48.0f * scale, 48.0f * scale, darkMode, tint, scale),
        ];
    }

    private static List<SGGlassElement> BuildClassicReference(float width, float height, bool darkMode) =>
    [
        GlassElement.FromStyle(GlassStyle.Regular, 1, width * 0.5f, height * 0.4f, 640.0f, 498.0f, 34.0f, 0.6f, darkMode, 1.0f, 1.0f),
        GlassElement.FromStyle(GlassStyle.Control, 2, width * 0.5f, height * 0.86f, 380.0f, 88.0f, 44.0f, 0.0f, darkMode, 1.0f, 1.0f),
    ];

    private static List<SGGlassElement> BuildGlassMenuDemo(float width, float height, bool darkMode, float tint, float scale)
    {
        var list = BuildGoosicShell(width, height, darkMode, tint, scale);
        list.Add(GlassElement.FromPreset(
            GlassPreset.Menu,
            99,
            width - 148.0f * scale,
            196.0f * scale,
            232.0f * scale,
            236.0f * scale,
            darkMode,
            tint,
            scale));
        return list;
    }
}
