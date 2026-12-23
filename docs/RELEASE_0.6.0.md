# SparkGlass 0.6.0

Generic cross-platform multi-shape morphing across **Core CPU**, **wgpu** (`gpu`), and **Direct3D 11** (`d3d11`).

## Breaking Changes

- Replaced the Glint-specific `MorphShape` (`bar` + `drops[4]` / `MORPH_DROPS` / `with_drop`) with generic **`MorphPart`** and **`MorphShape`** supporting up to **`MORPH_MAX_PARTS` (8)** rounded rectangles, panels, pills, or circles joined by per-part smooth unions.
- Added `morph: Option<MorphShape>` to `PaintGlass`, plus `PaintGlass::from_morph` and `Glass::paint_morph`.

## New & Improved

- **Cross-platform GPU morphing:** `src/glass.frag` and `src/glass_mask.frag` now evaluate up to 8 generic SDF primitives natively on **`wgpu`** (Vulkan, Direct3D 12, Metal) as well as **Direct3D 11** (`d3d11`).
- **Unified shader pipeline:** Removed the D3D11-only `melting_shapes` text-replacement workaround from `build.rs`; both backends compile the exact same SDF evaluation code.
- **Improved `wgpu` uniform buffer packing:** `UniformLayout` now supports `vec4[N]` arrays in std140 and `write_slot` / `begin_frame` align multi-slot uniform blocks cleanly (`next_multiple_of(SLOT)`).
- **Examples & tests:** `examples/offscreen.rs` renders and asserts pixels inside a smooth-union bridge on `wgpu`; `src/d3d11/tests.rs` verifies generic multi-part outlines and pixel parity against `wgpu`.
