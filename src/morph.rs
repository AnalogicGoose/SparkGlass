//! Platform-independent multi-shape morphing glass SDFs and shared helpers.
//!
//! Describes up to [`MORPH_MAX_PARTS`] rounded rectangles, panels, pills, or
//! circles joined by per-part smooth unions into a single signed distance
//! field. Works on every platform with `--no-default-features` (`glam` only)
//! for layout, animation, and hit-testing, and feeds both the cross-platform
//! `wgpu` renderer (`feature = "gpu"`) and Direct3D 11 (`feature = "d3d11"`).

use glam::Vec2;

/// Maximum number of primitives combined inside a [`MorphShape`].
pub const MORPH_MAX_PARTS: usize = 8;

/// How far past the canvas a backdrop should extend, in DIPs, so frost and
/// lensing never sample out of bounds.
pub const SHADOW_BORDER: f32 = 48.0;

/// How continuous a panel's corners are: the same as `GlassPreset::Card`'s.
const PANEL_SMOOTHING: f32 = 0.6;
/// Growth, in DIPs, over which a pill takes on a panel's corners...
const CORNER_FADE: f32 = 30.0;
/// ...and over which it loses the eased ends that only capsules have.
const CAPSULE_FADE: f32 = 8.0;

/// Light or dark appearance, and tint strength from clear (`0.0`) to tinted (`1.0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassTone {
    pub dark: bool,
    pub tint: f32,
}

/// One rounded primitive inside a [`MorphShape`], in device/canvas pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MorphPart {
    pub center: Vec2,
    pub size: Vec2,
    pub radius: f32,
    /// How continuous the corners are (`0.0` = circular, `0.6` = a card's).
    pub smoothing: f32,
    /// How much of a capsule the part is: `1.0` for eased pill ends, `0.0` for plain corners.
    pub capsule: f32,
    /// Smooth-union blend width in pixels with the accumulated shape before it (`0.0` = sharp).
    pub melt: f32,
}

/// A morphing glass outline as one distance field: up to [`MORPH_MAX_PARTS`]
/// generic primitives joined by smooth unions, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphShape {
    parts: [MorphPart; MORPH_MAX_PARTS],
    count: usize,
    /// Pixels per DIP. A host that scales the glass includes that factor here
    /// so bezel lensing scales along.
    pub scale: f32,
}

impl MorphPart {
    /// A rounded rectangle with explicit corner `radius` and `smoothing`.
    pub fn rect(center: Vec2, size: Vec2, radius: f32, smoothing: f32) -> Self {
        Self {
            center,
            size,
            radius,
            smoothing,
            capsule: 0.0,
            melt: 0.0,
        }
    }

    /// A panel with continuous corners.
    pub fn panel(center: Vec2, size: Vec2, radius: f32) -> Self {
        Self::rect(center, size, radius, PANEL_SMOOTHING)
    }

    /// A pill (or circle when width equals height) with eased capsule ends.
    pub fn pill(center: Vec2, size: Vec2) -> Self {
        Self {
            center,
            size,
            radius: size.min_element() * 0.5,
            smoothing: 0.0,
            capsule: 1.0,
            melt: 0.0,
        }
    }

    /// A circle centered at `center` with `radius`.
    pub fn circle(center: Vec2, radius: f32) -> Self {
        Self {
            center,
            size: Vec2::splat(radius * 2.0),
            radius,
            smoothing: 0.0,
            capsule: 0.0,
            melt: 0.0,
        }
    }

    /// A pill `pill_height` high that has grown to `size` on its way to being a
    /// panel with corners of `panel_radius`: every height in between is smooth.
    pub fn growing(
        center: Vec2,
        size: Vec2,
        pill_height: f32,
        panel_radius: f32,
        scale: f32,
    ) -> Self {
        let grown = (size.y - pill_height) / scale;
        let panel = smoothstep(0.0, CORNER_FADE, grown);
        let pill = pill_height * 0.5;
        Self {
            center,
            size,
            radius: pill + (panel_radius - pill) * panel,
            smoothing: PANEL_SMOOTHING * panel,
            capsule: 1.0 - smoothstep(0.0, CAPSULE_FADE, grown),
            melt: 0.0,
        }
    }

