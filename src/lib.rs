//! SparkGlass — GPU visual-material engine reproducing Apple's Liquid Glass.
//!
//! ## Features
//!
//! - **`gl`** *(enabled by default)* — windowless `glow`-based GL/GLES renderer
//!   ([`backend::gl`], [`GlGlassRenderer`], [`SHADOW_MARGIN`], [`upload_rgba8`]).
//! - **`ffi`** *(implies `gl`, disabled by default)* — C-compatible ABI
//!   ([`ffi`], `sg_*` symbols).
//! - **`reference`** *(disabled by default)* — Macroquad Phase 0 visual-reference
//!   renderer ([`renderer`]) and interactive `spark_glass` binary.
//! - **`default-features = false`** — pure CPU semantic scene model and Goosic
//!   presets ([`glass`], `glam` only).
//!
//! Commonly used types and the matching [`glam`] / [`glow`] crates are
//! re-exported at the crate root for downstream Cargo consumers.

pub use glam;
#[cfg(feature = "gl")]
pub use glow;

pub mod backend;
#[cfg(feature = "ffi")]
pub mod ffi;
pub mod glass;
#[cfg(feature = "reference")]
pub mod renderer;

#[cfg(feature = "gl")]
pub use backend::gl::{GlGlassRenderer, SHADOW_MARGIN, upload_rgba8};
pub use glass::{
    CLEAR_FROST_FACTOR, CLEAR_TINT_FACTOR, GlassGeometry, GlassGroup, GlassInteraction,
    GlassLighting, GlassMaterial, GlassOptics, GlassPreset, GlassQuality, GlassScene, GlassStyle,
    GlassSurface, GroupError, interaction_energy, preset, preset_with_tint, toward_tinted,
};
