//! SparkGlass materials, morphing shapes, and host-driven GPU renderers.
pub use glam;
#[cfg(all(windows, feature = "d3d11"))]
pub mod d3d11;
#[cfg(all(windows, feature = "desktop"))]
pub mod desktop;
pub mod glass;
pub mod menu;
pub mod morph;
pub mod motion;
mod surface;
pub mod tone;
pub use surface::*;
pub use tone::{Generation, Look, Sharpness, Tone};
#[cfg(feature = "gpu")]
pub mod renderer;
#[cfg(all(windows, feature = "d3d11"))]
pub use d3d11::D3d11Glass;
#[cfg(all(windows, feature = "desktop"))]
pub use desktop::{DesktopEvent, DesktopFeed, DesktopPicture, DesktopRegion, exclude_window};
pub use glass::{
    CLEAR_FROST_FACTOR, CLEAR_TINT_FACTOR, GlassGeometry, GlassGroup, GlassInteraction,
    GlassLighting, GlassMaterial, GlassOptics, GlassPreset, GlassQuality, GlassScene, GlassStyle,
    GlassSurface, GroupError, interaction_energy, preset, preset_with_tint, toward_tinted,
};
pub use menu::{MenuMetrics, MenuShadow, MenuStyle, SelectionHighlight, css_rgba};
pub use morph::{GlassTone, MORPH_DROPS, MorphShape, SHADOW_BORDER, shadow_border};
pub use motion::{Spring, Sprung};
#[cfg(feature = "gpu")]
pub use renderer::{GlassRenderer, Prepared};
#[cfg(feature = "gpu")]
pub use wgpu;