    /// Returns this part with smooth-union blend width `melt` in pixels.
    pub fn with_melt(mut self, melt: f32) -> Self {
        self.melt = melt;
        self
    }

    /// Axis-aligned bounding box as `[left, top, width, height]`.
    pub fn bounds(&self) -> [f32; 4] {
        [
            self.center.x - self.size.x * 0.5,
            self.center.y - self.size.y * 0.5,
            self.size.x,
            self.size.y,
        ]
    }

    /// Signed distance from `point` to this primitive, negative inside.
    ///
    /// Matches `sd_part` in `src/glass.frag` and `src/glass_mask.frag`.
    pub fn distance(&self, point: Vec2) -> f32 {
        let (hx, hy) = (self.size.x * 0.5, self.size.y * 0.5);
        let short = hx.min(hy);
        let (x, y) = (point.x - self.center.x, point.y - self.center.y);
        if (hx - hy).abs() < 1e-4 && self.radius >= short && self.smoothing <= 1e-4 {
            return x.hypot(y) - short;
        }
        let mut d = rounded(x, y, hx, hy, self.radius, self.smoothing);
        if self.capsule > 0.0 {
            d += (rounded(x, y, hx, hy, short, 0.0) - d) * self.capsule;
        }
        d
    }
}

impl MorphShape {
    /// An empty morph shape at `scale` pixels per DIP.
    pub fn new(scale: f32) -> Self {
        Self {
            parts: [MorphPart::default(); MORPH_MAX_PARTS],
            count: 0,
            scale,
        }
    }

    /// A shape containing a single `part`.
    pub fn from_part(part: MorphPart, scale: f32) -> Self {
        let mut shape = Self::new(scale);
        shape.push(part);
        shape
    }

    /// A shape initialized from `parts`, clamped to [`MORPH_MAX_PARTS`].
    pub fn from_parts(parts: &[MorphPart], scale: f32) -> Self {
        let mut shape = Self::new(scale);
        for &part in parts.iter().take(MORPH_MAX_PARTS) {
            shape.push(part);
        }
        shape
    }

    /// A single rounded rectangle with explicit corner `radius` and `smoothing`.
    pub fn rect(center: Vec2, size: Vec2, radius: f32, smoothing: f32, scale: f32) -> Self {
        Self::from_part(MorphPart::rect(center, size, radius, smoothing), scale)
    }

    /// A single panel with continuous corners.
    pub fn panel(center: Vec2, size: Vec2, radius: f32, scale: f32) -> Self {
        Self::from_part(MorphPart::panel(center, size, radius), scale)
    }

    /// A single pill, or a circle if it is as wide as it is high.
    pub fn pill(center: Vec2, size: Vec2, scale: f32) -> Self {
        Self::from_part(MorphPart::pill(center, size), scale)
    }

    /// A single circle centered at `center` with `radius`.
    pub fn circle(center: Vec2, radius: f32, scale: f32) -> Self {
        Self::from_part(MorphPart::circle(center, radius), scale)
    }

    /// A pill `bar_height` high that has grown to `size` on its way to being a
    /// panel with corners of `radius`: every height in between is smooth.
    pub fn growing(center: Vec2, size: Vec2, bar_height: f32, radius: f32, scale: f32) -> Self {
        Self::from_part(
            MorphPart::growing(center, size, bar_height, radius, scale),
            scale,
        )
    }

    /// Appends `part` if fewer than [`MORPH_MAX_PARTS`] parts are stored.
    pub fn push(&mut self, part: MorphPart) -> bool {
        if self.count >= MORPH_MAX_PARTS {
            return false;
        }
        self.parts[self.count] = part;
        self.count += 1;
        true
    }

    /// Appends `part` and returns the updated shape.
    pub fn with_part(mut self, part: MorphPart) -> Self {
        self.push(part);
        self
    }

    /// Appends a circle with smooth-union blend width `melt`.
    pub fn with_circle(self, center: Vec2, radius: f32, melt: f32) -> Self {
        self.with_part(MorphPart::circle(center, radius).with_melt(melt))
    }

    /// Appends a pill with smooth-union blend width `melt`.
    pub fn with_pill(self, center: Vec2, size: Vec2, melt: f32) -> Self {
        self.with_part(MorphPart::pill(center, size).with_melt(melt))
    }

