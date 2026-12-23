//! Glass menus: the tokens a host needs to draw a macOS-style menu on SparkGlass.
//!
//! SparkGlass draws the menu's material ([`GlassPreset::Menu`]); everything that
//! sits on that material — the rows, their glyphs, the separators between
//! groups, the blue selection highlight under the hovered row and the soft drop
//! shadow around the pop-up surface — is described here as plain numbers and
//! straight-alpha sRGB colours (`Vec4` = r, g, b, a in `0.0..=1.0`). Nothing in
//! this module knows about a toolkit: a GTK host turns it into CSS (see
//! [`css_rgba`]), a GPUI, Direct2D, or C++ host into its own brushes and margins.
//!
//! The values are the ones GoosicReborn's Linux shell shipped for its glass
//! menus (GoosicReborn PR 370), matched by eye against macOS's own menus. They
//! are not re-tuned here; change them only after a human has compared them
//! side by side, as `AGENTS.md` asks for any visual value.
//!
//! All lengths are logical pixels; multiply by the display scale, or use
//! [`MenuMetrics::scaled`], for device pixels.

use glam::{Vec2, Vec4, vec4};

use crate::glass::{GlassPreset, GlassSurface};

/// An sRGB colour from 8-bit channels and a straight alpha.
fn rgb8(r: u8, g: u8, b: u8, a: f32) -> Vec4 {
    vec4(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

/// Sizes and spacing of a glass menu and its rows, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuMetrics {
    /// Corner radius of the menu panel (the same value [`GlassPreset::Menu`] uses).
    pub panel_radius: f32,
    /// Space between the panel's edge and its rows, on every side.
    pub panel_inset: f32,
    /// Narrowest the panel gets, so short menus don't look clipped.
    pub min_width: f32,
    /// Horizontal padding inside a row, around its glyph and title.
    pub row_padding_x: f32,
    /// Vertical padding inside a row.
    pub row_padding_y: f32,
    /// Smallest height of a row's content (glyph or title line).
    pub row_min_height: f32,
    /// Side of a row's glyph. A row without a glyph keeps the slot empty, so every
    /// title in a menu lines up.
    pub glyph_size: f32,
    /// Space between a row's glyph slot and its title.
    pub glyph_gap: f32,
    /// Corner radius of the selection highlight behind a row.
    pub highlight_radius: f32,
    /// Horizontal inset of a separator from the panel's inner edge.
    pub separator_inset_x: f32,
    /// Space above and below a separator.
    pub separator_inset_y: f32,
    /// Thickness of a separator line.
    pub separator_thickness: f32,
}

impl MenuMetrics {
    /// The metrics GoosicReborn's glass menus use.
    pub const DEFAULT: MenuMetrics = MenuMetrics {
        panel_radius: 12.0,
        panel_inset: 5.0,
        min_width: 200.0,
        row_padding_x: 10.0,
        row_padding_y: 5.0,
        row_min_height: 22.0,
        glyph_size: 16.0,
        glyph_gap: 10.0,
        highlight_radius: 7.0,
        separator_inset_x: 10.0,
        separator_inset_y: 4.0,
        separator_thickness: 1.0,
    };

    /// Height of one row, padding included.
    pub fn row_height(&self) -> f32 {
        self.row_min_height.max(self.glyph_size) + 2.0 * self.row_padding_y
    }

    /// Height a separator takes, its spacing included.
    pub fn separator_height(&self) -> f32 {
        self.separator_thickness + 2.0 * self.separator_inset_y
    }

    /// Every length multiplied by `scale` (`>= 1.0`), for device pixels.
    pub fn scaled(&self, scale: f32) -> MenuMetrics {
        let s = scale.max(1.0);
        MenuMetrics {
            panel_radius: self.panel_radius * s,
            panel_inset: self.panel_inset * s,
            min_width: self.min_width * s,
            row_padding_x: self.row_padding_x * s,
            row_padding_y: self.row_padding_y * s,
            row_min_height: self.row_min_height * s,
            glyph_size: self.glyph_size * s,
            glyph_gap: self.glyph_gap * s,
            highlight_radius: self.highlight_radius * s,
            separator_inset_x: self.separator_inset_x * s,
            separator_inset_y: self.separator_inset_y * s,
            separator_thickness: self.separator_thickness * s,
        }
    }
}

impl Default for MenuMetrics {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The highlight behind the hovered or keyboard-selected row: the system accent
/// blue, with the row's title and glyph turned white on it, as macOS draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectionHighlight {
    /// Fill of the highlight.
    pub fill: Vec4,
    /// Colour of the row's title and glyph while highlighted.
    pub text: Vec4,
    /// Corner radius of the highlight, in logical pixels.
    pub radius: f32,
}

impl SelectionHighlight {
    /// The highlight for dark (`true`) or light (`false`) appearance.
    pub fn new(dark_mode: bool) -> Self {
        SelectionHighlight {
            // macOS systemBlue: #0A84FF in dark appearance, #007AFF in light.
            fill: if dark_mode {
                rgb8(0x0a, 0x84, 0xff, 1.0)
            } else {
                rgb8(0x00, 0x7a, 0xff, 1.0)
            },
            text: vec4(1.0, 1.0, 1.0, 1.0),
            radius: MenuMetrics::DEFAULT.highlight_radius,
        }
    }
}

/// One drop shadow around the menu's pop-up surface, as CSS's `box-shadow`
/// describes one: offset, blur radius, spread and colour, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuShadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Vec4,
}

