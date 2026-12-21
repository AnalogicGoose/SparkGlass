# SparkGlass

SparkGlass draws frosted and clear glass over an application's own frame. It uses
wgpu with Direct3D 12 or Vulkan on Windows, Vulkan on Linux and Metal on macOS.
The material passes, tint curves, layout radii and sidebar glow come from
[GoosicReborn 41425ee](https://github.com/AnalogicGoose/GoosicReborn/tree/41425ee/apps/goosic-gpui).
The shaders use Vulkan GLSL 450 compiled by Naga. No window toolkit is required.

## Migrating from 0.3

The GPU API has changed. The old OpenGL renderer, C ABI and toolkit demos have
been removed. Rust clients can use the re-exported `spark_glass::wgpu` types.
Disable default features to keep only the scene model, menu styles and materials.

## Rendering

Run `cargo run --example offscreen -- frame.ppm` to render a striped backdrop
with a sidebar, card and overlapping player pill. The [example](examples/offscreen.rs)
also checks pixels inside all three surfaces.

1. Create one `GlassRenderer` per device and colour/depth format pair. Use a
   single-sample colour texture with COPY_SRC and RENDER_ATTACHMENT. The
   calibration assumes encoded sRGB values in an unorm texture.
2. Build surfaces with `Glass::paint`. Supply logical [x, y, width, height],
   display scale, dark mode, tint slider (0 to 1) and page RGB (0 to 1).
   Set the returned clip in device pixels and opacity as needed. For reduced
   transparency, draw an opaque fill with `solid_radius()` in the host.
3. Call `begin_frame` with the device dimensions and total surface count.
   Skip zero-sized windows. Finish drawing the backdrop before preparing glass.
4. Process layers back to front. Batch only peers at the same drawing order
   using `GlassRenderer::groups`. Pass subsequent surfaces to `prepare` for
   stack masking. For each prepared group resume the colour pass with Load,
   call `paint`, then restore the host pipeline, bindings and scissor.
5. Call `end_frame` before submitting commands. Submit before starting another frame.

Run `cargo test --all-targets` and `cargo test --lib --no-default-features`.
Windows and Linux CI also save the offscreen frame for review. Historical
release notes and visual baselines describe earlier versions.

[MIT licence](LICENSE)
