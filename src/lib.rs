//! SparkGlass — GPU visual-material engine reproducing Apple's Liquid Glass.
//!
//! ## Features
//!
//! - **`gl`** *(enabled by default)* — windowless `glow`-based GL/GLES renderer
//!   ([`backend::gl`], [`GlGlassRenderer`], [`SHADOW_MARGIN`], [`upload_rgba8`]).
//! - **`ffi`** *(implies `gl`, disabled by default)* — C-compatible ABI
//!   ([`ffi`], `sg_*` symbols).
//! - **`glint`** *(disabled by default, Windows only)* — Glint Glass, the
//!   Direct3D 11 renderer (`backend::glint`) with melting shapes and glass on
//!   glass.
//! - **`reference`** *(disabled by default)* — Macroquad Phase 0 visual-reference
//!   renderer ([`renderer`]) and interactive `spark_glass` binary.
//! - **`test-features`** *(disabled by default)* — enables `gl`, `ffi`, and
//!   `reference` together to unlock all interactive test windows and visual
//!   calibration examples (`sandbox`, `ffi_smoke`, `gtk_glarea`,
//!   `gtk_glarea_overlay`, `visual_regression`, `parameter_sweep`).
//! - **`default-features = false`** — pure CPU semantic scene model, Goosic
//!   presets ([`glass`]) and glass-menu tokens ([`menu`]), `glam` only.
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
pub mod menu;
#[cfg(feature = "reference")]
pub mod renderer;

#[cfg(feature = "gl")]
pub use backend::gl::{GlGlassRenderer, SHADOW_MARGIN, upload_rgba8};
#[cfg(all(windows, feature = "glint"))]
pub use backend::glint::{GlintGlass, GlintShape, GlintTone};
pub use glass::{
    CLEAR_FROST_FACTOR, CLEAR_TINT_FACTOR, GlassGeometry, GlassGroup, GlassInteraction,
    GlassLighting, GlassMaterial, GlassOptics, GlassPreset, GlassQuality, GlassScene, GlassStyle,
    GlassSurface, GroupError, interaction_energy, preset, preset_with_tint, toward_tinted,
};
pub use menu::{MenuMetrics, MenuShadow, MenuStyle, SelectionHighlight, css_rgba};