/// Everything a host needs to draw a glass menu in one appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuStyle {
    /// Whether these are the dark-appearance tokens.
    pub dark_mode: bool,
    /// Colour of row titles and glyphs.
    pub text: Vec4,
    /// Opacity of a row's glyph relative to its title, so glyphs read a little quieter.
    pub glyph_opacity: f32,
    /// Opacity of a disabled row.
    pub disabled_opacity: f32,
    /// Colour of the separator lines between groups of rows.
    pub separator: Vec4,
    /// The hovered or selected row's highlight.
    pub highlight: SelectionHighlight,
    /// The pop-up surface's drop shadows, outermost first: a soft floating shadow
    /// and a hairline ring that keeps the edge readable on a busy backdrop. A host
    /// sizes its pop-up surface to fit them.
    pub shadows: [MenuShadow; 2],
    /// A flat fill to draw instead of the glass when the host can't run
    /// SparkGlass's renderer (no GPU, reduced transparency). Pair it with a
    /// backdrop blur of [`MenuStyle::fallback_blur_radius`] where the host has one.
    pub fallback_tint: Vec4,
    /// Backdrop blur radius for the fallback fill, in logical pixels.
    pub fallback_blur_radius: f32,
    /// Sizes and spacing.
    pub metrics: MenuMetrics,
}

impl MenuStyle {
    /// The tokens for dark (`true`) or light (`false`) appearance.
    pub fn new(dark_mode: bool) -> Self {
        let black = |a| vec4(0.0, 0.0, 0.0, a);
        let (text, separator, shadows, fallback_tint) = if dark_mode {
            (
                rgb8(0xf6, 0xf6, 0xf9, 1.0),
                vec4(1.0, 1.0, 1.0, 0.10),
                [
                    MenuShadow {
                        offset_x: 0.0,
                        offset_y: 10.0,
                        blur: 32.0,
                        spread: 0.0,
                        color: black(0.38),
                    },
                    MenuShadow {
                        offset_x: 0.0,
                        offset_y: 0.0,
                        blur: 0.0,
                        spread: 1.0,
                        color: black(0.10),
                    },
                ],
                vec4(0.157, 0.157, 0.165, 0.74),
            )
        } else {
            (
                rgb8(0x1d, 0x1d, 0x24, 1.0),
                black(0.10),
                [
                    MenuShadow {
                        offset_x: 0.0,
                        offset_y: 8.0,
                        blur: 28.0,
                        spread: 0.0,
                        color: black(0.18),
                    },
                    MenuShadow {
                        offset_x: 0.0,
                        offset_y: 0.0,
                        blur: 0.0,
                        spread: 1.0,
                        color: black(0.06),
                    },
                ],
                vec4(0.976, 0.976, 0.984, 0.80),
            )
        };
        MenuStyle {
            dark_mode,
            text,
            glyph_opacity: 0.85,
            disabled_opacity: 0.45,
            separator,
            highlight: SelectionHighlight::new(dark_mode),
            shadows,
            fallback_tint,
            fallback_blur_radius: 24.0,
            metrics: MenuMetrics::DEFAULT,
        }
    }

