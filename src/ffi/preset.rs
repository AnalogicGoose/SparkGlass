//! C ABI helpers for SparkGlass presets and menu tokens.
//!
//! These functions delegate directly to [`crate::glass`] and [`crate::menu`]
//! without altering any optical constants or preset values.

use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};

use glam::vec2;

use super::error::SGResult;
use super::frame::SGGlassElement;
use crate::glass::{
    GlassGeometry, GlassInteraction, GlassPreset, GlassStyle, GlassSurface, preset_with_tint,
};
use crate::menu::{MenuMetrics, MenuShadow, MenuStyle};

/// Mirrors [`GlassPreset`] with a stable, explicit integer representation.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SGPreset {
    Sidebar = 0,
    SidebarOverlay = 1,
    SidePanel = 2,
    PlayerPill = 3,
    PlayerStacked = 4,
    SearchPill = 5,
    SegmentedPill = 6,
    Capsule = 7,
    Circle = 8,
    ClearCapsule = 9,
    ClearCircle = 10,
    Card = 11,
    Menu = 12,
}

impl SGPreset {
    fn from_i32(value: i32) -> Option<GlassPreset> {
        match value {
            0 => Some(GlassPreset::Sidebar),
            1 => Some(GlassPreset::SidebarOverlay),
            2 => Some(GlassPreset::SidePanel),
            3 => Some(GlassPreset::PlayerPill),
            4 => Some(GlassPreset::PlayerStacked),
            5 => Some(GlassPreset::SearchPill),
            6 => Some(GlassPreset::SegmentedPill),
            7 => Some(GlassPreset::Capsule),
            8 => Some(GlassPreset::Circle),
            9 => Some(GlassPreset::ClearCapsule),
            10 => Some(GlassPreset::ClearCircle),
            11 => Some(GlassPreset::Card),
            12 => Some(GlassPreset::Menu),
            _ => None,
        }
    }
}

/// Mirrors [`GlassStyle`] with a stable, explicit integer representation.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SGStyle {
    Thin = 0,
    Regular = 1,
    Prominent = 2,
    Control = 3,
    Navigation = 4,
}

impl SGStyle {
    fn from_i32(value: i32) -> Option<GlassStyle> {
        match value {
            0 => Some(GlassStyle::Thin),
            1 => Some(GlassStyle::Regular),
            2 => Some(GlassStyle::Prominent),
            3 => Some(GlassStyle::Control),
            4 => Some(GlassStyle::Navigation),
            _ => None,
        }
    }
}

fn surface_to_element(surface: &GlassSurface) -> SGGlassElement {
    let geometry = surface.geometry;
    SGGlassElement {
        id: surface.id,
        center_x: geometry.center().x,
        center_y: geometry.center().y,
        size_x: geometry.size().x,
        size_y: geometry.size().y,
        radius: geometry.radius(),
        smoothing: geometry.smoothing(),
        refraction_strength: surface.optics.refraction_strength,
        depth: surface.optics.depth,
        dispersion: surface.optics.dispersion,
        frost_radius: surface.material.frost_radius,
        light_intensity: surface.lighting.intensity,
        light_angle_degrees: surface.lighting.angle_degrees,
        light_splay: surface.lighting.splay,
        tint_opacity: surface.material.tint_opacity,
        dark_tint: u8::from(surface.material.dark_tint),
        shadow_strength: surface.lighting.shadow_strength,
    }
}

/// Builds an [`SGGlassElement`] from a [`GlassPreset`] using SparkGlass's
/// calibrated preset values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sg_preset_element(
    preset: i32,
    id: u64,
    center_x: f32,
    center_y: f32,
    size_x: f32,
    size_y: f32,
    dark_mode: u8,
    tint: f32,
    scale: f32,
    out_element: *mut SGGlassElement,
) -> SGResult {
    let Some(out) = (unsafe { out_element.as_mut() }) else {
        return SGResult::ErrorNullPointer;
    };
    let Some(preset) = SGPreset::from_i32(preset) else {
        return SGResult::ErrorInvalidArgument;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let surface = preset.build_surface(
            id,
            vec2(center_x, center_y),
            vec2(size_x, size_y),
            dark_mode != 0,
            tint,
            scale,
        );
        *out = surface_to_element(&surface);
    })) {
        Ok(()) => SGResult::Ok,
        Err(_) => SGResult::ErrorPanic,
    }
}