    /// Appends a panel with smooth-union blend width `melt`.
    pub fn with_panel(self, center: Vec2, size: Vec2, radius: f32, melt: f32) -> Self {
        self.with_part(MorphPart::panel(center, size, radius).with_melt(melt))
    }

    /// Active primitives in evaluation order.
    pub fn parts(&self) -> &[MorphPart] {
        &self.parts[..self.count]
    }

    /// Mutable slice of active primitives in evaluation order.
    pub fn parts_mut(&mut self) -> &mut [MorphPart] {
        &mut self.parts[..self.count]
    }

    /// Number of active primitives.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Whether the shape contains no primitives.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Tight union axis-aligned bounding box as `[left, top, width, height]`.
    pub fn bounds(&self) -> [f32; 4] {
        let Some((first, rest)) = self.parts().split_first() else {
            return [0.0; 4];
        };
        let [l, t, w, h] = first.bounds();
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (l, t, l + w, t + h);
        for part in rest {
            let [pl, pt, pw, ph] = part.bounds();
            min_x = min_x.min(pl);
            min_y = min_y.min(pt);
            max_x = max_x.max(pl + pw);
            max_y = max_y.max(pt + ph);
        }
        [min_x, min_y, max_x - min_x, max_y - min_y]
    }

    /// Union AABB expanded on every side by `0.25 * max_melt` to cover smooth-union bridges.
    pub fn visual_bounds(&self) -> [f32; 4] {
        if self.count == 0 {
            return [0.0; 4];
        }
        let [x, y, w, h] = self.bounds();
        let max_melt = self.parts()[1..]
            .iter()
            .map(|p| p.melt.max(0.0))
            .fold(0.0_f32, f32::max);
        let pad = 0.25 * max_melt;
        [x - pad, y - pad, w + 2.0 * pad, h + 2.0 * pad]
    }

    /// Signed distance from `point` to the outline, negative inside.
    ///
    /// Returns `f32::INFINITY` when the shape is empty.
    pub fn distance(&self, point: Vec2) -> f32 {
        let Some((first, rest)) = self.parts().split_first() else {
            return f32::INFINITY;
        };
        let mut d = first.distance(point);
        for part in rest {
            d = smooth_union(d, part.distance(point), part.melt);
        }
        d
    }

    /// Packs active primitives for the unified `glass.frag` / `glass_mask.frag` uniforms.
    #[cfg_attr(
        not(any(feature = "gpu", all(windows, feature = "d3d11"))),
        allow(dead_code)
    )]
    pub(crate) fn pack_gpu(
        &self,
        offset: [f32; 2],
    ) -> (
        f32,
        [[f32; 4]; MORPH_MAX_PARTS],
        [[f32; 4]; MORPH_MAX_PARTS],
    ) {
        let mut rects = [[0.0; 4]; MORPH_MAX_PARTS];
        let mut styles = [[0.0; 4]; MORPH_MAX_PARTS];
        for (i, part) in self.parts().iter().enumerate() {
            rects[i] = [
                part.center.x + offset[0],
                part.center.y + offset[1],
                part.size.x * 0.5,
                part.size.y * 0.5,
            ];
            styles[i] = [part.radius, part.smoothing, part.capsule, part.melt];
        }
        (self.count as f32, rects, styles)
    }
}