    /// The menu panel's glass, in device pixels: [`GlassPreset::Menu`] with this
    /// style's appearance, Goosic's Clear-to-Tinted `tint` (`0.0..=1.0`) and the
    /// display `scale`.
    pub fn surface(
        &self,
        id: u64,
        center: Vec2,
        size: Vec2,
        tint: f32,
        scale: f32,
    ) -> GlassSurface {
        GlassPreset::Menu.build_surface(id, center, size, self.dark_mode, tint, scale)
    }
}

/// A colour as CSS `rgba()` with 8-bit channels, e.g. `rgba(10, 132, 255, 1)`,
/// which GTK's CSS and the web both read.
pub fn css_rgba(color: Vec4) -> String {
    let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let alpha = (color.w.clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
    format!(
        "rgba({}, {}, {}, {})",
        channel(color.x),
        channel(color.y),
        channel(color.z),
        alpha
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    #[test]
    fn menu_tokens_differ_by_appearance_and_keep_white_text_on_the_highlight() {
        let dark = MenuStyle::new(true);
        let light = MenuStyle::new(false);
        assert_ne!(dark.text, light.text);
        assert_ne!(dark.highlight.fill, light.highlight.fill);
        assert_eq!(dark.highlight.text, Vec4::ONE);
        assert_eq!(light.highlight.text, Vec4::ONE);
        assert_eq!(css_rgba(dark.highlight.fill), "rgba(10, 132, 255, 1)");
        assert_eq!(css_rgba(light.highlight.fill), "rgba(0, 122, 255, 1)");
        assert_eq!(css_rgba(dark.text), "rgba(246, 246, 249, 1)");
        assert_eq!(css_rgba(light.separator), "rgba(0, 0, 0, 0.1)");
    }

    #[test]
    fn menu_metrics_scale_and_measure_rows() {
        let metrics = MenuMetrics::DEFAULT;
        assert_eq!(metrics.row_height(), 32.0);
        assert_eq!(metrics.separator_height(), 9.0);
        let doubled = metrics.scaled(2.0);
        assert_eq!(doubled.panel_radius, 24.0);
        assert_eq!(doubled.row_height(), 64.0);
        assert_eq!(
            metrics.scaled(0.5),
            metrics,
            "scale is clamped to 1 like the presets"
        );
    }

    #[test]
    fn menu_surface_is_the_menu_preset() {
        let style = MenuStyle::new(true);
        let surface = style.surface(7, vec2(110.0, 90.0), vec2(220.0, 180.0), 1.0, 1.0);
        let preset = GlassPreset::Menu.build_surface(
            7,
            vec2(110.0, 90.0),
            vec2(220.0, 180.0),
            true,
            1.0,
            1.0,
        );
        assert_eq!(surface.id, preset.id);
        assert_eq!(surface.geometry.center(), preset.geometry.center());
        assert_eq!(surface.geometry.size(), preset.geometry.size());
        assert_eq!(surface.geometry.smoothing(), preset.geometry.smoothing());
        assert_eq!(surface.material.frost_radius, preset.material.frost_radius);
        assert_eq!(surface.material.tint_opacity, preset.material.tint_opacity);
        assert_eq!(surface.material.dark_tint, preset.material.dark_tint);
        assert_eq!(surface.style, preset.style);
        assert_eq!(surface.geometry.radius(), style.metrics.panel_radius);
        assert_eq!(surface.lighting.shadow_strength, 0.0);
    }
}
