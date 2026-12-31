use crate::{Generation, GlassPreset, Look, Sharpness, Tone, glam::vec2, interaction_energy};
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
    /// Whether this is the glass of iOS 26, lit from a corner and without a dark ring.
    pub classic: bool,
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
    /// The docked sidebar: square, no shadow. With the look of iOS 26 it floats inside its bounds
    /// instead, a rounded sheet of regular glass, and so does [`SidePanel`](Self::SidePanel).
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
        // The sidebar of iOS 27 is a material of its own. That of 26 is regular glass.
        let own_material = self.is_sidebar() && look.generation == Generation::Os27;
        let bounds = self.placed(bounds, look);
        let shape = bounds.map(|v| v * scale);
        let [_, _, width, height] = shape;
        let clip = [
            shape[0] - GLASS_MARGIN,
            shape[1] - GLASS_MARGIN,
            width + 2. * GLASS_MARGIN,
            height + 2. * GLASS_MARGIN,
        ];
        let (params, radius) = if own_material {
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

    /// Where the glass of a surface with these logical bounds is, in points. It fills them, but for
    /// a docked sidebar of iOS 26, which floats inside. [`paint_look`](Self::paint_look) sees to it;
    /// a host that paints from [`params`](Self::params) asks here.
    pub fn placed(self, bounds: [f32; 4], look: &Look) -> [f32; 4] {
        let docked = matches!(self, Self::Sidebar | Self::SidePanel);
        if !docked || look.generation == Generation::Os27 {
            return bounds;
        }
        let [x, y, width, height] = bounds;
        let gap = SIDEBAR_GAP_26.min(width.min(height).max(0.) / 4.);
        [x + gap, y + gap, width - 2. * gap, height - 2. * gap]
    }

    fn is_sidebar(self) -> bool {
        matches!(self, Self::Sidebar | Self::SidebarOverlay | Self::SidePanel)
    }

    /// The material of a surface `size` points large on a display of this `scale`, and its corner
    /// radius in points. For every surface but the sidebars of iOS 27, which are another material.
    pub fn params(self, size: [f32; 2], scale: f32, look: &Look) -> (GlassParams, f32) {
        let sidebar_26 = self.is_sidebar() && look.generation != Generation::Os27;
        let preset = if sidebar_26 {
            GlassPreset::Card
        } else {
            self.preset()
        };
        let side = size[0].min(size[1]);
        let size = vec2(size[0], size[1]) * scale;
        let built = preset.build_surface(0, vec2(0., 0.), size, look.dark, 1.0, scale);
        // SparkGlass's square presets (the docked sidebar) have a radius of zero, which the
        // glass pass's shape does not survive: it frosts the whole margin around the surface.
        // The design's own radius is used when larger, and never less than half a point.
        let radius = (built.geometry.radius() / scale)
            .max(self.solid_radius().unwrap_or(0.))
            .max(if sidebar_26 { SIDEBAR_RADIUS_26 } else { 0.5 });
        // Clear glass, such as a button over artwork, is another material.
        let regular = built.material.tint_opacity >= 1.;
        let (tone, sharpness) = if sidebar_26 {
            (Tone::sidebar_26(look), Sharpness::regular(look, side))
        } else if regular {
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
        let classic = look.generation != Generation::Os27;
        let (light, light_angle) = if classic {
            (
                light * look.generation.light(look.dark),
                CLASSIC_LIGHT_ANGLE,
            )
        } else {
            (light, built.lighting.angle_degrees)
        };
        let params = GlassParams {
            smoothing: built.geometry.smoothing(),
            refraction: built.optics.refraction_strength,
            depth: built.optics.depth,
            dispersion: built.optics.dispersion,
            frost: built.material.frost_radius * sharpness.frost,
            light_intensity: built.lighting.intensity * light,
            light_angle,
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
            classic,
            softness: sharpness.softness * scale,
            tone,
            sidebar_page: None,
            opacity: 1.,
        };
        (params, radius)
    }
}
/// Where the light of iOS 26 comes from, in degrees: the top left corner, and the one opposite.
const CLASSIC_LIGHT_ANGLE: f32 = -45.;
/// The corners of the sidebar of iOS 26 and how far a docked one stands off its bounds, in points.
const SIDEBAR_RADIUS_26: f32 = 18.;
const SIDEBAR_GAP_26: f32 = 8.;
/// How far the sidebar of iOS 27 softens what lies beneath it, in points.
const SIDEBAR_BLUR: f32 = 14.5;
