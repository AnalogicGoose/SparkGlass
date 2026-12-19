//! Platform-neutral SparkGlass vocabulary.
//!
//! This module deliberately has no knowledge of Macroquad, WinUI, GTK, or a
//! GPU API.  A product UI requests a semantic `GlassStyle`; a platform
//! renderer maps it to the native compositor/effect pipeline it supports.
#![allow(dead_code)] // Public semantic vocabulary is consumed by future UI backends.

use glam::{Vec2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassStyle {
    Thin,
    Regular,
    Prominent,
    Control,
    Navigation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassQuality {
    Ultra,
    High,
    Medium,
    Low,
    Fallback,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassInteraction {
    Idle,
    Hovered,
    Pressed,
    Dragged,
    Selected,
}

/// Roadmap Phase 9.5 ("Interaction Illumination"): how strongly a surface's
/// edge should glow for its current `GlassInteraction` state, 0..1. `Idle`
/// is exactly `0.0` — a true no-op, so every surface that's never touched
/// (every visual regression golden, every style-gallery scene) renders
/// unchanged. The ordering (hover < selected < pressed < dragged) is a
/// judgment call, not derived from anything — the roadmap specifies the
/// *mechanism* ("pointer/touch → energy field → local glow → edge
/// response"), not these particular numbers.
pub fn interaction_energy(interaction: GlassInteraction) -> f32 {
    match interaction {
        GlassInteraction::Idle => 0.0,
        GlassInteraction::Hovered => 0.25,
        GlassInteraction::Selected => 0.35,
        GlassInteraction::Pressed => 0.55,
        GlassInteraction::Dragged => 1.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GlassMaterial {
    pub frost_radius: f32,
    pub tint_opacity: f32,
    pub dark_tint: bool,
    /// Final color-grade stage in `glass.frag`, applied after tint and
    /// before highlights. `1.0` (the `preset()` default) is a no-op — every
    /// shipped style is neutral here unless a product opts in.
    pub saturation: f32,
    /// See `saturation`. `0.0` is a no-op.
    pub brightness: f32,
    /// See `saturation`. `1.0` is a no-op.
    pub contrast: f32,
    /// Roadmap Phase 8.8 "Clear Material Dimming": darkens the refracted
    /// backdrop in proportion to its own local luminance, before highlights
    /// are added — protects legibility of whatever native foreground
    /// content the host draws on top of a high-transmission ("Clear")
    /// surface. `0.0` (the `preset()` default) is a no-op; it's meant to be
    /// opted into per-style, not applied globally.
    pub clear_dimming: f32,
    /// Roadmap Phase 8.5 "Adaptive Material Response": scales how much
    /// extra rim/edge separation `glass.frag` adds in front of a locally
    /// "busy" backdrop (where the sharp and frosted samples disagree the
    /// most) — see 8.7's "busy backgrounds may require stronger
    /// separation". `0.0` (the `preset()` default) is a no-op.
    pub adaptive_response: f32,
    /// Roadmap Phase 8.5 "Adaptive Material Response" — the "backdrop
    /// color characteristics" input specifically: how much the rim glow's
    /// color comes from the backdrop just outside the glass edge, instead
    /// of always being a fixed light/dark constant. `0.0` (the `preset()`
    /// default) keeps the original fixed-color rim exactly as before —
    /// real Apple Liquid Glass (see the Apple Music reference screenshots
    /// in `docs/references/apple-liquid-glass/`) visibly picks up color
    /// from nearby content (e.g. album art) at its edge; this is what lets
    /// a product opt into that per style instead of getting it globally.
    pub ambient_reflection: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GlassOptics {
    pub refraction_strength: f32,
    pub depth: f32,
    pub dispersion: f32,
    /// Not yet wired to any shader uniform — `glass.frag`'s SDF-based edge
    /// curvature is currently derived entirely from `depth`/`smoothing`,
    /// not a separate curvature input. Setting this has no visual effect
    /// today. Verified by grep: every write-site sets a constant (0.6), no
    /// read-site exists anywhere in either renderer.
    pub surface_curvature: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GlassLighting {
    pub intensity: f32,
    pub angle_degrees: f32,
    pub splay: f32,
    pub shadow_strength: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum GlassGeometry {
    RoundedRect {
        center: Vec2,
        size: Vec2,
        radius: f32,
        smoothing: f32,
    },
}

impl GlassGeometry {
    pub fn center(self) -> Vec2 {
        match self {
            Self::RoundedRect { center, .. } => center,
        }
    }
    pub fn size(self) -> Vec2 {
        match self {
            Self::RoundedRect { size, .. } => size,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Self::RoundedRect { radius, .. } => radius,
        }
    }
    pub fn smoothing(self) -> f32 {
        match self {
            Self::RoundedRect { smoothing, .. } => smoothing,
        }
    }

    /// CPU hit testing mirrors the rounded rectangle used by the renderer.
    pub fn contains(self, point: Vec2) -> bool {
        let half = self.size() * 0.5;
        let radius = self.radius().min(half.x).min(half.y);
        let q = (point - self.center()).abs() - half + vec2(radius, radius);
        q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - radius <= 0.0
    }

    pub fn with_center(self, center: Vec2) -> Self {
        match self {
            Self::RoundedRect {
                size,
                radius,
                smoothing,
                ..
            } => Self::RoundedRect {
                center,
                size,
                radius,
                smoothing,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GlassSurface {
    pub id: u64,
    pub geometry: GlassGeometry,
    pub material: GlassMaterial,
    pub optics: GlassOptics,
    pub lighting: GlassLighting,
    /// Wired via `interaction_energy()` to a real shader uniform (Phase
    /// 9.5, "Interaction Illumination") — a surface's edge glows while
    /// it's being interacted with. `main.rs` sets this to `Dragged` while
    /// dragging a panel; `Hovered`/`Pressed`/`Selected` exist in the enum
    /// but nothing currently sets them (no hover/press-vs-click detection
    /// exists in any host yet).
    pub interaction: GlassInteraction,
    pub style: GlassStyle,
}

#[derive(Debug)]
pub struct GlassGroup {
    pub name: &'static str,
    pub surface_ids: Vec<u64>,
    pub style: GlassStyle,
}

/// Roadmap Phase 9.1 ("Explicit Glass Containers"): why a group couldn't be
/// declared or why a lookup couldn't be made — see `GlassScene::add_group`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupError {
    /// `add_group` was called with an empty `surface_ids` — a container
    /// with no members isn't a container.
    EmptyGroup,
    /// Another group already used this name; names are how product code
    /// looks a group back up, so they must be unique within a scene.
    DuplicateName,
    /// `surface_ids` referenced an id that isn't in `GlassScene::surfaces`
    /// at the time `add_group` was called.
    UnknownSurfaceId(u64),
}

impl std::fmt::Display for GroupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyGroup => write!(f, "a glass group needs at least one surface"),
            Self::DuplicateName => write!(f, "a group with this name already exists in the scene"),
            Self::UnknownSurfaceId(id) => write!(f, "surface id {id} is not in this scene"),
        }
    }
}

impl std::error::Error for GroupError {}

/// Per-window shared rendering state. Its backdrop is rendered once by the
/// renderer, then all surfaces sample it in this common coordinate system.
#[derive(Debug)]
pub struct GlassScene {
    pub surfaces: Vec<GlassSurface>,
    pub groups: Vec<GlassGroup>,
    pub quality: GlassQuality,
    /// Genuinely wired: both renderers zero a surface's frost when this is
    /// set (see `surface_frost()` in `src/renderer.rs` and
    /// `src/backend/gl/renderer.rs`).
    pub reduced_transparency: bool,
    /// Accepted (including from the FFI frame struct) but not yet
    /// consumed by any renderer — there's no animation/motion system yet
    /// for it to reduce (roadmap Phase 9.4 "Morphing").
    pub reduced_motion: bool,
    pub frame: u64,
}

impl GlassScene {
    pub fn new(surfaces: Vec<GlassSurface>) -> Self {
        Self {
            surfaces,
            // Starts empty rather than seeded with placeholder data, since
            // fabricated group membership referencing hardcoded surface
            // ids would be wrong for any scene that doesn't happen to
            // match them. Call `add_group` once the real surfaces (and
            // their real ids) are known — see Phase 9.1 below.
            groups: Vec::new(),
            quality: GlassQuality::High,
            reduced_transparency: false,
            reduced_motion: false,
            frame: 0,
        }
    }

    pub fn surface_at(&self, point: Vec2) -> Option<usize> {
        self.surfaces
            .iter()
            .rposition(|surface| surface.geometry.contains(point))
    }

    pub fn bring_to_front(&mut self, index: usize) {
        let surface = self.surfaces.remove(index);
        self.surfaces.push(surface);
    }

    /// Roadmap Phase 9.1 ("Explicit Glass Containers"): declares that
    /// `surface_ids` belong to one material region. Membership is by
    /// stable `id`, not vector index, so it survives `bring_to_front`/
    /// `bring_group_to_front` reordering `self.surfaces` — the same reason
    /// `GlassSurface::id` exists at all (see `surface_at`'s hit-testing).
    ///
    /// Every id must already be in `self.surfaces`, and the name must be
    /// unique within this scene — see `GroupError`.
    pub fn add_group(&mut self, name: &'static str, style: GlassStyle, surface_ids: Vec<u64>) -> Result<(), GroupError> {
        if surface_ids.is_empty() {
            return Err(GroupError::EmptyGroup);
        }
        if self.groups.iter().any(|g| g.name == name) {
            return Err(GroupError::DuplicateName);
        }
        for &id in &surface_ids {
            if !self.surfaces.iter().any(|s| s.id == id) {
                return Err(GroupError::UnknownSurfaceId(id));
            }
        }
        self.groups.push(GlassGroup { name, surface_ids, style });
        Ok(())
    }

    pub fn group(&self, name: &str) -> Option<&GlassGroup> {
        self.groups.iter().find(|g| g.name == name)
    }

    /// Every surface currently in `self.surfaces` belonging to group
    /// `name`, in their current z-order. A member id with no matching
    /// surface (removed from the scene after the group was declared) is
    /// silently skipped — group membership tracks intent, not scene
    /// lifetime, so this is not an error case.
    pub fn group_surfaces<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a GlassSurface> + 'a {
        let ids = self.group(name).map(|g| g.surface_ids.clone()).unwrap_or_default();
        self.surfaces.iter().filter(move |s| ids.contains(&s.id))
    }

    /// The group-level equivalent of `bring_to_front`: moves every member
    /// surface to the front together, preserving their relative order, so
    /// e.g. dragging a panel with an attached control pill can move the
    /// whole cluster without the pill getting left behind underneath it.
    /// A no-op if `name` doesn't exist.
    pub fn bring_group_to_front(&mut self, name: &str) {
        let Some(ids) = self.group(name).map(|g| g.surface_ids.clone()) else {
            return;
        };
        let (mut moved, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.surfaces)
            .into_iter()
            .partition(|s| ids.contains(&s.id));
        moved.sort_by_key(|s| ids.iter().position(|&id| id == s.id));
        self.surfaces = rest;
        self.surfaces.extend(moved);
    }

    /// Forces every member surface's `.style` to match the group's —
    /// Phase 9.1's "these elements belong to one material region" as
    /// something enforceable, not just a convention the caller has to
    /// remember by hand on every surface individually. Extends Phase
    /// 8.1's per-style material bucketing (`preset()`) to the container
    /// level. A no-op if `name` doesn't exist.
    pub fn apply_group_style(&mut self, name: &str) {
        let Some((ids, style)) = self.group(name).map(|g| (g.surface_ids.clone(), g.style)) else {
            return;
        };
        for surface in &mut self.surfaces {
            if ids.contains(&surface.id) {
                surface.style = style;
            }
        }
    }

    /// Roadmap Phase 9.3 ("Shared/Merged SDF"): if `surface` belongs to a
    /// group, and its nearest *other* member is close enough, returns that
    /// neighbor plus a 0..1 blend strength that fades in as they approach
    /// and fades out as they separate (never snaps on/off at a hard
    /// threshold) — a renderer uses this to smooth-min the two surfaces'
    /// SDFs into one continuous shape instead of two overlapping ones with
    /// a visible seam. Returns `None` (a true no-op — see `glass.frag`'s
    /// `u_merge`) for a surface with no group, a group of one, a neighbor
    /// further than `MERGE_START_DISTANCE` away, or — see below — a
    /// surface that isn't the pair's topmost member.
    ///
    /// **Only the later-drawn (topmost) member of a pair merges.** Early
    /// versions of this had *both* members merge symmetrically, so each
    /// independently rendered the *entire* union shape and they visually
    /// fought each other — the bottom one's rendering would get almost
    /// entirely overwritten by the top one's now-expanded coverage,
    /// producing two differently-lit halves instead of one continuous
    /// material. Since alpha compositing already draws surfaces
    /// back-to-front, only the top surface needs to extend its own
    /// coverage over the seam; the bottom one renders itself normally
    /// (unmerged) and gets covered anyway wherever the two overlap.
    ///
    /// The gap estimate below approximates each surface as a circle (radius
    /// = the average of its half-width and half-height) — deliberately not
    /// exact rounded-rect-to-rounded-rect distance, since this only needs
    /// to be good enough to drive a smooth blend *strength*; the actual
    /// pixel-perfect merge shape comes from the real SDFs in the shader.
    pub fn merge_partner(&self, surface: &GlassSurface) -> Option<(&GlassSurface, f32)> {
        const MERGE_START_DISTANCE: f32 = 120.0;

        let group = self
            .groups
            .iter()
            .find(|g| g.surface_ids.contains(&surface.id))?;
        let neighbor = group
            .surface_ids
            .iter()
            .filter(|&&id| id != surface.id)
            .filter_map(|&id| self.surfaces.iter().find(|s| s.id == id))
            .min_by(|a, b| {
                let da = a.geometry.center().distance(surface.geometry.center());
                let db = b.geometry.center().distance(surface.geometry.center());
                da.total_cmp(&db)
            })?;

        let approx_radius = |s: &GlassSurface| (s.geometry.size().x + s.geometry.size().y) * 0.25;
        let gap = surface.geometry.center().distance(neighbor.geometry.center())
            - approx_radius(surface)
            - approx_radius(neighbor);
        if gap >= MERGE_START_DISTANCE {
            return None;
        }

        let surface_index = self.surfaces.iter().position(|s| s.id == surface.id)?;
        let neighbor_index = self.surfaces.iter().position(|s| s.id == neighbor.id)?;
        if surface_index < neighbor_index {
            return None;
        }

        let strength = 1.0 - (gap.max(0.0) / MERGE_START_DISTANCE);
        Some((neighbor, strength.clamp(0.0, 1.0)))
    }
}

/// Sane semantic defaults. Product code should choose these rather than pass
/// shader constants around.
///
/// Frost/tint are bucketed by size class, matching the Figma reference's own
/// `Frost - Regular` (6, small pill-sized controls) vs `Frost - Large` (16,
/// full panels) split — see `docs/references/figma-liquid-glass/README.md`.
/// `refraction_strength`/`depth`/`dispersion`/lighting stay flat across
/// styles below because that also matches the reference: those values were
/// identical across every instance checked there, regardless of size or
/// light/dark variant.
pub fn preset(style: GlassStyle, dark_tint: bool) -> (GlassMaterial, GlassOptics, GlassLighting) {
    let (frost_radius, tint_opacity) = match style {
        GlassStyle::Thin | GlassStyle::Control => (6.0, 0.15),
        GlassStyle::Regular | GlassStyle::Navigation => (16.0, 1.0),
        GlassStyle::Prominent => (22.0, 1.0),
    };
    (
        GlassMaterial {
            frost_radius,
            tint_opacity,
            dark_tint,
            saturation: 1.0,
            brightness: 0.0,
            contrast: 1.0,
            clear_dimming: 0.0,
            adaptive_response: 0.0,
            ambient_reflection: 0.0,
        },
        GlassOptics {
            refraction_strength: 2.0,
            depth: 30.0,
            dispersion: 0.2,
            surface_curvature: 0.6,
        },
        GlassLighting {
            intensity: 0.25,
            angle_degrees: 0.0,
            splay: 0.2,
            shadow_strength: 1.0,
        },
    )
}

/// At the clear end of Goosic's Liquid Glass slider, the share of frost radius
/// kept so foreground text remains legible.
pub const CLEAR_FROST_FACTOR: f32 = 0.4;

/// At the clear end of Goosic's Liquid Glass slider, the share of tint fill
/// kept so the backdrop's color shows through.
pub const CLEAR_TINT_FACTOR: f32 = 0.15;

/// Gray level (`0.0..=1.0`) that Apple's dark Liquid Glass shows over a flat
/// `#1E1E1E` backdrop at the clear end of the tint range (`#3C3C3C`), measured
/// from macOS captures of a dark player bar on 2026-12-19.
pub const APPLE_DARK_FILL_CLEAR: f32 = 60.0 / 255.0;

/// Gray level Apple's dark Liquid Glass shows over the same backdrop when
/// fully tinted (`#2E2E2E`).
pub const APPLE_DARK_FILL_TINTED: f32 = 46.0 / 255.0;

/// Backdrop the Apple dark fill was measured over (`#1E1E1E`).
pub const APPLE_DARK_REFERENCE_BACKDROP: f32 = 30.0 / 255.0;

/// Luminosity level for `glass.frag`'s dark tint (`u_dark_level`) at a given
/// `tint_opacity`, so that over [`APPLE_DARK_REFERENCE_BACKDROP`] the glass
/// reads as [`APPLE_DARK_FILL_CLEAR`] at the clear end ([`CLEAR_TINT_FACTOR`])
/// and [`APPLE_DARK_FILL_TINTED`] at `1.0`, moving linearly in between.
///
/// The shader keeps Figma's Dark recipe (two Luminosity fills at
/// `0.5 * tint_opacity`, then a Lighten at `tint_opacity`), which over a
/// backdrop darker than the level gives
/// `level + (backdrop - level) * (1 - t / 2)^2 * (1 - t)`. This inverts that
/// for the measured target. Below the clear end the clear-end level is kept,
/// so the veil fades out with `tint_opacity` instead of brightening.
pub fn dark_tint_level(tint_opacity: f32) -> f32 {
    let t = tint_opacity.clamp(CLEAR_TINT_FACTOR, 1.0);
    let along = (t - CLEAR_TINT_FACTOR) / (1.0 - CLEAR_TINT_FACTOR);
    let target = APPLE_DARK_FILL_CLEAR + (APPLE_DARK_FILL_TINTED - APPLE_DARK_FILL_CLEAR) * along;
    let keep = (1.0 - t * 0.5).powi(2) * (1.0 - t);
    ((target - APPLE_DARK_REFERENCE_BACKDROP * keep) / (1.0 - keep)).clamp(0.0, 1.0)
}

/// Interpolates from `clear` (at `tint = 0.0`) to `tinted` (at `tint = 1.0`),
/// clamping `tint` to `0.0..=1.0`.
pub fn toward_tinted(tint: f32, clear: f32, tinted: f32) -> f32 {
    clear + (tinted - clear) * tint.clamp(0.0, 1.0)
}

/// Scales [`preset`] by Goosic's Clear-to-Tinted `tint` slider (`0.0..=1.0`)
/// and HiDPI `scale` (`>= 1.0`).
///
/// Frost radius and bezel depth scale with device pixel density; `frost_radius`
/// and `tint_opacity` interpolate from [`CLEAR_FROST_FACTOR`] /
/// [`CLEAR_TINT_FACTOR`] at `0.0` to full Figma values at `1.0`. Refraction,
/// dispersion, and lighting remain unchanged.
pub fn preset_with_tint(
    style: GlassStyle,
    dark_tint: bool,
    tint: f32,
    scale: f32,
) -> (GlassMaterial, GlassOptics, GlassLighting) {
    let (mut material, mut optics, lighting) = preset(style, dark_tint);
    let scale = scale.max(1.0);
    material.frost_radius *= scale * toward_tinted(tint, CLEAR_FROST_FACTOR, 1.0);
    material.tint_opacity *= toward_tinted(tint, CLEAR_TINT_FACTOR, 1.0);
    optics.depth *= scale;
    (material, optics, lighting)
}

/// GoosicReborn's 12 production glass surface archetypes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassPreset {
    /// Flush full-height docked sidebar.
    Sidebar,
    /// Narrow overlay drawer sidebar over page content.
    SidebarOverlay,
    /// Right-hand Lyrics / Up Next side panel.
    SidePanel,
    /// Floating bottom playback capsule (full pill).
    #[default]
    PlayerPill,
    /// Narrow two-row floating playback capsule.
    PlayerStacked,
    /// Floating transparent Search entry pill.
    SearchPill,
    /// Linked segmented category selector pill.
    SegmentedPill,
    /// Immersive or floating glass capsule (Full Player / Mini Player chrome, sidebar toggle).
    Capsule,
    /// Circular frosted icon button (Like, More, Artist Hero About/Subscribe).
    Circle,
    /// Full Player clear glass capsule over artwork: stays light-tinted without drop shadow.
    ClearCapsule,
    /// Full Player clear glass circle (Like, More) over artwork.
    ClearCircle,
    /// Rounded glass card (Find bar, inline notices, settings card).
    Card,
}

impl GlassPreset {
    pub const ALL: [GlassPreset; 12] = [
        Self::Sidebar,
        Self::SidebarOverlay,
        Self::SidePanel,
        Self::PlayerPill,
        Self::PlayerStacked,
        Self::SearchPill,
        Self::SegmentedPill,
        Self::Capsule,
        Self::Circle,
        Self::ClearCapsule,
        Self::ClearCircle,
        Self::Card,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sidebar => "Sidebar",
            Self::SidebarOverlay => "Sidebar Overlay",
            Self::SidePanel => "Side Panel",
            Self::PlayerPill => "Player Pill",
            Self::PlayerStacked => "Player Stacked",
            Self::SearchPill => "Search Pill",
            Self::SegmentedPill => "Segmented Pill",
            Self::Capsule => "Capsule",
            Self::Circle => "Circle",
            Self::ClearCapsule => "Clear Capsule",
            Self::ClearCircle => "Clear Circle",
            Self::Card => "Card",
        }
    }

    pub fn style(self) -> GlassStyle {
        match self {
            Self::ClearCapsule | Self::ClearCircle => GlassStyle::Thin,
            Self::Sidebar | Self::SidebarOverlay | Self::SidePanel => GlassStyle::Navigation,
            _ => GlassStyle::Regular,
        }
    }

    /// Corner radius in device pixels for a surface of `height` device pixels
    /// at display `scale`.
    pub fn corner_radius(self, height: f32, scale: f32) -> f32 {
        let scale = scale.max(1.0);
        match self {
            Self::Sidebar | Self::SidebarOverlay | Self::SidePanel => 0.0,
            Self::PlayerStacked => (26.0 * scale).min(height * 0.5),
            Self::Card => (14.0 * scale).min(height * 0.5),
            Self::PlayerPill
            | Self::SearchPill
            | Self::SegmentedPill
            | Self::Capsule
            | Self::Circle
            | Self::ClearCapsule
            | Self::ClearCircle => height * 0.5,
        }
    }

    /// Continuous-corner smoothing: only cards and stacked player keep the iOS
    /// squircle (`0.6`), because on capsules and circles it flattens round ends
    /// into cut edges.
    pub fn corner_smoothing(self) -> f32 {
        match self {
            Self::PlayerStacked | Self::Card => 0.6,
            _ => 0.0,
        }
    }

    /// Clear full-player controls sit over artwork and keep the light tint even
    /// when `dark_mode` is true.
    pub fn uses_dark_tint(self, dark_mode: bool) -> bool {
        dark_mode && !matches!(self, Self::ClearCapsule | Self::ClearCircle)
    }

    /// Docked panels and clear full-player controls omit drop shadows.
    pub fn shadow_strength(self) -> f32 {
        match self {
            Self::Sidebar | Self::SidePanel | Self::ClearCapsule | Self::ClearCircle => 0.0,
            _ => 1.0,
        }
    }

    /// Builds a complete [`GlassSurface`] for this preset in device pixels.
    pub fn build_surface(
        self,
        id: u64,
        center: Vec2,
        size: Vec2,
        dark_mode: bool,
        tint: f32,
        scale: f32,
    ) -> GlassSurface {
        let dark = self.uses_dark_tint(dark_mode);
        let style = self.style();
        let (material, optics, mut lighting) = preset_with_tint(style, dark, tint, scale);
        lighting.shadow_strength = self.shadow_strength();
        GlassSurface {
            id,
            geometry: GlassGeometry::RoundedRect {
                center,
                size,
                radius: self.corner_radius(size.y, scale),
                smoothing: self.corner_smoothing(),
            },
            material,
            optics,
            lighting,
            interaction: GlassInteraction::Idle,
            style,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_geometry_uses_scene_coordinates_for_hit_testing() {
        let geometry = GlassGeometry::RoundedRect {
            center: vec2(100.0, 100.0),
            size: vec2(80.0, 40.0),
            radius: 20.0,
            smoothing: 0.0,
        };
        assert!(geometry.contains(vec2(100.0, 100.0)));
        assert!(!geometry.contains(vec2(20.0, 100.0)));
    }

    #[test]
    fn thin_preset_preserves_the_clear_material_values() {
        let (material, optics, lighting) = preset(GlassStyle::Thin, false);
        assert_eq!(material.frost_radius, 6.0);
        assert_eq!(material.tint_opacity, 0.15);
        assert_eq!(optics.refraction_strength, 2.0);
        assert_eq!(lighting.intensity, 0.25);
    }

    #[test]
    fn every_style_ships_the_phase_8_color_and_adaptive_knobs_as_no_ops() {
        for style in [
            GlassStyle::Thin,
            GlassStyle::Regular,
            GlassStyle::Prominent,
            GlassStyle::Control,
            GlassStyle::Navigation,
        ] {
            let (material, ..) = preset(style, false);
            assert_eq!(material.saturation, 1.0, "{style:?}");
            assert_eq!(material.brightness, 0.0, "{style:?}");
            assert_eq!(material.contrast, 1.0, "{style:?}");
            assert_eq!(material.clear_dimming, 0.0, "{style:?}");
            assert_eq!(material.adaptive_response, 0.0, "{style:?}");
            assert_eq!(material.ambient_reflection, 0.0, "{style:?}");
        }
    }

    fn test_surface(id: u64) -> GlassSurface {
        test_surface_at(id, Vec2::ZERO, vec2(10.0, 10.0))
    }

    fn test_surface_at(id: u64, center: Vec2, size: Vec2) -> GlassSurface {
        let (material, optics, lighting) = preset(GlassStyle::Regular, false);
        GlassSurface {
            id,
            geometry: GlassGeometry::RoundedRect {
                center,
                size,
                radius: 4.0,
                smoothing: 0.0,
            },
            material,
            optics,
            lighting,
            interaction: GlassInteraction::Idle,
            style: GlassStyle::Regular,
        }
    }

    #[test]
    fn add_group_rejects_empty_duplicate_and_unknown_ids() {
        let mut scene = GlassScene::new(vec![test_surface(1), test_surface(2)]);
        assert_eq!(scene.add_group("panel", GlassStyle::Regular, vec![]), Err(GroupError::EmptyGroup));
        assert_eq!(
            scene.add_group("panel", GlassStyle::Regular, vec![99]),
            Err(GroupError::UnknownSurfaceId(99))
        );
        assert_eq!(scene.add_group("panel", GlassStyle::Regular, vec![1, 2]), Ok(()));
        assert_eq!(
            scene.add_group("panel", GlassStyle::Regular, vec![1]),
            Err(GroupError::DuplicateName)
        );
    }

    #[test]
    fn group_surfaces_returns_only_members_and_skips_removed_ones() {
        let mut scene = GlassScene::new(vec![test_surface(1), test_surface(2), test_surface(3)]);
        scene.add_group("cluster", GlassStyle::Regular, vec![1, 3]).unwrap();
        let members: Vec<u64> = scene.group_surfaces("cluster").map(|s| s.id).collect();
        assert_eq!(members, vec![1, 3]);

        // Removing a member surface from the scene (not from the group —
        // membership tracks intent, not scene lifetime) shouldn't panic or
        // resurrect it.
        scene.surfaces.retain(|s| s.id != 3);
        let members: Vec<u64> = scene.group_surfaces("cluster").map(|s| s.id).collect();
        assert_eq!(members, vec![1]);
    }

    #[test]
    fn bring_group_to_front_moves_members_together_preserving_relative_order() {
        let mut scene = GlassScene::new(vec![test_surface(1), test_surface(2), test_surface(3), test_surface(4)]);
        // Group declared as [1, 3]; scene z-order is currently [1, 2, 3, 4].
        scene.add_group("cluster", GlassStyle::Regular, vec![1, 3]).unwrap();
        scene.bring_group_to_front("cluster");
        let order: Vec<u64> = scene.surfaces.iter().map(|s| s.id).collect();
        // Non-members keep their relative order at the back; members move
        // to the front together, in the group's declared order (matching
        // `add_group`'s [1, 3], not whatever order `partition` happened to
        // leave them in).
        assert_eq!(order, vec![2, 4, 1, 3]);
    }

    #[test]
    fn bring_group_to_front_is_a_no_op_for_an_unknown_group() {
        let mut scene = GlassScene::new(vec![test_surface(1), test_surface(2)]);
        scene.bring_group_to_front("does-not-exist");
        let order: Vec<u64> = scene.surfaces.iter().map(|s| s.id).collect();
        assert_eq!(order, vec![1, 2]);
    }

    #[test]
    fn apply_group_style_only_touches_members() {
        let mut scene = GlassScene::new(vec![test_surface(1), test_surface(2)]);
        scene.add_group("pill", GlassStyle::Control, vec![1]).unwrap();
        scene.apply_group_style("pill");
        assert_eq!(scene.surfaces[0].style, GlassStyle::Control);
        assert_eq!(scene.surfaces[1].style, GlassStyle::Regular);
    }

    #[test]
    fn interaction_energy_is_a_true_no_op_at_idle_and_increases_toward_dragged() {
        assert_eq!(interaction_energy(GlassInteraction::Idle), 0.0);
        let energies = [
            interaction_energy(GlassInteraction::Hovered),
            interaction_energy(GlassInteraction::Selected),
            interaction_energy(GlassInteraction::Pressed),
            interaction_energy(GlassInteraction::Dragged),
        ];
        for pair in energies.windows(2) {
            assert!(pair[0] < pair[1], "{energies:?} should be strictly increasing");
        }
        assert_eq!(interaction_energy(GlassInteraction::Dragged), 1.0);
    }

    #[test]
    fn merge_partner_is_none_without_a_group() {
        let scene = GlassScene::new(vec![
            test_surface_at(1, vec2(0.0, 0.0), vec2(100.0, 100.0)),
            test_surface_at(2, vec2(10.0, 0.0), vec2(100.0, 100.0)),
        ]);
        assert!(scene.merge_partner(&scene.surfaces[0]).is_none());
    }

    #[test]
    fn merge_partner_is_none_for_a_lone_group_member() {
        let mut scene = GlassScene::new(vec![
            test_surface_at(1, vec2(0.0, 0.0), vec2(100.0, 100.0)),
            test_surface_at(2, vec2(10.0, 0.0), vec2(100.0, 100.0)),
        ]);
        scene.add_group("solo", GlassStyle::Regular, vec![1]).unwrap();
        assert!(scene.merge_partner(&scene.surfaces[0]).is_none());
    }

    #[test]
    fn merge_partner_is_none_when_group_members_are_far_apart() {
        let mut scene = GlassScene::new(vec![
            test_surface_at(1, vec2(0.0, 0.0), vec2(50.0, 50.0)),
            test_surface_at(2, vec2(2000.0, 0.0), vec2(50.0, 50.0)),
        ]);
        scene.add_group("far", GlassStyle::Regular, vec![1, 2]).unwrap();
        assert!(scene.merge_partner(&scene.surfaces[0]).is_none());
    }

    #[test]
    fn merge_partner_strengthens_as_group_members_get_closer() {
        // merge_partner only returns Some for the *later*-drawn (higher
        // index) member of a pair — surfaces[1], not surfaces[0] — see its
        // doc comment for why both merging symmetrically looked wrong.
        let mut far = GlassScene::new(vec![
            test_surface_at(1, vec2(0.0, 0.0), vec2(100.0, 100.0)),
            test_surface_at(2, vec2(150.0, 0.0), vec2(100.0, 100.0)),
        ]);
        far.add_group("pair", GlassStyle::Regular, vec![1, 2]).unwrap();
        assert!(far.merge_partner(&far.surfaces[0]).is_none(), "bottom member never merges");
        let (partner, far_strength) = far.merge_partner(&far.surfaces[1]).expect("close enough to merge");
        assert_eq!(partner.id, 1);
        assert!(far_strength > 0.0 && far_strength < 1.0, "{far_strength}");

        let mut close = GlassScene::new(vec![
            test_surface_at(1, vec2(0.0, 0.0), vec2(100.0, 100.0)),
            test_surface_at(2, vec2(20.0, 0.0), vec2(100.0, 100.0)),
        ]);
        close.add_group("pair", GlassStyle::Regular, vec![1, 2]).unwrap();
        let (_, close_strength) = close.merge_partner(&close.surfaces[1]).expect("close enough to merge");

        assert!(
            close_strength > far_strength,
            "closer surfaces should merge more strongly: {close_strength} vs {far_strength}"
        );
    }

    #[test]
    fn merge_partner_picks_the_nearest_of_several_group_members() {
        let mut scene = GlassScene::new(vec![
            test_surface_at(1, vec2(0.0, 0.0), vec2(50.0, 50.0)),
            test_surface_at(2, vec2(40.0, 0.0), vec2(50.0, 50.0)),
            test_surface_at(3, vec2(500.0, 0.0), vec2(50.0, 50.0)),
        ]);
        scene.add_group("trio", GlassStyle::Regular, vec![1, 2, 3]).unwrap();
        // id 1 (index 0) is the bottom member of its nearest pair (id 2,
        // index 1), so it never merges regardless of distance.
        assert!(scene.merge_partner(&scene.surfaces[0]).is_none());
        let (partner, _) = scene.merge_partner(&scene.surfaces[1]).expect("id 1 is close");
        assert_eq!(partner.id, 1);
    }

    /// Mirrors `glass.frag`'s `tint_dark` for a gray backdrop darker than the level.
    fn shade_dark(backdrop: f32, t: f32) -> f32 {
        let level = dark_tint_level(t);
        let keep = (1.0 - t * 0.5).powi(2) * (1.0 - t);
        level + (backdrop - level) * keep
    }

    #[test]
    fn dark_tint_level_hits_apple_captures() {
        let backdrop = APPLE_DARK_REFERENCE_BACKDROP;
        let clear = shade_dark(backdrop, CLEAR_TINT_FACTOR) * 255.0;
        let mid = shade_dark(backdrop, (CLEAR_TINT_FACTOR + 1.0) * 0.5) * 255.0;
        let tinted = shade_dark(backdrop, 1.0) * 255.0;
        assert!((clear - 60.0).abs() < 0.01, "clear {clear}");
        assert!((mid - 53.0).abs() < 0.01, "mid {mid}");
        assert!((tinted - 46.0).abs() < 0.01, "tinted {tinted}");
    }

    #[test]
    fn dark_tint_level_stays_in_range_and_holds_below_clear_end() {
        for i in 0..=100 {
            let level = dark_tint_level(i as f32 / 100.0);
            assert!((0.0..=1.0).contains(&level));
        }
        assert_eq!(dark_tint_level(0.0), dark_tint_level(CLEAR_TINT_FACTOR));
        assert_eq!(dark_tint_level(2.0), dark_tint_level(1.0));
        assert!(dark_tint_level(CLEAR_TINT_FACTOR) > dark_tint_level(1.0));
    }

    #[test]
    fn toward_tinted_clamps_and_interpolates() {
        assert_eq!(toward_tinted(-0.5, CLEAR_TINT_FACTOR, 1.0), CLEAR_TINT_FACTOR);
        assert_eq!(toward_tinted(0.0, CLEAR_TINT_FACTOR, 1.0), CLEAR_TINT_FACTOR);
        assert_eq!(toward_tinted(0.5, 0.0, 1.0), 0.5);
        assert_eq!(toward_tinted(1.0, CLEAR_TINT_FACTOR, 1.0), 1.0);
        assert_eq!(toward_tinted(2.0, CLEAR_TINT_FACTOR, 1.0), 1.0);
    }

    #[test]
    fn preset_with_tint_scales_frost_depth_and_clear_end() {
        let (tinted_mat, tinted_opt, tinted_lit) =
            preset_with_tint(GlassStyle::Regular, false, 1.0, 2.0);
        let (clear_mat, clear_opt, clear_lit) =
            preset_with_tint(GlassStyle::Regular, false, 0.0, 2.0);

        assert_eq!(tinted_mat.frost_radius, 32.0);
        assert_eq!(tinted_mat.tint_opacity, 1.0);
        assert_eq!(tinted_opt.depth, 60.0);

        assert_eq!(clear_mat.frost_radius, 32.0 * CLEAR_FROST_FACTOR);
        assert_eq!(clear_mat.tint_opacity, CLEAR_TINT_FACTOR);
        assert_eq!(clear_opt.depth, tinted_opt.depth);
        assert_eq!(clear_opt.refraction_strength, tinted_opt.refraction_strength);
        assert_eq!(clear_opt.dispersion, tinted_opt.dispersion);
        assert_eq!(clear_lit.intensity, tinted_lit.intensity);
    }

    #[test]
    fn clear_presets_stay_light_unshadowed_and_round() {
        for preset_kind in [GlassPreset::ClearCapsule, GlassPreset::ClearCircle] {
            let surface = preset_kind.build_surface(
                1,
                vec2(100.0, 100.0),
                vec2(120.0, 44.0),
                true,
                1.0,
                1.0,
            );
            assert_eq!(surface.style, GlassStyle::Thin);
            assert!(!surface.material.dark_tint);
            assert_eq!(surface.lighting.shadow_strength, 0.0);
            assert_eq!(surface.geometry.smoothing(), 0.0);
            assert_eq!(surface.geometry.radius(), 22.0);
        }
    }

    #[test]
    fn goosic_presets_keep_smoothing_and_radii_consistent() {
        let card = GlassPreset::Card.build_surface(1, Vec2::ZERO, vec2(300.0, 200.0), true, 1.0, 1.0);
        assert_eq!(card.geometry.smoothing(), 0.6);
        assert_eq!(card.geometry.radius(), 14.0);
        assert_eq!(card.lighting.shadow_strength, 1.0);

        let stacked = GlassPreset::PlayerStacked.build_surface(2, Vec2::ZERO, vec2(300.0, 100.0), true, 1.0, 1.0);
        assert_eq!(stacked.geometry.smoothing(), 0.6);
        assert_eq!(stacked.geometry.radius(), 26.0);

        let pill = GlassPreset::PlayerPill.build_surface(3, Vec2::ZERO, vec2(400.0, 68.0), true, 1.0, 1.0);
        assert_eq!(pill.geometry.smoothing(), 0.0);
        assert_eq!(pill.geometry.radius(), 34.0);

        let sidebar = GlassPreset::Sidebar.build_surface(4, Vec2::ZERO, vec2(240.0, 800.0), true, 1.0, 1.0);
        assert_eq!(sidebar.geometry.radius(), 0.0);
        assert_eq!(sidebar.geometry.smoothing(), 0.0);
        assert_eq!(sidebar.lighting.shadow_strength, 0.0);
        assert_eq!(sidebar.style, GlassStyle::Navigation);
    }
}
