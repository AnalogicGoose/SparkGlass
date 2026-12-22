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

The wgpu renderer is in development on this branch. For the published API,
see the [latest release](https://github.com/AnalogicGoose/SparkGlass/releases/latest).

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

[MIT licence](LICENSE) · [AnalogicGoose](https://github.com/AnalogicGoose)
