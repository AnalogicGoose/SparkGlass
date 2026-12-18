//! SparkGlass — GPU visual-material engine reproducing Apple's Liquid Glass.
//!
//! ## Modules
//!
//! - [`glass`] — platform-neutral scene vocabulary (`GlassScene`, `GlassSurface`,
//!   `GlassStyle`, `preset`, etc.).
//! - [`backend::gl`] — windowless `glow`-based GL/GLES renderer (`GlGlassRenderer`,
//!   `SHADOW_MARGIN`, `upload_rgba8`).
//! - [`ffi`] *(feature `ffi`, enabled by default)* — C-compatible ABI (`extern "C"`).
//! - [`renderer`] *(feature `reference`, disabled by default)* — Macroquad
//!   reference renderer preserved as the Phase 0 visual baseline.
//!
//! Commonly used types and the matching [`glam`] / [`glow`] crates are
//! re-exported at the crate root for downstream Cargo consumers.

pub use glam;
pub use glow;

pub mod backend;
#[cfg(feature = "ffi")]
pub mod ffi;
pub mod glass;
#[cfg(feature = "reference")]
pub mod renderer;

pub use backend::gl::{GlGlassRenderer, SHADOW_MARGIN, upload_rgba8};
pub use glass::{
    GlassGeometry, GlassGroup, GlassInteraction, GlassLighting, GlassMaterial, GlassOptics,
    GlassQuality, GlassScene, GlassStyle, GlassSurface, GroupError, interaction_energy, preset,
};
