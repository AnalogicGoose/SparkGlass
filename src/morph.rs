//! Platform-independent morphing glass shapes and shared visual helpers.
//!
//! Describes a bar (or the panel it grows into) and up to [`MORPH_DROPS`] drops
//! joined by smooth unions into a single signed distance field. Works on every
//! platform with `--no-default-features` (`glam` only) for layout, animation,
//! and hit-testing, and feeds the Direct3D 11 renderer (`feature = "d3d11"`).

use glam::Vec2;

/// Maximum number of drops that can melt into a [`MorphShape`] bar.
pub const MORPH_DROPS: usize = 4;

/// How far past the canvas a backdrop should extend, in DIPs, so frost and
/// lensing never sample out of bounds.
pub const SHADOW_BORDER: f32 = 48.0;

/// How continuous a panel's corners are: the same as `GlassPreset::Card`'s.
const PANEL_SMOOTHING: f32 = 0.6;
/// Growth, in DIPs, over which a bar takes on a panel's corners...
const CORNER_FADE: f32 = 30.0;
/// ...and over which it loses the eased ends that only capsules have.
const CAPSULE_FADE: f32 = 8.0;

/// No drop: too far off to take part anywhere.
const GONE: [f32; 4] = [-1e5, -1e5, 0.0, 0.0];

/// Light or dark appearance, and tint strength from clear (`0.0`) to tinted (`1.0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassTone {
    pub dark: bool,
    pub tint: f32,
}

/// How far the backdrop must extend past the canvas on every side, in pixels.
pub fn shadow_border(scale: f32) -> u32 {
    (SHADOW_BORDER * scale).ceil() as u32
}

/// A morphing glass outline as one distance field: a bar (or the panel it grows
/// into) and up to [`MORPH_DROPS`] drops joined by smooth unions, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphShape {
    /// Centre x, y and half width, height.
    pub bar: [f32; 4],
    pub radius: f32,
    /// How continuous the corners are (`0.0` = circular, `0.6` = a card's).
    pub smoothing: f32,
    /// How much of a capsule the bar is: `1.0` as a pill, `0.0` as a panel.
    pub capsule: f32,
    /// Centre x, y, radius, and how smoothly it joins (`0.0` = not at all).
    pub drops: [[f32; 4]; MORPH_DROPS],
    /// Pixels per DIP. A host that scales the glass includes that factor here
    /// so bezel lensing scales along.
    pub scale: f32,
}

impl MorphShape {
    /// A pill, or a circle if it is as wide as it is high.
    pub fn pill(center: Vec2, size: Vec2, scale: f32) -> Self {
        Self {
            bar: [center.x, center.y, size.x / 2.0, size.y / 2.0],
            radius: size.min_element() / 2.0,
            smoothing: 0.0,
            capsule: 1.0,
            drops: [GONE; MORPH_DROPS],
            scale,
        }
    }

    /// A panel with continuous corners.
    pub fn panel(center: Vec2, size: Vec2, radius: f32, scale: f32) -> Self {
        Self {
            radius,
            smoothing: PANEL_SMOOTHING,
            capsule: 0.0,
            ..Self::pill(center, size, scale)
        }
    }

    /// A pill `bar_height` high that has grown to `size` on its way to being a
    /// panel with corners of `radius`: every height in between is smooth.
    pub fn growing(center: Vec2, size: Vec2, bar_height: f32, radius: f32, scale: f32) -> Self {
        let grown = (size.y - bar_height) / scale;
        let panel = smoothstep(0.0, CORNER_FADE, grown);
        let pill = bar_height / 2.0;
        Self {
            radius: pill + (radius - pill) * panel,
            smoothing: PANEL_SMOOTHING * panel,
            capsule: 1.0 - smoothstep(0.0, CAPSULE_FADE, grown),
            ..Self::pill(center, size, scale)
        }
    }

    /// With drop `index` (below [`MORPH_DROPS`]) at `center`. It joins the rest
    /// over `melt` pixels: they connect once the gap between them is under half
    /// of that. Bring `melt` to `0.0` as a drop goes wholly inside the bar, or
    /// it swells the bar's edges.
    pub fn with_drop(mut self, index: usize, center: Vec2, radius: f32, melt: f32) -> Self {
        self.drops[index] = [center.x, center.y, radius, melt];
        self
    }