/// Builds an [`SGGlassElement`] from a [`GlassStyle`] via
/// [`preset_with_tint`] with caller-supplied `radius` and `smoothing`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sg_style_element(
    style: i32,
    id: u64,
    center_x: f32,
    center_y: f32,
    size_x: f32,
    size_y: f32,
    radius: f32,
    smoothing: f32,
    dark_mode: u8,
    tint: f32,
    scale: f32,
    out_element: *mut SGGlassElement,
) -> SGResult {
    let Some(out) = (unsafe { out_element.as_mut() }) else {
        return SGResult::ErrorNullPointer;
    };
    let Some(style) = SGStyle::from_i32(style) else {
        return SGResult::ErrorInvalidArgument;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let (material, optics, lighting) = preset_with_tint(style, dark_mode != 0, tint, scale);
        let surface = GlassSurface {
            id,
            geometry: GlassGeometry::RoundedRect {
                center: vec2(center_x, center_y),
                size: vec2(size_x, size_y),
                radius,
                smoothing,
            },
            material,
            optics,
            lighting,
            interaction: GlassInteraction::Idle,
            style,
        };
        *out = surface_to_element(&surface);
    })) {
        Ok(()) => SGResult::Ok,
        Err(_) => SGResult::ErrorPanic,
    }
}

/// Straight-alpha sRGB color (`0.0..=1.0`), mirroring `glam::Vec4` in [`crate::menu`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SGColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl From<glam::Vec4> for SGColor {
    fn from(v: glam::Vec4) -> Self {
        Self {
            r: v.x,
            g: v.y,
            b: v.z,
            a: v.w,
        }
    }
}

/// Mirrors [`MenuShadow`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SGMenuShadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: SGColor,
}

impl From<MenuShadow> for SGMenuShadow {
    fn from(s: MenuShadow) -> Self {
        Self {
            offset_x: s.offset_x,
            offset_y: s.offset_y,
            blur: s.blur,
            spread: s.spread,
            color: s.color.into(),
        }
    }
}

/// Mirrors [`MenuMetrics`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SGMenuMetrics {
    pub panel_radius: f32,
    pub panel_inset: f32,
    pub min_width: f32,
    pub row_padding_x: f32,
    pub row_padding_y: f32,
    pub row_min_height: f32,
    pub glyph_size: f32,
    pub glyph_gap: f32,
    pub highlight_radius: f32,
    pub separator_inset_x: f32,
    pub separator_inset_y: f32,
    pub separator_thickness: f32,
}

impl From<MenuMetrics> for SGMenuMetrics {
    fn from(m: MenuMetrics) -> Self {
        Self {
            panel_radius: m.panel_radius,
            panel_inset: m.panel_inset,
            min_width: m.min_width,
            row_padding_x: m.row_padding_x,
            row_padding_y: m.row_padding_y,
            row_min_height: m.row_min_height,
            glyph_size: m.glyph_size,
            glyph_gap: m.glyph_gap,
            highlight_radius: m.highlight_radius,
            separator_inset_x: m.separator_inset_x,
            separator_inset_y: m.separator_inset_y,
            separator_thickness: m.separator_thickness,
        }
    }
}

/// Mirrors [`MenuStyle`]. Caller must set `struct_size = sizeof(SGMenuStyle)`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SGMenuStyle {
    pub struct_size: usize,
    pub dark_mode: u8,
    pub text: SGColor,
    pub glyph_opacity: f32,
    pub disabled_opacity: f32,
    pub separator: SGColor,
    pub highlight_fill: SGColor,
    pub highlight_text: SGColor,
    pub highlight_radius: f32,
    pub shadows: [SGMenuShadow; 2],
    pub fallback_tint: SGColor,
    pub fallback_blur_radius: f32,
    pub metrics: SGMenuMetrics,
}

