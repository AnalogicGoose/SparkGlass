//! Direct3D 11 Liquid Glass renderer for Windows (`feature = "d3d11"`).
//!
//! Uses the same material shader sources as [`GlassRenderer`](crate::GlassRenderer)
//! (`build.rs` restates them in HLSL) and renders directly to premultiplied BGRA
//! textures ready for transparent Windows composition surfaces:
//!
//! - **Melting shapes.** Up to [`MORPH_MAX_PARTS`] rounded rectangles, panels,
//!   pills, or circles are evaluated as one distance field ([`MorphShape`]).
//! - **Smooth bar-to-panel morphing.** [`MorphShape::growing`] transitions
//!   continuously between pill and card corners.
//! - **Glass on glass.** [`D3d11Glass::stack`] and [`D3d11Glass::draw_stacked`]
//!   render secondary glass surfaces that remain legible over glass panels.
//!
//! The host owns the device, window, backdrop capture, and timing. Requires the
//! `d3d11` feature and a Windows build target. See `examples/d3d11_glass.rs`.

mod renderer;

pub use crate::morph::{
    GlassTone, MORPH_MAX_PARTS, MorphPart, MorphShape, SHADOW_BORDER, shadow_border,
};
pub use renderer::D3d11Glass;
/// The Direct3D bindings used in this API, for hosts to match.
pub use windows;

#[cfg(test)]
mod tests;