    /// Signed distance from `point` to the outline, negative inside.
    pub fn distance(&self, point: Vec2) -> f32 {
        let [cx, cy, hx, hy] = self.bar;
        let (x, y) = (point.x - cx, point.y - cy);
        let mut d = rounded(x, y, hx, hy, self.radius, self.smoothing);
        if self.capsule > 0.0 {
            d += (rounded(x, y, hx, hy, hx.min(hy), 0.0) - d) * self.capsule;
        }
        for [dx, dy, r, k] in self.drops {
            d = smooth_union(d, (point.x - dx).hypot(point.y - dy) - r, k);
        }
        d
    }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `sd_shape_ex` in `glass.frag`: a rounded rectangle with continuous corners,
/// or a capsule whose ends ease into its sides.
fn rounded(x: f32, y: f32, hx: f32, hy: f32, radius: f32, smoothing: f32) -> f32 {
    let short = hx.min(hy);
    let r = (radius * (1.0 + smoothing)).clamp(0.0, short);
    let n = 2.0 + 2.4 * smoothing;
    let (qx, qy) = (x.abs() - hx + r, y.abs() - hy + r);
    let join = (0.56 * r).min((hx - hy).abs());
    if r > 0.0 && radius >= short && join > 0.0 {
        let (along, across) = if hx > hy { (qx, qy) } else { (qy, qx) };
        let h = (join - along.abs()).max(0.0);
        let cap = along.max(0.0) + 0.31 * h * h / join;
        return cap.hypot(across) - r;
    }
    let c = |q: f32| (q.max(0.0) / r.max(1e-3)).powf(n);
    qx.max(qy).min(0.0) + (c(qx) + c(qy)).powf(1.0 / n) * r - r
}

fn smooth_union(a: f32, b: f32, k: f32) -> f32 {
    if k < 1e-3 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    /// A 400 by 50 bar with a drop `gap` pixels from its right end.
    fn near(gap: f32, melt: f32) -> MorphShape {
        MorphShape::pill(vec2(300.0, 100.0), vec2(400.0, 50.0), 1.0).with_drop(
            0,
            vec2(525.0 + gap, 100.0),
            25.0,
            melt,
        )
    }

    #[test]
    fn shadow_border_scales_and_rounds_up() {
        assert_eq!(shadow_border(1.0), 48);
        assert_eq!(shadow_border(1.5), 72);
        assert_eq!(shadow_border(1.25), 60);
        assert_eq!(shadow_border(1.1), 53);
    }

    #[test]
    fn a_pill_and_its_drop_are_exact_at_rest() {
        let s = near(10.0, 0.0);
        for edge in [
            (300.0, 75.0),
            (100.0, 100.0),
            (500.0, 100.0),
            (510.0, 100.0),
        ] {
            assert!(s.distance(edge.into()).abs() < 1e-3, "{edge:?}");
        }
        assert!(s.distance(vec2(505.0, 100.0)) > 4.9);
    }

    #[test]
    fn a_drop_connects_within_half_its_melt() {
        let middle = |gap: f32| near(gap, 40.0).distance(vec2(500.0 + gap / 2.0, 100.0));
        assert!(middle(19.0) < 0.0);
        assert!(middle(21.0) > 0.0);
    }

    #[test]
    fn a_bar_grows_into_a_panel_without_jumps() {
        for scale in [1.0, 1.5] {
            let at = |height: f32| {
                let size = vec2(400.0, height) * scale;
                MorphShape::growing(size / 2.0, size, 50.0 * scale, 22.0 * scale, scale)
            };
            let size = vec2(400.0, 50.0) * scale;
            assert_eq!(at(50.0), MorphShape::pill(size / 2.0, size, scale));
            let size = vec2(400.0, 300.0) * scale;
            assert_eq!(
                at(300.0),
                MorphShape::panel(size / 2.0, size, 22.0 * scale, scale)
            );
            for i in 0..1000 {
                let height = 50.0 + i as f32 * 0.04;
                let (a, b) = (at(height), at(height + 0.04));
                for x in 0..60 {
                    for y in 0..30 {
                        let p = vec2(x as f32, y as f32);
                        let step = (a.distance(p) - b.distance(p)).abs();
                        assert!(step < 0.15 * scale, "height {height}: {step} at {p}");
                    }
                }
            }
        }
    }
}
