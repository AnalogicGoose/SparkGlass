//! What becomes of the colours beneath the glass in each of the Mac's own settings: light or dark,
//! the Liquid Glass slider, increased contrast.

use crate::GlassMaterial;

/// `c0 + c1 l + c2 l² + chroma (c3 + c4 l)` in P3-encoded values, with `l` the Rec. 709 luma of a
/// colour and `chroma` how far each of its channels is from that (`layer_tint_p3` in `glass.frag`).
pub type Curve = [f32; 5];

/// The settings of the system that change how glass looks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub dark: bool,
    /// The Liquid Glass slider, from clear (0) to tinted (1).
    pub slider: f32,
    /// Whether the system asks for more contrast.
    pub contrast: bool,
    /// Whether the window is not the active one. macOS takes the light, the shadow and the detail
    /// off its glass then, all at once.
    pub inactive: bool,
}

/// The tone of a glass surface. A control (up to 64 points across at its narrowest) has one curve
/// and a panel another; in between, the shader blends the two.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub control: Curve,
    pub panel: Curve,
    /// The narrow side, in points, from which a surface is all panel.
    pub panel_side: f32,
}

/// Apple's own tones, fitted on 2026-12-28 to `NSGlassEffectView` on macOS 27.3.1 in a focused
/// window, over 23 flat colours in each setting. The fits are within a level of 255 for a control
/// and within three for a panel. For each position of the slider (0, 0.25, 0.5, 0.75 and 1), a
/// control's tone and a large panel's.
type Stops = [(Curve, Curve); 5];
const DARK_STOPS: Stops = [
    (
        [0.1246, 0.9982, -0.3985, 1.3102, -0.4255],
        [0.1133, 0.9839, -0.5204, 1.2877, -0.5507],
    ),
    (
        [0.1246, 0.9982, -0.3985, 1.3102, -0.4255],
        [0.1148, 0.9789, -0.5659, 1.2988, -0.6349],
    ),
    (
        [0.1246, 0.9982, -0.3985, 1.3102, -0.4255],
        [0.1150, 0.9762, -0.6118, 1.3006, -0.6924],
    ),
    (
        [0.1102, 0.7448, -0.2960, 0.9823, -0.3159],
        [0.1097, 0.6986, -0.4190, 1.0233, -0.5408],
    ),
    (
        [0.1249, 0.5019, -0.2033, 0.6521, -0.2080],
        [0.1246, 0.4772, -0.2646, 0.8033, -0.4362],
    ),
];
const LIGHT_STOPS: Stops = [
    (
        [0.3999, 0.6275, -0.0366, 1.2035, -0.0584],
        [0.4033, 0.7089, -0.0928, 1.2036, -0.0505],
    ),
    (
        [0.4594, 0.5660, -0.0341, 1.0780, -0.0437],
        [0.4661, 0.6497, -0.1032, 1.0711, 0.0211],
    ),
    (
        [0.5185, 0.5078, -0.0348, 0.9594, -0.0429],
        [0.5298, 0.5869, -0.1109, 0.9355, 0.1061],
    ),
    (
        [0.6081, 0.4114, -0.0262, 0.7814, -0.0365],
        [0.6266, 0.4789, -0.1068, 0.7770, 0.1734],
    ),
    (
        [0.6984, 0.3173, -0.0207, 0.5997, -0.0246],
        [0.7227, 0.3464, -0.0692, 0.6482, 0.2178],
    ),
];
/// With increased contrast the slider no longer matters in dark, and in light only its tinted half
/// does, from the first of these to the second.
const DARK_CONTRAST: (Curve, Curve) = (
    [0.1077, 0.1199, -0.0474, 0.4828, -0.1542],
    [0.1191, 0.2176, -0.0404, 0.7421, -0.2258],
);
const LIGHT_CONTRAST: [(Curve, Curve); 2] = [
    (
        [0.7243, 0.2898, -0.0159, 0.4390, -0.0186],
        [0.7475, 0.3192, -0.0668, 0.5087, 0.2858],
    ),
    (
        [0.7491, 0.2641, -0.0155, 0.3982, -0.0148],
        [0.7717, 0.2884, -0.0613, 0.5007, 0.2767],
    ),
];
/// Clear glass is the same in light and dark, wherever the slider is.
const CLEAR: Curve = [0.1252, 0.9543, 0.0009, 1.0606, -0.0009];
const CLEAR_CONTRAST: Curve = [0.0651, 0.3254, -0.0013, 0.5212, -0.0002];