/// How far the backdrop must extend past the canvas on every side, in pixels.
pub fn shadow_border(scale: f32) -> u32 {
    (SHADOW_BORDER * scale).ceil() as u32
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

    /// A 400 by 50 pill with a circle `gap` pixels from its right end.
    fn near(gap: f32, melt: f32) -> MorphShape {
        MorphShape::pill(vec2(300.0, 100.0), vec2(400.0, 50.0), 1.0).with_circle(
            vec2(525.0 + gap, 100.0),
            25.0,
            melt,
        )
    }

    #[test]
    fn pill_circle_and_panel_are_exact_at_rest() {
        let shape = near(60.0, 0.0);
        assert!(shape.distance(vec2(300.0, 100.0)) < 0.0);
        assert!(shape.distance(vec2(500.0, 100.0)).abs() < 1e-3);
        assert!(shape.distance(vec2(585.0, 100.0)) < 0.0);
        assert!(shape.distance(vec2(560.0, 100.0)).abs() < 1e-3);
        assert!(shape.distance(vec2(530.0, 100.0)) > 0.0);

        let circle = MorphShape::circle(vec2(100.0, 100.0), 25.0, 1.0);
        assert!((circle.distance(vec2(125.0, 100.0))).abs() < 1e-4);
        assert!((circle.distance(vec2(100.0, 100.0)) + 25.0).abs() < 1e-4);

        let panel = MorphShape::panel(vec2(200.0, 150.0), vec2(300.0, 200.0), 20.0, 1.0);
        assert!(panel.distance(vec2(200.0, 150.0)) < 0.0);
        assert!((panel.distance(vec2(350.0, 150.0))).abs() < 1e-3);
        assert!(panel.distance(vec2(351.0, 150.0)) > 0.0);
    }

    #[test]
    fn a_circle_connects_within_half_its_melt() {
        assert!(near(19.0, 40.0).distance(vec2(509.5, 100.0)) < 0.0);
        assert!(near(21.0, 40.0).distance(vec2(510.5, 100.0)) > 0.0);
    }

    #[test]
    fn two_pills_melt_together() {
        let a = MorphPart::pill(vec2(100.0, 100.0), vec2(120.0, 40.0));
        let b = MorphPart::pill(vec2(236.0, 100.0), vec2(120.0, 40.0)).with_melt(40.0);
        let toolbar = MorphShape::from_parts(&[a, b], 1.0);
        let bridge = vec2(168.0, 100.0);
        assert!(a.distance(bridge) > 0.0 && b.distance(bridge) > 0.0);
        assert!(toolbar.distance(bridge) < 0.0);
    }

    #[test]
    fn circle_and_panel_melt_together() {
        let btn = MorphPart::circle(vec2(100.0, 100.0), 24.0);
        let menu = MorphPart::panel(vec2(210.0, 150.0), vec2(160.0, 120.0), 18.0).with_melt(40.0);
        let popover = MorphShape::from_parts(&[btn, menu], 1.0);
        let bridge = vec2(127.0, 105.0);
        assert!(btn.distance(bridge) > 0.0 && menu.distance(bridge) > 0.0);
        assert!(popover.distance(bridge) < 0.0);
    }

    #[test]
    fn a_bar_grows_into_a_panel_without_jumps() {
        let at = |height: f32| {
            MorphShape::growing(vec2(200.0, 200.0), vec2(300.0, height), 50.0, 22.0, 1.0)
        };
        for i in 0..1000 {
            let height = 50.0 + i as f32 * 0.04;
            let (a, b) = (at(height), at(height + 0.04));
            for x in 50..120 {
                for y in 175..225 {
                    let step = (a.distance(vec2(x as f32, y as f32))
                        - b.distance(vec2(x as f32, y as f32)))
                    .abs();
                    assert!(step < 0.15, "height {height}: {step} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn capacity_is_capped_at_max_parts() {
        let mut shape = MorphShape::new(1.0);
        for i in 0..MORPH_MAX_PARTS {
            assert!(shape.push(MorphPart::circle(vec2(i as f32 * 10.0, 0.0), 4.0)));
        }
        assert_eq!(shape.len(), MORPH_MAX_PARTS);
        assert!(!shape.push(MorphPart::circle(vec2(100.0, 0.0), 4.0)));
        assert_eq!(shape.len(), MORPH_MAX_PARTS);
    }

    #[test]
    fn bounds_and_visual_bounds_account_for_melt() {
        let empty = MorphShape::new(1.0);
        assert!(empty.is_empty());
        assert_eq!(empty.bounds(), [0.0; 4]);
        assert_eq!(empty.visual_bounds(), [0.0; 4]);
        assert!(empty.distance(Vec2::ZERO).is_infinite());

        let shape = MorphShape::pill(vec2(100.0, 50.0), vec2(80.0, 40.0), 1.0).with_circle(
            vec2(160.0, 50.0),
            20.0,
            40.0,
        );
        assert_eq!(shape.bounds(), [60.0, 30.0, 120.0, 40.0]);
        assert_eq!(shape.visual_bounds(), [50.0, 20.0, 140.0, 60.0]);
    }

    #[test]
    fn shadow_border_scales_and_rounds_up() {
        assert_eq!(shadow_border(1.0), 48);
        assert_eq!(shadow_border(1.5), 72);
        assert_eq!(shadow_border(1.25), 60);
    }
}
