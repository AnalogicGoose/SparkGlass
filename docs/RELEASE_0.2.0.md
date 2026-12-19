# SparkGlass 0.2.0

Native macOS Liquid Glass parity release. The glass shader was recalibrated against native macOS 27.3 SwiftUI `.glassEffect(.regular)` and `.glassEffect(.clear)` captures, in Regular Light, Regular Dark and Clear, on a 380×88 capsule and a 640×498 panel across eight backdrops.

## Shader changes (`src/glass.frag`)

- **Frost displacement**: the frosted layer now bends less than the sharp detail near the rim (0.4 of the lens displacement, with a short outward fold in the first 4 px), matching native Regular glass.
- **Rim reflection**: the edge highlight samples the backdrop straight out along the edge normal and has its own light contribution, so a bright line remains on dark backdrops as on macOS.
- **Shoulder model**: the fill follows half of the flattened-path chord, while the rim light and outline ring fade with the full chord.
- **Clipping order**: glass is composited before clipping, and the colour is clipped in Display P3 before conversion to sRGB, so over-bright edge light and saturated colours behave like native.

## Preset changes (`src/glass.rs`, `src/main.rs`)

- Regular / Navigation frost: 28.0 (was 22.0). Thin / Control and Clear: 4.5. `CLEAR_FROST_FACTOR` is now `4.5 / 28.0`.
- Prominent frost: 40.0. This keeps its earlier ratio to Regular and was not measured against native.
- Demo profiles use the same values.

These preset values change rendered output for existing callers.

## Measured parity

Mean absolute error against native captures, in 8-bit levels:

- Capsule: rim 2.31 (was 2.97), inner 1.54, lens 1.00, ends 1.31. On the three photo backdrops, rim 3.93 (was 5.21).
- Panel: rim 5.57, outline 2.21, inner 3.53.
- Fine-detail contrast is within about 5% of native.

## Known limitations

- Regular Light on saturated photos is about 5 levels short in red.
- Output is sRGB; native emits wide-gamut colour outside sRGB.
- Panel straight sides do not yet receive native's rim light.
- Visual regression goldens in `tests/visual_regression/golden/` have not been updated for this shader and need regeneration after human visual review.
- Windows (WinUI 3 + ANGLE) remains unverified on real hardware; Phase 9.3 remains on `experimental`.