/// Fills an [`SGMenuStyle`] with SparkGlass's menu tokens for dark or light
/// appearance. Caller must set `out_style->struct_size = sizeof(SGMenuStyle)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sg_menu_style(dark_mode: u8, out_style: *mut SGMenuStyle) -> SGResult {
    let Some(out) = (unsafe { out_style.as_mut() }) else {
        return SGResult::ErrorNullPointer;
    };
    if out.struct_size != size_of::<SGMenuStyle>() {
        return SGResult::ErrorInvalidStructSize;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        let style = MenuStyle::new(dark_mode != 0);
        *out = SGMenuStyle {
            struct_size: size_of::<SGMenuStyle>(),
            dark_mode: u8::from(style.dark_mode),
            text: style.text.into(),
            glyph_opacity: style.glyph_opacity,
            disabled_opacity: style.disabled_opacity,
            separator: style.separator.into(),
            highlight_fill: style.highlight.fill.into(),
            highlight_text: style.highlight.text.into(),
            highlight_radius: style.highlight.radius,
            shadows: [style.shadows[0].into(), style.shadows[1].into()],
            fallback_tint: style.fallback_tint.into(),
            fallback_blur_radius: style.fallback_blur_radius,
            metrics: style.metrics.into(),
        };
    })) {
        Ok(()) => SGResult::Ok,
        Err(_) => SGResult::ErrorPanic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zeroed_element() -> SGGlassElement {
        SGGlassElement {
            id: 0,
            center_x: 0.0,
            center_y: 0.0,
            size_x: 0.0,
            size_y: 0.0,
            radius: 0.0,
            smoothing: 0.0,
            refraction_strength: 0.0,
            depth: 0.0,
            dispersion: 0.0,
            frost_radius: 0.0,
            light_intensity: 0.0,
            light_angle_degrees: 0.0,
            light_splay: 0.0,
            tint_opacity: 0.0,
            dark_tint: 0,
            shadow_strength: 0.0,
        }
    }

    fn zeroed_menu_style(struct_size: usize) -> SGMenuStyle {
        let zero_color = SGColor {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        let zero_shadow = SGMenuShadow {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 0.0,
            spread: 0.0,
            color: zero_color,
        };
        SGMenuStyle {
            struct_size,
            dark_mode: 0,
            text: zero_color,
            glyph_opacity: 0.0,
            disabled_opacity: 0.0,
            separator: zero_color,
            highlight_fill: zero_color,
            highlight_text: zero_color,
            highlight_radius: 0.0,
            shadows: [zero_shadow, zero_shadow],
            fallback_tint: zero_color,
            fallback_blur_radius: 0.0,
            metrics: SGMenuMetrics {
                panel_radius: 0.0,
                panel_inset: 0.0,
                min_width: 0.0,
                row_padding_x: 0.0,
                row_padding_y: 0.0,
                row_min_height: 0.0,
                glyph_size: 0.0,
                glyph_gap: 0.0,
                highlight_radius: 0.0,
                separator_inset_x: 0.0,
                separator_inset_y: 0.0,
                separator_thickness: 0.0,
            },
        }
    }

    #[test]
    fn preset_element_matches_rust_presets_for_all_13_archetypes() {
        for (idx, preset) in GlassPreset::ALL.iter().enumerate() {
            for dark in [false, true] {
                let mut el = zeroed_element();
                let res = unsafe {
                    sg_preset_element(
                        idx as i32,
                        42 + idx as u64,
                        320.0,
                        240.0,
                        460.0,
                        260.0,
                        u8::from(dark),
                        0.75,
                        1.5,
                        &mut el,
                    )
                };
                assert_eq!(res, SGResult::Ok);
                let expected = preset.build_surface(
                    42 + idx as u64,
                    vec2(320.0, 240.0),
                    vec2(460.0, 260.0),
                    dark,
                    0.75,
                    1.5,
                );
                assert_eq!(el.id, expected.id);
                assert_eq!(el.center_x, expected.geometry.center().x);
                assert_eq!(el.center_y, expected.geometry.center().y);
                assert_eq!(el.size_x, expected.geometry.size().x);
                assert_eq!(el.size_y, expected.geometry.size().y);
                assert_eq!(el.radius, expected.geometry.radius());
                assert_eq!(el.smoothing, expected.geometry.smoothing());
                assert_eq!(el.refraction_strength, expected.optics.refraction_strength);
                assert_eq!(el.depth, expected.optics.depth);
                assert_eq!(el.dispersion, expected.optics.dispersion);
                assert_eq!(el.frost_radius, expected.material.frost_radius);
                assert_eq!(el.light_intensity, expected.lighting.intensity);
                assert_eq!(el.light_angle_degrees, expected.lighting.angle_degrees);
                assert_eq!(el.light_splay, expected.lighting.splay);
                assert_eq!(el.tint_opacity, expected.material.tint_opacity);
                assert_eq!(el.dark_tint, u8::from(expected.material.dark_tint));
                assert_eq!(el.shadow_strength, expected.lighting.shadow_strength);
            }
        }
    }

    #[test]
    fn style_element_matches_preset_with_tint_for_all_5_styles() {
        let styles = [
            GlassStyle::Thin,
            GlassStyle::Regular,
            GlassStyle::Prominent,
            GlassStyle::Control,
            GlassStyle::Navigation,
        ];
        for (idx, style) in styles.iter().enumerate() {
            let mut el = zeroed_element();
            let res = unsafe {
                sg_style_element(
                    idx as i32,
                    100 + idx as u64,
                    640.0,
                    320.0,
                    640.0,
                    498.0,
                    34.0,
                    0.6,
                    1,
                    0.5,
                    1.0,
                    &mut el,
                )
            };
            assert_eq!(res, SGResult::Ok);
            let (mat, opt, lit) = preset_with_tint(*style, true, 0.5, 1.0);
            assert_eq!(el.radius, 34.0);
            assert_eq!(el.smoothing, 0.6);
            assert_eq!(el.frost_radius, mat.frost_radius);
            assert_eq!(el.tint_opacity, mat.tint_opacity);
            assert_eq!(el.dark_tint, u8::from(mat.dark_tint));
            assert_eq!(el.refraction_strength, opt.refraction_strength);
            assert_eq!(el.depth, opt.depth);
            assert_eq!(el.dispersion, opt.dispersion);
            assert_eq!(el.light_intensity, lit.intensity);
            assert_eq!(el.light_angle_degrees, lit.angle_degrees);
            assert_eq!(el.light_splay, lit.splay);
            assert_eq!(el.shadow_strength, lit.shadow_strength);
        }
    }

    #[test]
    fn preset_and_style_reject_null_and_invalid_arguments() {
        assert_eq!(
            unsafe { sg_preset_element(0, 1, 0.0, 0.0, 10.0, 10.0, 0, 1.0, 1.0, std::ptr::null_mut()) },
            SGResult::ErrorNullPointer
        );
        assert_eq!(
            unsafe { sg_style_element(0, 1, 0.0, 0.0, 10.0, 10.0, 4.0, 0.0, 0, 1.0, 1.0, std::ptr::null_mut()) },
            SGResult::ErrorNullPointer
        );
        let mut el = zeroed_element();
        assert_eq!(
            unsafe { sg_preset_element(99, 1, 0.0, 0.0, 10.0, 10.0, 0, 1.0, 1.0, &mut el) },
            SGResult::ErrorInvalidArgument
        );
        assert_eq!(
            unsafe { sg_style_element(-1, 1, 0.0, 0.0, 10.0, 10.0, 4.0, 0.0, 0, 1.0, 1.0, &mut el) },
            SGResult::ErrorInvalidArgument
        );
    }

    #[test]
    fn menu_style_matches_rust_tokens_and_enforces_guards() {
        assert_eq!(unsafe { sg_menu_style(1, std::ptr::null_mut()) }, SGResult::ErrorNullPointer);

        let mut bad = zeroed_menu_style(size_of::<SGMenuStyle>() + 8);
        assert_eq!(unsafe { sg_menu_style(1, &mut bad) }, SGResult::ErrorInvalidStructSize);

        for dark in [false, true] {
            let mut out = zeroed_menu_style(size_of::<SGMenuStyle>());
            assert_eq!(unsafe { sg_menu_style(u8::from(dark), &mut out) }, SGResult::Ok);
            let expected = MenuStyle::new(dark);
            assert_eq!(out.dark_mode, u8::from(expected.dark_mode));
            assert_eq!(out.text, expected.text.into());
            assert_eq!(out.glyph_opacity, expected.glyph_opacity);
            assert_eq!(out.disabled_opacity, expected.disabled_opacity);
            assert_eq!(out.separator, expected.separator.into());
            assert_eq!(out.highlight_fill, expected.highlight.fill.into());
            assert_eq!(out.highlight_text, expected.highlight.text.into());
            assert_eq!(out.highlight_radius, expected.highlight.radius);
            assert_eq!(out.shadows[0], expected.shadows[0].into());
            assert_eq!(out.shadows[1], expected.shadows[1].into());
            assert_eq!(out.fallback_tint, expected.fallback_tint.into());
            assert_eq!(out.fallback_blur_radius, expected.fallback_blur_radius);
            assert_eq!(out.metrics, expected.metrics.into());
        }
    }
}
