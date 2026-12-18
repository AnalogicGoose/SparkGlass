//! Shared GoosicReborn showcase scenes for the SparkGlass example windows.
//!
//! `sandbox`, `gtk_glarea`, `gtk_glarea_overlay`, and `ffi_smoke` all start on
//! [`ShowcaseScene::GoosicShell`] with `(dark_mode = true, tint = 1.0, scale = 1.0)`
//! over [`BACKGROUNDS[0]`] so cross-backend captures remain byte-identical.

#![allow(dead_code)]

use spark_glass::{
    GlassGeometry, GlassInteraction, GlassPreset, GlassScene, GlassStyle, GlassSurface, glam::vec2,
    preset,
};

pub const BACKGROUNDS: [&[u8]; 4] = [
    include_bytes!("../../assets/image1.jpg"),
    include_bytes!("../../assets/image2.jpg"),
    include_bytes!("../../assets/image3.jpg"),
    include_bytes!("../../assets/image4.jpg"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShowcaseScene {
    #[default]
    GoosicShell,
    GoosicFullPlayer,
    GoosicPresetGallery,
    ClassicReference,
}

impl ShowcaseScene {
    pub const ALL: [ShowcaseScene; 4] = [
        Self::GoosicShell,
        Self::GoosicFullPlayer,
        Self::GoosicPresetGallery,
        Self::ClassicReference,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::GoosicShell => "Goosic Shell",
            Self::GoosicFullPlayer => "Goosic Full Player",
            Self::GoosicPresetGallery => "Goosic Preset Gallery",
            Self::ClassicReference => "Classic Reference",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&s| s == self)
            .expect("self is in ALL")
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

pub fn build_showcase_scene(
    kind: ShowcaseScene,
    width: f32,
    height: f32,
    dark_mode: bool,
    tint: f32,
    scale: f32,
) -> GlassScene {
    let scale = scale.max(1.0);
    let surfaces = match kind {
        ShowcaseScene::GoosicShell => build_goosic_shell(width, height, dark_mode, tint, scale),
        ShowcaseScene::GoosicFullPlayer => {
            build_goosic_full_player(width, height, dark_mode, tint, scale)
        }
        ShowcaseScene::GoosicPresetGallery => {
            build_goosic_preset_gallery(width, height, dark_mode, tint, scale)
        }
        ShowcaseScene::ClassicReference => build_classic_reference(width, height, dark_mode),
    };
    GlassScene::new(surfaces)
}

fn build_goosic_shell(
    width: f32,
    height: f32,
    dark_mode: bool,
    tint: f32,
    scale: f32,
) -> Vec<GlassSurface> {
    let sidebar_w = 240.0 * scale;
    let content_cx = sidebar_w + (width - sidebar_w) * 0.5;
    let top_y = 46.0 * scale;
    vec![
        GlassPreset::Sidebar.build_surface(
            1,
            vec2(sidebar_w * 0.5, height * 0.5),
            vec2(sidebar_w, height),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::SearchPill.build_surface(
            2,
            vec2(content_cx, top_y),
            vec2(360.0 * scale, 44.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::Circle.build_surface(
            3,
            vec2(width - 88.0 * scale, top_y),
            vec2(40.0 * scale, 40.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::Circle.build_surface(
            4,
            vec2(width - 36.0 * scale, top_y),
            vec2(40.0 * scale, 40.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::Card.build_surface(
            5,
            vec2(content_cx, height * 0.45),
            vec2(460.0 * scale, 260.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::PlayerPill.build_surface(
            6,
            vec2(content_cx, height - 62.0 * scale),
            vec2(560.0 * scale, 68.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
    ]
}

fn build_goosic_full_player(
    width: f32,
    height: f32,
    dark_mode: bool,
    tint: f32,
    scale: f32,
) -> Vec<GlassSurface> {
    let top_y = 46.0 * scale;
    let bottom_y = height - 68.0 * scale;
    vec![
        GlassPreset::ClearCapsule.build_surface(
            1,
            vec2(84.0 * scale, top_y),
            vec2(112.0 * scale, 40.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCircle.build_surface(
            2,
            vec2(width - 96.0 * scale, top_y),
            vec2(40.0 * scale, 40.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCircle.build_surface(
            3,
            vec2(width - 44.0 * scale, top_y),
            vec2(40.0 * scale, 40.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCircle.build_surface(
            4,
            vec2(width * 0.5 - 208.0 * scale, bottom_y),
            vec2(48.0 * scale, 48.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCapsule.build_surface(
            5,
            vec2(width * 0.5, bottom_y),
            vec2(320.0 * scale, 64.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCircle.build_surface(
            6,
            vec2(width * 0.5 + 208.0 * scale, bottom_y),
            vec2(48.0 * scale, 48.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
    ]
}

fn build_goosic_preset_gallery(
    width: f32,
    height: f32,
    dark_mode: bool,
    tint: f32,
    scale: f32,
) -> Vec<GlassSurface> {
    let row1_y = height * 0.34;
    let row2_y = height * 0.70;
    vec![
        GlassPreset::Sidebar.build_surface(
            1,
            vec2(width * 0.16, row1_y),
            vec2(170.0 * scale, 220.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::Card.build_surface(
            2,
            vec2(width * 0.39, row1_y),
            vec2(260.0 * scale, 180.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::PlayerStacked.build_surface(
            3,
            vec2(width * 0.64, row1_y),
            vec2(260.0 * scale, 112.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::Circle.build_surface(
            4,
            vec2(width * 0.85, row1_y),
            vec2(64.0 * scale, 64.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::PlayerPill.build_surface(
            5,
            vec2(width * 0.22, row2_y),
            vec2(300.0 * scale, 64.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::SearchPill.build_surface(
            6,
            vec2(width * 0.48, row2_y),
            vec2(230.0 * scale, 46.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::SegmentedPill.build_surface(
            7,
            vec2(width * 0.69, row2_y),
            vec2(190.0 * scale, 42.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCapsule.build_surface(
            8,
            vec2(width * 0.86, row2_y - 34.0 * scale),
            vec2(140.0 * scale, 44.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
        GlassPreset::ClearCircle.build_surface(
            9,
            vec2(width * 0.86, row2_y + 34.0 * scale),
            vec2(48.0 * scale, 48.0 * scale),
            dark_mode,
            tint,
            scale,
        ),
    ]
}

fn build_classic_reference(width: f32, height: f32, dark_mode: bool) -> Vec<GlassSurface> {
    let (panel_material, panel_optics, panel_lighting) = preset(GlassStyle::Regular, dark_mode);
    let (pill_material, pill_optics, pill_lighting) = preset(GlassStyle::Control, dark_mode);
    vec![
        GlassSurface {
            id: 1,
            geometry: GlassGeometry::RoundedRect {
                center: vec2(width * 0.5, height * 0.4),
                size: vec2(640.0, 498.0),
                radius: 34.0,
                smoothing: 0.6,
            },
            material: panel_material,
            optics: panel_optics,
            lighting: panel_lighting,
            interaction: GlassInteraction::Idle,
            style: GlassStyle::Regular,
        },
        GlassSurface {
            id: 2,
            geometry: GlassGeometry::RoundedRect {
                center: vec2(width * 0.5, height * 0.86),
                size: vec2(380.0, 88.0),
                radius: 44.0,
                smoothing: 0.0,
            },
            material: pill_material,
            optics: pill_optics,
            lighting: pill_lighting,
            interaction: GlassInteraction::Idle,
            style: GlassStyle::Control,
        },
    ]
}
