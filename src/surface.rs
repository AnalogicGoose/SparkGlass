use crate::{GlassPreset, Look, Sharpness, Tone, glam::vec2, interaction_energy};
/// Shape and clip are [left, top, width, height] in device pixels.
#[derive(Clone, Copy, Debug)]
pub struct PaintGlass {
    pub shape: [f32; 4],
    pub clip: [f32; 4],
    pub corner_radius: f32,
    pub params: GlassParams,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[allow(missing_docs)]
pub struct GlassParams {
    pub smoothing: f32,
    pub refraction: f32,
    pub depth: f32,
    pub dispersion: f32,
    pub frost: f32,
    pub light_intensity: f32,
    pub light_angle: f32,
    pub splay: f32,
    pub dark_tint: bool,
    pub tint: f32,
    pub shadow: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub clear_dimming: f32,
    pub adaptive_response: f32,
    pub ambient_reflection: f32,
    pub interaction: f32,
    /// The share of the backdrop that shows through the frost with its detail.
    pub detail: f32,
    /// Whether the window is not the active one, whose glass has an outline instead of light.
    pub inactive: bool,
    /// The sigma of the Gaussian that softens this detail, in pixels. At 0 the shader softens it by
    /// itself, as little as Apple does on a control.
    pub softness: f32,
    pub tone: Tone,
    pub sidebar_page: Option<[f32; 3]>,
    /// How opaque the whole surface is; `paint_glass` sets it from the element's opacity.
    pub opacity: f32,
}

pub const GLASS_MARGIN: f32 = 96.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glass {
    /// The docked sidebar: square, no shadow.
    Sidebar,
    /// The sidebar floating over content below the docking width.
    SidebarOverlay,
    /// Up Next and lyrics.
    SidePanel,
    PlayerPill,
    /// The player in two rows, in a narrow window.
    PlayerStacked,
    Search,
    /// The category selector.
    Segmented,
    /// A floating capsule of controls, such as the volume flyout.
    Capsule,
    /// A round control over content.
    Control,
    /// The full player's clear glass, which stays light over artwork.
    ClearCapsule,
    ClearCircle,
    /// Notices, the find bar, popovers and menus.
    Card,
}

impl Glass {
    pub fn preset(self) -> GlassPreset {
        match self {
            Self::Sidebar => GlassPreset::Sidebar,
            Self::SidebarOverlay => GlassPreset::SidebarOverlay,
            Self::SidePanel => GlassPreset::SidePanel,
            Self::PlayerPill => GlassPreset::PlayerPill,
            Self::PlayerStacked => GlassPreset::PlayerStacked,
            Self::Search => GlassPreset::SearchPill,
            Self::Segmented => GlassPreset::SegmentedPill,
            Self::Capsule => GlassPreset::Capsule,
            Self::Control => GlassPreset::Circle,
            Self::ClearCapsule => GlassPreset::ClearCapsule,
            Self::ClearCircle => GlassPreset::ClearCircle,
            Self::Card => GlassPreset::Card,
        }
    }

    /// The radius a solid stand-in uses under reduced transparency.
    pub fn solid_radius(self) -> Option<f32> {
        match self {
            Self::Sidebar | Self::SidePanel => Some(0.),
            Self::SidebarOverlay => Some(14.),
            Self::PlayerPill => Some(28.),
            Self::PlayerStacked | Self::Card => Some(12.),
            Self::Search => Some(8.),
            Self::Segmented
            | Self::Capsule
            | Self::Control
            | Self::ClearCapsule
            | Self::ClearCircle => None,
        }
    }
    /// Build a surface from logical bounds, display scale and theme. Page RGB is in [0,1].
    pub fn paint(
        self,
        bounds: [f32; 4],
        scale: f32,
        dark: bool,
        slider: f32,
        page: [f32; 3],
    ) -> PaintGlass {
        let look = Look {
            dark,
            slider,
            ..Default::default()
        };
        self.paint_look(bounds, scale, &look, page)
    }