/// The same in a window that is not the active one, fitted likewise. In light, and for clear glass,
/// every size has the same tone.
const DARK_INACTIVE: Stops = [
    (
        [0.0803, 1.0443, -0.4185, 1.3295, -0.4468],
        [0.0800, 1.0466, -0.5778, 1.3348, -0.6294],
    ),
    (
        [0.0803, 1.0443, -0.4185, 1.3295, -0.4468],
        [0.0792, 1.0470, -0.6291, 1.3430, -0.7028],
    ),
    (
        [0.0803, 1.0443, -0.4185, 1.3295, -0.4468],
        [0.0794, 1.0457, -0.6795, 1.3551, -0.7787],
    ),
    (
        [0.0751, 0.7835, -0.3134, 0.9880, -0.3176],
        [0.0747, 0.7880, -0.5134, 1.0047, -0.5650],
    ),
    (
        [0.1013, 0.5269, -0.2124, 0.6589, -0.2205],
        [0.1016, 0.5229, -0.3390, 0.6685, -0.3891],
    ),
];
const LIGHT_INACTIVE: [Curve; 5] = [
    [0.4007, 0.5568, 0.0028, 1.2241, -0.0520],
    [0.4589, 0.5087, -0.0023, 1.0881, -0.0049],
    [0.5211, 0.4441, 0.0022, 0.9631, -0.0002],
    [0.6104, 0.3632, 0.0002, 0.7866, -0.0068],
    [0.7017, 0.2717, 0.0071, 0.5968, 0.0046],
];
const DARK_CONTRAST_INACTIVE: (Curve, Curve) = (
    [0.1079, 0.1197, -0.0472, 0.4866, -0.1599],
    [0.1080, 0.1198, -0.0790, 0.4875, -0.2667],
);
const LIGHT_CONTRAST_INACTIVE: [Curve; 2] = [
    [0.7257, 0.2501, 0.0022, 0.4408, 0.],
    [0.7497, 0.2296, 0.0007, 0.4006, -0.0003],
];
/// In dark and in light. Increased contrast does not change it.
const CLEAR_INACTIVE: [Curve; 2] = [
    [0.0979, 0.7097, 0.0040, 0.9533, -0.0100],
    [0.2787, 0.6807, -0.0038, 0.9020, -0.0024],
];

fn between<const N: usize>(from: [f32; N], to: [f32; N], part: f32) -> [f32; N] {
    std::array::from_fn(|at| from[at] + (to[at] - from[at]) * part)
}

/// The value at `slider` of what is given at 0, 0.25, 0.5, 0.75 and 1.
fn along<const N: usize>(stops: [[f32; N]; 5], slider: f32) -> [f32; N] {
    let at = slider.clamp(0., 1.) * 4.;
    let first = (at as usize).min(3);
    between(stops[first], stops[first + 1], at - first as f32)
}

impl Tone {
    pub fn regular(look: &Look) -> Self {
        let same = |[middle, tinted]: [Curve; 2]| [(middle, middle), (tinted, tinted)];
        let (control, panel) = match (look.contrast, look.dark) {
            (true, true) if look.inactive => DARK_CONTRAST_INACTIVE,
            (true, true) => DARK_CONTRAST,
            (true, false) => {
                let [middle, tinted] = if look.inactive {
                    same(LIGHT_CONTRAST_INACTIVE)
                } else {
                    LIGHT_CONTRAST
                };
                let part = (look.slider * 2. - 1.).clamp(0., 1.);
                (
                    between(middle.0, tinted.0, part),
                    between(middle.1, tinted.1, part),
                )
            }
            (false, dark) => {
                let stops = match (dark, look.inactive) {
                    (true, false) => DARK_STOPS,
                    (false, false) => LIGHT_STOPS,
                    (true, true) => DARK_INACTIVE,
                    (false, true) => LIGHT_INACTIVE.map(|curve| (curve, curve)),
                };
                (
                    along(stops.map(|stop| stop.0), look.slider),
                    along(stops.map(|stop| stop.1), look.slider),
                )
            }
        };
        // A dark panel holds back a bright page, and a small one already does.
        let panel_side = if look.dark && (look.inactive || !look.contrast) {
            104.
        } else {
            160.
        };
        Self {
            control,
            panel,
            panel_side,
        }
    }

