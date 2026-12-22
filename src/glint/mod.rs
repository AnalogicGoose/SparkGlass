//! Glint Glass: SparkGlass for Windows, drawn with Direct3D 11.
//!
//! This is the glass of Glint, Analogic Goose's Windows launcher. It is the
//! same material as [`GlassRenderer`](crate::GlassRenderer)'s, from the same shader sources
//! (`build.rs` restates them in HLSL), with what a launcher needs on top:
//!
//! - **Melting shapes.** A bar and up to four drops are one outline, so drops
//!   run into the bar and bud out of it as one liquid ([`GlintShape`]).
//! - **A bar that grows into a panel**, smooth at every height
//!   ([`GlintShape::growing`]).
//! - **Glass on glass** that stays readable, for menus and buttons
//!   ([`GlintGlass::stack`], [`GlintGlass::draw_stacked`]).
//!
//! The output is premultiplied BGRA: opaque on the glass, the shadow around it,
//! and nothing beyond, ready for a transparent composition surface. The host
//! owns the device, the window, the backdrop image and all timing.
//!
//! Needs the `glint` feature, and Windows to build on. See
//! `examples/glint_glass.rs` for a whole frame.

mod renderer;
mod shapes;

pub use renderer::{GlintGlass, GlintTone, border};
pub use shapes::{DROPS, GlintShape};
/// The Direct3D bindings used in this API, for hosts to match.
pub use windows;

#[cfg(test)]
mod tests;
