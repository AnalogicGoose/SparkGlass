//! SparkGlass materials and host-driven wgpu rendering.
pub use glam;
pub mod glass;
#[cfg(all(windows, feature = "glint"))]
pub mod glint;
pub mod menu;
mod surface;
pub use surface::*;
#[cfg(feature = "gpu")]
pub mod renderer;
pub use glass::{
    CLEAR_FROST_FACTOR, CLEAR_TINT_FACTOR, GlassGeometry, GlassGroup, GlassInteraction,
    GlassLighting, GlassMaterial, GlassOptics, GlassPreset, GlassQuality, GlassScene, GlassStyle,
    GlassSurface, GroupError, interaction_energy, preset, preset_with_tint, toward_tinted,
};
#[cfg(all(windows, feature = "glint"))]
pub use glint::{GlintGlass, GlintShape, GlintTone};
pub use menu::{MenuMetrics, MenuShadow, MenuStyle, SelectionHighlight, css_rgba};
#[cfg(feature = "gpu")]
pub use renderer::{GlassRenderer, Prepared};
#[cfg(feature = "gpu")]
pub use wgpu;