    pub fn clear(look: &Look) -> Self {
        let curve = match (look.inactive, look.contrast) {
            (true, _) => CLEAR_INACTIVE[if look.dark { 0 } else { 1 }],
            (false, true) => CLEAR_CONTRAST,
            (false, false) => CLEAR,
        };
        Self {
            control: curve,
            panel: curve,
            panel_side: 160.,
        }
    }

    /// `other` in the place of this one by `part`.
    pub fn toward(self, other: Self, part: f32) -> Self {
        let [panel_side] = between([self.panel_side], [other.panel_side], part);
        Self {
            control: between(self.control, other.control, part),
            panel: between(self.panel, other.panel, part),
            panel_side,
        }
    }

    /// `u_control_tone`, `u_panel_tone` and `u_tone_ends` in `glass.frag`.
    pub fn uniforms(&self) -> [[f32; 4]; 3] {
        let ([a, b, c, d, control], [e, f, g, h, panel]) = (self.control, self.panel);
        [
            [a, b, c, d],
            [e, f, g, h],
            [control, panel, self.panel_side, 0.],
        ]
    }
}

/// How sharp what lies beneath a surface stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sharpness {
    /// The share of the backdrop that shows through the frost with its detail.
    pub detail: f32,
    /// How wide the frost is, against that of [`preset`](crate::preset).
    pub frost: f32,
    /// How softly that detail shows, as the sigma of a Gaussian in points. At 0 `glass.frag`
    /// softens it by itself, as little as Apple does on a control.
    pub softness: f32,
}

/// The frost of a control (60 points across) hardly changes along the slider, and a panel's widens.
/// The clear half frosts a small panel (104 points) less than a large one (160).
const CONTROL_FROST: f32 = 1.1;
const SMALL_PANEL_FROST: [[f32; 1]; 5] = [[0.4], [0.62], [0.85], [1.1], [1.3]];
const PANEL_FROST: [[f32; 1]; 5] = [[0.75], [0.85], [0.95], [1.12], [1.3]];
/// How softly a small panel (100 points) and a large one (220) show their detail, in points.
const SMALL_PANEL_SOFTNESS: f32 = 2.1;
pub(crate) const PANEL_SOFTNESS: f32 = 6.2;
const CLEAR_DETAIL: [[f32; 1]; 5] = [[1.], [0.72], [0.44], [0.28], [0.]];
/// From the frost of clear glass to that of regular glass, which it has at the tinted end.
const CLEAR_FROST: [[f32; 1]; 5] = [[0.85], [0.85], [0.85], [5.], [7.4]];

/// An inactive window softens the detail beneath its glass by this much more, in points, and
/// frosts every size of regular glass alike.
const INACTIVE_SOFTNESS: f32 = 4.3;
const INACTIVE_FROST: f32 = 1.1;
/// Its clear glass shows no detail, only a frost that is narrower in the clear half.
const CLEAR_FROST_INACTIVE: [[f32; 1]; 5] = [[4.4], [4.4], [4.4], [5.8], [7.4]];

impl Sharpness {
    /// For a surface `side` points across at its narrowest.
    pub fn regular(look: &Look, side: f32) -> Self {
        let small = along(SMALL_PANEL_FROST, look.slider);
        let [frost] = if side < 104. {
            between([CONTROL_FROST], small, ((side - 60.) / 44.).max(0.))
        } else {
            let large = along(PANEL_FROST, look.slider);
            between(small, large, ((side - 104.) / 56.).min(1.))
        };
        // Up to 68 points detail is sharp (`SOFT_SIDE` in `glass.frag`).
        let [softness] = if side > 68. {
            let part = ((side - 100.) / 120.).clamp(0., 1.);
            between([SMALL_PANEL_SOFTNESS], [PANEL_SOFTNESS], part)
        } else {
            [0.]
        };
        // It fades evenly along the slider, and a panel shows a little less of it than a control.
        let [most] = between([1.], [0.93], ((side - 44.) / 22.).clamp(0., 1.));
        let detail = most * (1. - look.slider.clamp(0., 1.));
        if look.inactive {
            return Self {
                detail,
                frost: INACTIVE_FROST,
                softness: softness.hypot(INACTIVE_SOFTNESS),
            };
        }
        Self {
            detail,
            frost,
            softness,
        }
    }

    pub fn clear(look: &Look) -> Self {
        if look.inactive {
            let [frost] = along(CLEAR_FROST_INACTIVE, look.slider);
            return Self {
                detail: 0.,
                frost,
                softness: 0.,
            };
        }
        let [detail] = along(CLEAR_DETAIL, look.slider);
        let [frost] = along(CLEAR_FROST, look.slider);
        Self {
            detail,
            frost,
            softness: 0.,
        }
    }
}

