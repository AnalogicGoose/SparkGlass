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

`v0.4.0` ships the standalone **wgpu** renderer and the optional Windows **Glint Glass** (Direct3D 11) renderer. For the archived OpenGL / C ABI series, see [`v0.2.0`](https://github.com/AnalogicGoose/SparkGlass/releases/tag/v0.2.0) and [`v0.3.0`](https://github.com/AnalogicGoose/SparkGlass/releases/tag/v0.3.0).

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

## Glint Glass

<p align="center">
  <img src="docs/assets/glint-glass.jpg" width="100%" alt="Glint Glass in light and dark: a bar with four drops, the drops melting into it, the bar growing, and an open panel with a glass button on it">
  <br>
  <sub>Rendered by the <a href="examples/glint_glass.rs">Glint Glass example</a>, halfway between clear and tinted</sub>
</p>

**Glint Glass** is the glass of Glint, AnalogicGoose's Windows launcher. It is
the same material, from the same shader sources, drawn with Direct3D 11. It adds
drops that melt into a bar, a bar that grows into a panel, and glass on glass
that stays readable. Turn it on with the `glint` feature. It builds on Windows
only and doesn't need wgpu.

```toml
[target.'cfg(windows)'.dependencies]
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "v0.4.0", default-features = false, features = ["glint"] }
```

```rust
use spark_glass::{GlintGlass, GlintShape, GlintTone, glam::vec2};

let mut glass = GlintGlass::new(&d3d11_device, GlintTone { dark: false, tint: 1.0 })?;

// The canvas is the window: the glass, and about 40 logical pixels around it for
// the shadow. The backdrop reaches `glint::border(scale)` pixels past the canvas;
// `covered` is the part of it that holds an image (left, top, right, bottom).
glass.prepare(width, height, scale, covered)?;

// When the backdrop changes: copy it into this BGRA8 texture, then frost it.
let backdrop = glass.backdrop();
glass.blur();

// Each frame: a bar, and a drop that melts into it as it comes near.
let shape = GlintShape::pill(vec2(255.0, 65.0), vec2(430.0, 50.0), scale)
    .with_drop(0, vec2(505.0, 65.0), 25.0, 40.0);
glass.draw(&shape, &target, offset)?; // Premultiplied BGRA, with the shadow
```

Your app owns the device, window, backdrop and timing. See the
[complete example](examples/glint_glass.rs) for a panel with a button on it.

## Migrating from the OpenGL API

This branch replaces the OpenGL renderer, C ABI and toolkit demos with a Rust
API built on wgpu. Use the re-exported `spark_glass::wgpu` types to match the
renderer’s version. Disable default features if you only need the CPU scene
model, presets and menu styles.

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
