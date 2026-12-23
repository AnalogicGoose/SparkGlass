use crate::{GlassPreset, MorphShape, glam::vec2, interaction_energy};
/// Shape and clip are [left, top, width, height] in device pixels.
#[derive(Clone, Copy, Debug)]
pub struct PaintGlass {
    pub shape: [f32; 4],
    pub clip: [f32; 4],
    pub corner_radius: f32,
    pub params: GlassParams,
    /// Optional multi-part SDF outline rendered as one continuous glass surface.
    pub morph: Option<MorphShape>,
}

impl PaintGlass {
    /// Builds a surface driven by a generic [`MorphShape`] outline.
    pub fn from_morph(shape: &MorphShape, clip: [f32; 4], params: GlassParams) -> Self {
        Self {
            shape: shape.visual_bounds(),
            clip,
            corner_radius: shape.parts().first().map_or(0.5, |p| p.radius),
            params,
            morph: Some(*shape),
        }
    }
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
    pub detail: f32,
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
        assert!(scale.is_finite() && scale > 0.);
        let shape = bounds.map(|v| v * scale);
        let [_, _, width, height] = shape;
        let clip = [
            shape[0] - GLASS_MARGIN,
            shape[1] - GLASS_MARGIN,
            width + 2. * GLASS_MARGIN,
            height + 2. * GLASS_MARGIN,
        ];
        let design_radius = self.solid_radius();
        if matches!(self, Self::Sidebar | Self::SidebarOverlay | Self::SidePanel) {
            return PaintGlass {
                shape,
                clip,
                corner_radius: design_radius.unwrap_or_default().max(0.5) * scale,
                params: GlassParams {
                    frost: SIDEBAR_BLUR * scale,
                    dark_tint: dark,
                    shadow: if self == Self::SidebarOverlay { 1. } else { 0. },
                    sidebar_page: Some(page),
                    opacity: 1.,
                    ..Default::default()
                },
                morph: None,
            };
        }
        let preset = self.preset();

        let built = preset.build_surface(0, vec2(0., 0.), vec2(width, height), dark, 1.0, scale);
        // SparkGlass's square presets (the docked sidebar) have a radius of zero, which the
        // glass pass's shape does not survive: it frosts the whole margin around the surface.
        // The design's own radius is used when larger, and never less than half a point.
        let radius = (built.geometry.radius() / scale)
            .max(design_radius.unwrap_or(0.))
            .max(0.5);
        // Clear glass, such as a button over artwork, is another material the slider leaves alone.
        let regular = built.material.tint_opacity >= 1.;
        let grade = grade(dark, if regular { slider } else { 0.5 });
        let params = GlassParams {
            smoothing: built.geometry.smoothing(),
            refraction: built.optics.refraction_strength,
            depth: built.optics.depth,
            dispersion: built.optics.dispersion,
            frost: built.material.frost_radius,
            light_intensity: built.lighting.intensity,
            light_angle: built.lighting.angle_degrees,
            splay: built.lighting.splay,
            dark_tint: built.material.dark_tint,
            tint: built.material.tint_opacity,
            shadow: built.lighting.shadow_strength,
            saturation: built.material.saturation,
            brightness: built.material.brightness + grade.brightness,
            contrast: built.material.contrast * grade.contrast,
            clear_dimming: built.material.clear_dimming,
            adaptive_response: built.material.adaptive_response,
            ambient_reflection: built.material.ambient_reflection,
            interaction: interaction_energy(built.interaction),
            detail: if regular { grade.detail } else { 1. },
            sidebar_page: None,
            opacity: 1.,
        };

        PaintGlass {
            shape,
            clip,
            corner_radius: radius * scale,
            params,
            morph: None,
        }
    }

    /// Build a multi-part morphing glass surface from a [`MorphShape`].
    pub fn paint_morph(
        self,
        shape: &MorphShape,
        clip: [f32; 4],
        dark: bool,
        slider: f32,
    ) -> PaintGlass {
        assert!(shape.scale.is_finite() && shape.scale > 0.);
        let bounds = shape.bounds();
        let width = bounds[2].max(1.);
        let height = bounds[3].max(1.);
        let preset = self.preset();
        let built =
            preset.build_surface(0, vec2(0., 0.), vec2(width, height), dark, 1.0, shape.scale);
        let regular = built.material.tint_opacity >= 1.;
        let grade = grade(dark, if regular { slider } else { 0.5 });
        let params = GlassParams {
            smoothing: built.geometry.smoothing(),
            refraction: built.optics.refraction_strength,
            depth: built.optics.depth,
            dispersion: built.optics.dispersion,
            frost: built.material.frost_radius,
            light_intensity: built.lighting.intensity,
            light_angle: built.lighting.angle_degrees,
            splay: built.lighting.splay,
            dark_tint: built.material.dark_tint,
            tint: built.material.tint_opacity,
            shadow: built.lighting.shadow_strength,
            saturation: built.material.saturation,
            brightness: built.material.brightness + grade.brightness,
            contrast: built.material.contrast * grade.contrast,
            clear_dimming: built.material.clear_dimming,
            adaptive_response: built.material.adaptive_response,
            ambient_reflection: built.material.ambient_reflection,
            interaction: interaction_energy(built.interaction),
            detail: if regular { grade.detail } else { 1. },
            sidebar_page: None,
            opacity: 1.,
        };
        PaintGlass::from_morph(shape, clip, params)
    }
}
/// How far the sidebar softens what lies beneath it, in points.
const SIDEBAR_BLUR: f32 = 14.5;