    /// [`paint`](Self::paint) with every setting of the system that changes how glass looks.
    pub fn paint_look(
        self,
        bounds: [f32; 4],
        scale: f32,
        look: &Look,
        page: [f32; 3],
    ) -> PaintGlass {
        assert!(scale.is_finite() && scale > 0.);
        let shape = bounds.map(|v| v * scale);
        let [_, _, width, height] = shape;
        let clip = [
            shape[0] - GLASS_MARGIN,
            shape[1] - GLASS_MARGIN,
            width + 2. * GLASS_MARGIN,
            height + 2. * GLASS_MARGIN,
        ];
        let (params, radius) = if self.is_sidebar() {
            let params = GlassParams {
                frost: SIDEBAR_BLUR * scale,
                dark_tint: look.dark,
                shadow: if self == Self::SidebarOverlay { 1. } else { 0. },
                sidebar_page: Some(page),
                opacity: 1.,
                ..Default::default()
            };
            (params, self.solid_radius().unwrap_or_default().max(0.5))
        } else {
            self.params([bounds[2], bounds[3]], scale, look)
        };
        PaintGlass {
            shape,
            clip,
            corner_radius: radius * scale,
            params,
        }
    }

    fn is_sidebar(self) -> bool {
        matches!(self, Self::Sidebar | Self::SidebarOverlay | Self::SidePanel)
    }

    /// The material of a surface `size` points large on a display of this `scale`, and its corner
    /// radius in points. For every surface but the sidebars, which are another material.
    pub fn params(self, size: [f32; 2], scale: f32, look: &Look) -> (GlassParams, f32) {
        let side = size[0].min(size[1]);
        let size = vec2(size[0], size[1]) * scale;
        let built = self
            .preset()
            .build_surface(0, vec2(0., 0.), size, look.dark, 1.0, scale);
        // SparkGlass's square presets (the docked sidebar) have a radius of zero, which the
        // glass pass's shape does not survive: it frosts the whole margin around the surface.
        // The design's own radius is used when larger, and never less than half a point.
        let radius = (built.geometry.radius() / scale)
            .max(self.solid_radius().unwrap_or(0.))
            .max(0.5);
        // Clear glass, such as a button over artwork, is another material.
        let regular = built.material.tint_opacity >= 1.;
        let (tone, sharpness) = if regular {
            (Tone::regular(look), Sharpness::regular(look, side))
        } else {
            (Tone::clear(look), Sharpness::clear(look))
        };
        // Over darkened clear glass Apple's rim light is half as strong.
        let light = match (look.inactive, look.contrast && !regular) {
            (true, _) => 0.,
            (false, true) => 0.5,
            (false, false) => 1.,
        };
        let shadow = if look.inactive { 0. } else { 1. };
        let params = GlassParams {
            smoothing: built.geometry.smoothing(),
            refraction: built.optics.refraction_strength,
            depth: built.optics.depth,
            dispersion: built.optics.dispersion,
            frost: built.material.frost_radius * sharpness.frost,
            light_intensity: built.lighting.intensity * light,
            light_angle: built.lighting.angle_degrees,
            splay: built.lighting.splay,
            dark_tint: built.material.dark_tint,
            tint: built.material.tint_opacity,
            shadow: built.lighting.shadow_strength * shadow,
            saturation: built.material.saturation,
            brightness: built.material.brightness,
            contrast: built.material.contrast,
            clear_dimming: built.material.clear_dimming,
            adaptive_response: built.material.adaptive_response,
            ambient_reflection: built.material.ambient_reflection,
            interaction: interaction_energy(built.interaction),
            detail: sharpness.detail,
            inactive: look.inactive,
            softness: sharpness.softness * scale,
            tone,
            sidebar_page: None,
            opacity: 1.,
        };
        (params, radius)
    }
}
/// How far the sidebar softens what lies beneath it, in points.
const SIDEBAR_BLUR: f32 = 14.5;
