<p align="center">
<a href="docs/assets/icon-dark.png#gh-dark-mode-only"><picture><img src="docs/assets/hero-dark.svg?v=2" alt="SparkGlass by AnalogicGoose" width="100%" /></picture></a><a href="docs/assets/icon.png#gh-light-mode-only"><picture><img src="docs/assets/hero-light.svg?v=2" alt="SparkGlass by AnalogicGoose" width="100%" /></picture></a>
</p>

**SparkGlass** is a Rust library for drawing frosted panels, clear controls and
floating toolbars over your app’s content. It reads the frame you’ve already
drawn. Your app keeps control of the window, input and render loop.

<p align="center">
  <img src="docs/assets/offscreen.png" width="512" alt="A frosted sidebar, translucent card and overlapping player pill over a striped colour gradient">
  <br>
  <sub>Linux CI render from the <a href="examples/offscreen.rs">offscreen example</a></sub>
</p>

`v0.5.0` is the latest stable release. On **`experimental`** (`0.6.0-alpha.1`, `tag = "latest-experimental"`), SparkGlass introduces generic multi-part `MorphShape` SDFs (`MORPH_MAX_PARTS = 8`), cross-platform GPU morphing in the default **wgpu** renderer, and the optional Windows **Direct3D 11 (`d3d11`)** renderer sharing the same unified shader. For the archived OpenGL / C ABI series, see [`v0.2.0`](https://github.com/AnalogicGoose/SparkGlass/releases/tag/v0.2.0) and [`v0.3.0`](https://github.com/AnalogicGoose/SparkGlass/releases/tag/v0.3.0).

## Install & Release Channels

Pick either a moving channel tag or an exact release tag in `Cargo.toml`:

```toml
# Latest stable release (auto-updated on every stable release to `main`)
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "latest" }

# Pinned stable release
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "v0.5.0" }

# Latest experimental snapshot (auto-updated on every push to `experimental`)
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "latest-experimental" }
```

## Feature Tiers

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/features-dark.svg">
  <img src="docs/assets/features-light.svg" width="100%" alt="SparkGlass feature tiers: Core CPU, gpu default wgpu, and optional Windows d3d11">
</picture>
</p>

| Feature | Default | Dependencies | What It Provides |
| --- | --- | --- | --- |
| *(none)* (`default-features = false`) | — | `glam` | Pure CPU core: `GlassScene`, 13 `GlassPreset`s, `Glass`, `MenuStyle`, `MorphPart`, `MorphShape`, `GlassTone`, `shadow_border` |
| `gpu` | **Yes** | `wgpu` | Cross-platform `GlassRenderer` (Direct3D 12, Vulkan, Metal) with multi-part `MorphShape` rendering and re-exported `spark_glass::wgpu` |
| `d3d11` | No | `windows` (Windows only) | `D3d11Glass` Direct3D 11 renderer: premultiplied BGRA output, multi-part `MorphShape` rendering, and glass-on-glass stacking |

## Try it

From the repository root, run the example with Rust 1.87 or later and a
compatible graphics adapter.

```sh
cargo run --example offscreen -- frame.ppm
```

The example checks pixels inside all three surfaces and saves the frame as a
portable pixmap. It runs without opening a window.

| Platform | wgpu backend |
| --- | --- |
| Windows | Direct3D 12 or Vulkan |
| Linux | Vulkan |
| macOS | Metal |

## Draw a surface

Use `Glass::paint` to describe the surface. The renderer draws it later, after
the backdrop is ready.

```rust
use spark_glass::Glass;

let pill = Glass::PlayerPill.paint(
    [90.0, 155.0, 340.0, 68.0], // Left, top, width and height in logical pixels
    1.0,                       // Display scale
    false,                     // Light appearance
    0.75,                      // Tint slider from 0 to 1
    [0.1; 3],                  // Page RGB for sidebar materials
);
```

The [surface presets](src/surface.rs) include docked and floating sidebars,
cards, search fields and clear controls. The tint slider adjusts detail, contrast and brightness on regular glass.
Pass `0.0` for the clearest setting, `0.5` for Goosic’s default or `1.0` for the
strongest tint. Light and dark appearances use separate curves.
Clear controls and sidebars keep their own appearance. For reduced transparency,
draw a solid fill in the host using the preset’s `solid_radius()`.

## Morphing Shapes (Cross-Platform)

`MorphPart` and `MorphShape` live in the core crate (`src/morph.rs`) and depend
only on `glam`, so layout, animation, and hit-testing work everywhere with
`--no-default-features`. Both GPU backends (`wgpu` and Windows `d3d11`) evaluate
the exact same multi-part SDF directly from `src/glass.frag` — combine up to
`MORPH_MAX_PARTS` (8) rounded rectangles, panels, pills, or circles with
per-part smooth unions:

```rust
use spark_glass::{Glass, MorphPart, MorphShape, glam::vec2};

// Combine any primitives: two pills melting like a toolbar, or a circle joining a panel.
let left = MorphPart::pill(vec2(120.0, 65.0), vec2(140.0, 48.0));
let right = MorphPart::pill(vec2(276.0, 65.0), vec2(140.0, 48.0)).with_melt(40.0);
let shape = MorphShape::from_parts(&[left, right], 1.0);

let inside = shape.distance(vec2(198.0, 65.0)) < 0.0;
let surface = Glass::Control.paint_morph(&shape, [0.0, 0.0, 512.0, 256.0], false, 0.5);
```

Use `MorphShape::growing` (or `MorphPart::growing`) to morph continuously
between a pill and a card with smooth corners.

## Render a frame

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/architecture-dark.svg">
  <img src="docs/assets/architecture-light.svg" width="100%" alt="The host draws the backdrop, SparkGlass prepares the glass, then the host paints and submits the frame">
</picture>
</p>

Create a `GlassRenderer` for each device and colour/depth format pair. Use a
single-sample colour texture with `COPY_SRC` and `RENDER_ATTACHMENT`. The
materials expect sRGB-encoded values in an unorm texture.

1. Call `begin_frame` with the frame dimensions in device pixels and the total
   surface count. Skip zero-sized windows.
2. Draw the backdrop. Set each surface’s clip in device pixels and adjust its
   opacity if needed.
3. Work back to front. Use `GlassRenderer::groups` only for surfaces at the
   same drawing order. Pass later surfaces to `prepare` so it can mask overlaps.
4. For each prepared group, resume the colour pass with `LoadOp::Load`, call
   `paint`, then restore your pipeline, bindings and scissor.
5. Call `end_frame` to upload the uniforms. Submit the commands before starting
   the next frame.

See the [complete rendering example](examples/offscreen.rs) and
[renderer source](src/renderer.rs). The material passes and tint curves come
from [GoosicReborn’s GPUI app](https://github.com/AnalogicGoose/GoosicReborn/tree/41425ee/apps/goosic-gpui).

## Direct3D 11 Renderer (Windows)

<p align="center">
  <img src="docs/assets/d3d11-glass.jpg" width="100%" alt="Direct3D 11 renderer in light and dark: a bar with four drops, the drops melting into it, the bar growing, and an open panel with a glass button on it">
  <br>
  <sub>Rendered by the <a href="examples/d3d11_glass.rs">d3d11_glass example</a>, halfway between clear and tinted</sub>
</p>

Enable the **`d3d11`** feature for native Windows hosts using Direct3D 11 and
transparent composition surfaces. It compiles the same shader sources (`src/glass.frag`
and `src/blur.frag`) to HLSL via `build.rs`, outputs premultiplied BGRA, and adds
melting `MorphShape` outlines plus readable glass-on-glass stacking without pulling
in `wgpu`.

```toml
[target.'cfg(windows)'.dependencies]
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "latest", default-features = false, features = ["d3d11"] }
```

```rust
use spark_glass::{D3d11Glass, GlassTone, MorphShape, glam::vec2};

let mut glass = D3d11Glass::new(&d3d11_device, GlassTone { dark: false, tint: 1.0 })?;

// The canvas is the window: the glass, and about 40 logical pixels around it for
// the shadow. The backdrop reaches `shadow_border(scale)` pixels past the canvas;
// `covered` is the part of it that holds an image (left, top, right, bottom).
glass.prepare(width, height, scale, covered)?;

// When the backdrop changes: copy it into this BGRA8 texture, then frost it.
let backdrop = glass.backdrop();
glass.blur();

// Each frame: any combination of pills, panels, circles, or rounded rects.
let shape = MorphShape::pill(vec2(255.0, 65.0), vec2(430.0, 50.0), scale)
    .with_circle(vec2(505.0, 65.0), 25.0, 40.0);
glass.draw(&shape, &target, offset)?; // Premultiplied BGRA, with the shadow
```

Your app owns the device, window, backdrop and timing. See the
[complete example](examples/d3d11_glass.rs) for a panel with a button on it.

## Migrating from the OpenGL API

`v0.4.0+` replaces the OpenGL renderer, C ABI (`cdylib` / `sg_*`), and toolkit
demos with a pure-Rust API built on `wgpu` (and optional Windows `d3d11`). Use
the re-exported `spark_glass::wgpu` types to match the renderer’s version.
Disable default features if you only need the CPU scene model, presets, menu
styles, and `MorphShape` SDFs.

The archived OpenGL / C ABI series remains available at tags
[`v0.2.0`](https://github.com/AnalogicGoose/SparkGlass/releases/tag/v0.2.0) and
[`v0.3.0`](https://github.com/AnalogicGoose/SparkGlass/releases/tag/v0.3.0).

## Verification

```sh
cargo test --all-targets
cargo test --lib --no-default-features
```

[CI](https://github.com/AnalogicGoose/SparkGlass/actions/workflows/ci.yml)
also checks the rendered pixels on Windows and Linux and uploads both frames.

## License

Starting with **`v0.4.0`**, SparkGlass is dual-licensed by **Analogic Goose**:

- **Open Source:** [GNU General Public License v3.0 only (`GPL-3.0-only`)](LICENSE) — compatible with GPL-3.0 apps such as [GoosicReborn](https://github.com/AnalogicGoose/GoosicReborn).
- **Commercial / Proprietary:** Closed-source or non-GPL-compatible use requires a commercial license — see [LICENSE-COMMERCIAL.md](LICENSE-COMMERCIAL.md). Analogic Goose's own proprietary apps (including [Glint](https://github.com/AnalogicGoose/Glint)) are licensed directly by the copyright holder.
- **Prior Releases (`v0.1.0`–`v0.3.0`):** The archived OpenGL / C ABI series remains available under the MIT License as originally published.

[AnalogicGoose](https://github.com/AnalogicGoose)