/// What a position of the Liquid Glass slider does to regular glass.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Grade {
    /// How much of the sharp backdrop shows through the frost, against SparkGlass's own share.
    detail: f32,
    contrast: f32,
    brightness: f32,
}

/// Slider positions 0, 0.25, 0.5, 0.75 and 1, fitted on 2026-12-20 to macOS 27.3's own glass: a
/// 740 by 68 `.glassEffect(.regular)` in a focused window over black, white, grey, red and fine
/// stripes. SparkGlass's regular glass is Apple's middle position, so the slider is not its
/// `tint`, which leads to the different `.clear` glass. In dark the clear half only lets more
/// detail through and the tinted half darkens; in light the tone lifts all the way along.
type Stops = [(f32, f32, f32); 5];
const DARK_STOPS: Stops = [
    (2.35, 1., 0.),
    (1.6, 1., 0.),
    (0.93, 1., 0.),
    (0.45, 0.731, -0.115),
    (0., 0.485, -0.192),
];
const LIGHT_STOPS: Stops = [
    (2.35, 1.27, -0.127),
    (1.6, 1.144, -0.066),
    (0.93, 1., 0.),
    (0.45, 0.824, 0.094),
    (0., 0.631, 0.188),
];

fn grade(dark: bool, slider: f32) -> Grade {
    let stops = if dark { DARK_STOPS } else { LIGHT_STOPS };
    let at = slider.clamp(0., 1.) * (stops.len() - 1) as f32;
    let first = (at as usize).min(stops.len() - 2);
    let (from, to, part) = (stops[first], stops[first + 1], at - first as f32);
    let between = |from: f32, to: f32| from + (to - from) * part;
    Grade {
        detail: between(from.0, to.0),
        contrast: between(from.1, to.1),
        brightness: between(from.2, to.2),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// SparkGlass's regular pill over a grey `l`: its shader's PILL_DARK_A and PILL_LIGHT_A.
    fn regular(dark: bool, l: f32) -> f32 {
        let (a, b, c) = if dark {
            (0.1229, 0.9813, -0.3908)
        } else {
            (0.5215, 0.5010, -0.0347)
        };
        a + b * l + c * l * l
    }

    #[test]
    fn the_slider_gives_the_tones_macos_draws() {
        // (dark, slider, what is behind, what macOS 27.3 shows), all out of 255.
        for (dark, slider, behind, shown) in [
            (true, 0., 0., 32.),
            (true, 0., 255., 181.),
            (true, 0.471, 128., 133.),
            (true, 0.75, 255., 138.),
            (true, 0.75, 128., 103.),
            (true, 1., 0., 32.),
            (true, 1., 255., 105.),
            (true, 1., 128., 82.),
            (false, 0., 0., 102.),
            (false, 0., 128., 181.),
            (false, 0.471, 0., 131.),
            (false, 0.471, 128., 195.),
            (false, 0.75, 0., 156.),
            (false, 1., 0., 179.),
            (false, 1., 128., 218.),
            (false, 1., 255., 254.),
        ] {
            let grade = grade(dark, slider);
            let tone =
                (regular(dark, behind / 255.) - 0.5) * grade.contrast + 0.5 + grade.brightness;
            assert!(
                (tone * 255. - shown).abs() < 4.,
                "dark {dark} slider {slider} over {behind}: {} not {shown}",
                tone * 255.
            );
        }
    }

    #[test]
    fn detail_fades_to_nothing_at_the_tinted_end() {
        let detail: Vec<f32> = (0..=10)
            .map(|i| grade(true, i as f32 / 10.).detail)
            .collect();
        assert!(detail.windows(2).all(|pair| pair[1] < pair[0]));
        assert_eq!(detail[10], 0.);
        assert!((grade(true, 0.471).detail - 1.).abs() < 0.02);
    }

    #[test]
    fn paint_morph_uses_visual_bounds_and_preserves_shape() {
        let shape = MorphShape::pill(vec2(100., 50.), vec2(80., 40.), 1.).with_circle(
            vec2(160., 50.),
            20.,
            40.,
        );
        let clip = [0., 0., 512., 256.];
        let painted = Glass::Card.paint_morph(&shape, clip, true, 0.5);
        assert_eq!(painted.morph, Some(shape));
        assert_eq!(painted.shape, shape.visual_bounds());
        assert_eq!(painted.clip, clip);
        assert_eq!(painted.corner_radius, 20.);
        assert!(painted.params.dark_tint);
    }
}