impl GlassMaterial {
    /// The tone of a preset, and the share of detail it lets through: clear glass at a tint of
    /// 0.15, regular glass at 1, both with the slider in its middle. [`Glass`](crate::Glass)
    /// follows the slider and the contrast instead.
    pub fn tone(&self) -> (Tone, f32) {
        let look = Look {
            dark: self.dark_tint,
            slider: 0.5,
            ..Default::default()
        };
        // As `regular_amount` in `glass.frag`.
        let part = ((self.tint_opacity - 0.15) / 0.85).clamp(0., 1.);
        let (clear, regular) = (Sharpness::clear(&look), Sharpness::regular(&look, 0.));
        let [detail] = between([clear.detail], [regular.detail], part);
        (
            Tone::clear(&look).toward(Tone::regular(&look), part),
            detail,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Glass;

    fn look(dark: bool, slider: f32, contrast: bool) -> Look {
        Look {
            dark,
            slider,
            contrast,
            inactive: false,
        }
    }

    /// What `glass.frag` makes of a grey beneath a surface `side` points across, out of 255.
    fn grey(tone: &Tone, side: f32, behind: f32) -> f32 {
        let part = ((side - 64.) / (tone.panel_side - 64.)).clamp(0., 1.);
        let [a, b, c, ..] = between(tone.control, tone.panel, part);
        let l = behind / 255.;
        (a + b * l + c * l * l).min(1.) * 255.
    }

    #[test]
    fn the_slider_and_contrast_give_the_tones_macos_draws() {
        // What macOS 27.3.1 shows over black, mid grey and white, for a control 44 points across
        // and a card of 220: (dark, slider, contrast), control, card.
        for (settings, control, card) in [
            ((true, 0., false), [32., 134., 185.], [32., 122., 146.]),
            ((true, 0.5, false), [32., 134., 185.], [32., 116., 122.]),
            ((true, 1., false), [32., 83., 108.], [32., 76., 86.]),
            ((true, 0.5, true), [28., 40., 46.], [30., 56., 75.]),
            ((false, 0., false), [102., 180., 253.], [104., 188., 254.]),
            ((false, 0.5, false), [132., 195., 253.], [136., 203., 254.]),
            ((false, 1., false), [178., 217., 254.], [185., 224., 255.]),
            ((false, 0.5, true), [185., 221., 255.], [191., 227., 255.]),
            ((false, 1., true), [191., 224., 255.], [197., 230., 255.]),
        ] {
            let (dark, slider, contrast) = settings;
            let tone = Tone::regular(&look(dark, slider, contrast));
            for (side, shown) in [(44., control), (220., card)] {
                for (behind, shown) in [0., 128., 255.].into_iter().zip(shown) {
                    let ours = grey(&tone, side, behind);
                    assert!(
                        (ours - shown).abs() < 4.,
                        "{settings:?}, {side} points over {behind}: {ours} not {shown}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_inactive_window_gives_the_tones_macos_draws() {
        // The same in a window that is not the active one.
        for (settings, control, card, clear) in [
            (
                (true, 0., false),
                [20., 127., 180.],
                [20., 117., 140.],
                [25., 116., 207.],
            ),
            (
                (true, 0.5, false),
                [20., 127., 180.],
                [20., 111., 114.],
                [25., 116., 207.],
            ),
            (
                (true, 1., false),
                [26., 80., 106.],
                [26., 71., 73.],
                [25., 116., 207.],
            ),
            (
                (true, 0.5, true),
                [28., 40., 46.],
                [28., 38., 38.],
                [25., 116., 207.],
            ),
            (
                (false, 0., false),
                [102., 174., 245.],
                [102., 174., 245.],
                [71., 158., 244.],
            ),
            (
                (false, 0.5, false),
                [133., 190., 247.],
                [133., 190., 247.],
                [71., 158., 244.],
            ),
            (
                (false, 1., false),
                [179., 214., 250.],
                [179., 214., 250.],
                [71., 158., 244.],
            ),
            (
                (false, 0.5, true),
                [185., 217., 249.],
                [185., 217., 249.],
                [71., 158., 244.],
            ),
            (
                (false, 1., true),
                [191., 221., 250.],
                [191., 221., 250.],
                [71., 158., 244.],
            ),
        ] {
            let (dark, slider, contrast) = settings;
            let look = Look {
                inactive: true,
                ..look(dark, slider, contrast)
            };
            let regular = Tone::regular(&look);
            for (tone, side, shown) in [
                (regular, 44., control),
                (regular, 220., card),
                (Tone::clear(&look), 44., clear),
            ] {
                for (behind, shown) in [0., 128., 255.].into_iter().zip(shown) {
                    let ours = grey(&tone, side, behind);
                    assert!(
                        (ours - shown).abs() < 3.,
                        "{settings:?}, {side} points over {behind}: {ours} not {shown}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_inactive_window_takes_the_light_off_its_glass() {
        for glass in [
            Glass::Card,
            Glass::PlayerPill,
            Glass::Control,
            Glass::ClearCapsule,
        ] {
            for (dark, slider) in [(false, 0.), (false, 1.), (true, 0.), (true, 1.)] {
                let active = look(dark, slider, false);
                let inactive = Look {
                    inactive: true,
                    ..active
                };
                let params = |look| glass.params([200., 200.], 2., look).0;
                let (lit, unlit) = (params(&active), params(&inactive));
                assert!(!lit.inactive && lit.light_intensity > 0.);
                assert!(unlit.inactive);
                assert_eq!((unlit.light_intensity, unlit.shadow), (0., 0.));
                // It bends what is behind it as before.
                assert_eq!((lit.refraction, lit.depth), (unlit.refraction, unlit.depth));
            }
        }
    }

    #[test]
    fn clear_glass_keeps_its_tone_along_the_slider_and_loses_its_detail() {
        let tone = Tone::clear(&look(true, 0., false));
        assert_eq!(tone, Tone::clear(&look(false, 1., false)));
        assert_eq!(tone.control, tone.panel);
        let at = |slider| Sharpness::clear(&look(true, slider, false));
        assert_eq!((at(0.).detail, at(1.).detail), (1., 0.));
        assert!(at(1.).frost > 5. * at(0.5).frost);
    }

    #[test]
    fn detail_fades_to_nothing_at_the_tinted_end() {
        for dark in [false, true] {
            let detail: Vec<f32> = (0..=10)
                .map(|at| Sharpness::regular(&look(dark, at as f32 / 10., false), 44.).detail)
                .collect();
            assert!(detail.windows(2).all(|pair| pair[1] < pair[0]));
            assert_eq!(detail[10], 0.);
        }
    }

    #[test]
    fn a_larger_panel_shows_its_detail_softer_and_a_control_shows_it_sharp() {
        let at = |side| Sharpness::regular(&look(false, 0., false), side).softness;
        assert_eq!((at(44.), at(68.)), (0., 0.));
        assert_eq!((at(100.), at(220.), at(500.)), (2.1, 6.2, 6.2));
        assert!(at(160.) > at(100.) && at(160.) < at(220.));
        // The renderers take it in pixels.
        let (params, _) = Glass::Card.params([300., 220.], 2., &look(false, 0., false));
        assert_eq!(params.softness, 12.4);
    }

    #[test]
    fn every_setting_reaches_the_material() {
        let settings = [
            look(false, 0., false),
            look(false, 0.5, false),
            look(false, 1., false),
            look(true, 0., false),
            look(true, 0.5, false),
            look(true, 1., false),
            look(true, 1., true),
            look(false, 1., true),
        ];
        for glass in [Glass::Card, Glass::PlayerPill, Glass::Control] {
            for (at, one) in settings.iter().enumerate() {
                for other in &settings[at + 1..] {
                    let params = |look| glass.params([200., 200.], 1., look).0;
                    assert_ne!(params(one), params(other), "{glass:?}: {one:?} {other:?}");
                }
            }
        }
    }

    #[test]
    fn a_surface_is_the_same_glass_at_every_scale() {
        let at = |scale| {
            Glass::Card
                .params([300., 220.], scale, &look(true, 0.5, false))
                .0
        };
        let (one, two) = (at(1.), at(2.));
        assert_eq!((one.depth * 2., one.frost * 2.), (two.depth, two.frost));
        assert_eq!((one.tone, one.detail), (two.tone, two.detail));
    }

    #[test]
    fn a_preset_is_the_middle_of_the_slider() {
        for dark in [false, true] {
            let (mut material, ..) = crate::preset(crate::GlassStyle::Regular, dark);
            let middle = look(dark, 0.5, false);
            assert_eq!(material.tone().0, Tone::regular(&middle));
            material.tint_opacity = 0.15;
            assert_eq!(material.tone().0.control, Tone::clear(&middle).control);
        }
    }
}
