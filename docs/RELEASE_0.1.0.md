# SparkGlass 0.1.0

First production Cargo library release of SparkGlass — Analogic Goose's GPU Liquid Glass material engine.

## Production Cargo Crate & Feature Architecture

SparkGlass is now importable directly via Cargo without pulling windowing toolkits, image decoders, or the Macroquad reference app:

- `default = ["gl"]` pulls only `glam` and `glow` for the windowless OpenGL / OpenGL ES renderer (`GlGlassRenderer`, `SHADOW_MARGIN`, `upload_rgba8`).
- `default-features = false` provides the pure CPU semantic scene model and presets (`glam` only).
- `ffi` enables the C-compatible ABI (`sg_*` exports, `include/spark_glass.h`).
- `test-features` (`gl` + `ffi` + `reference`) opts into all interactive test windows and visual calibration examples.

## Upstreamed GoosicReborn Production Fixes

- **Non-stacking outline ring burn (`src/glass.frag`)**: `layer_outline()` unions its three rings with `max(...)` and burns once where they overlap, avoiding double-darkened capsule sides.
- **Desktop GL Core GLSL 1.50 translation (`src/backend/gl/shader.rs`)**: keeps GLSL ES 1.00 verbatim on embedded GLES contexts and translates to `#version 150` on desktop OpenGL Core contexts (such as GDK on Linux).
- **Explicit GPU teardown & FBO preservation**: added `GlTarget::try_new` (preserving `DRAW_FRAMEBUFFER_BINDING`), `GlGlassRenderer::try_new`, `GlGlassRenderer::destroy`, and wired `sg_create` / `sg_destroy` to them.

## Goosic Presets & Test Windows

- Added `GlassPreset` (Goosic's 12 production glass archetypes), `preset_with_tint`, `toward_tinted`, `CLEAR_FROST_FACTOR`, and `CLEAR_TINT_FACTOR` to `spark_glass::glass`.
- Redesigned `gtk_glarea`, `gtk_glarea_overlay`, `sandbox`, `ffi_smoke`, and the Macroquad reference app around `ShowcaseScene::GoosicShell` and Goosic's monochrome neutral glass design language.

## Scope & Known Limitations

- **Verified on Linux (Wayland / Mesa & Xvfb)**: `sandbox`, `ffi_smoke`, `gtk_glarea` (byte-identical on `GoosicShell`), `c_smoke` C ABI binary, `cargo package`, and `rust-matrix` unit tests.
- **Windows (WinUI 3 + ANGLE)** remains paused and unverified on real Windows hardware; the scaffold in `platform/windows/` is excluded from the published `.crate`.
- **Phase 9.3 (Shared/Merged SDF)** remains work-in-progress on `experimental` (a faint secondary edge response can still appear near seams).
- **Visual regression goldens** in `tests/visual_regression/golden/` reflect the pre-`layer_outline` ring-burn output until updated with `scripts/visual_regression.sh --update` after human visual review.
