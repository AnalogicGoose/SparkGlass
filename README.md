<p align="center">
<a href="docs/assets/icon-dark.png#gh-dark-mode-only"><picture><img src="docs/assets/hero-dark.svg?v=2" alt="SparkGlass by AnalogicGoose" width="100%" /></picture></a><a href="docs/assets/icon.png#gh-light-mode-only"><picture><img src="docs/assets/hero-light.svg?v=2" alt="SparkGlass by AnalogicGoose" width="100%" /></picture></a>
</p>

**SparkGlass** is a Rust library for drawing frosted panels, clear controls and
floating toolbars over your app’s content. It reads the frame you’ve already
drawn. Your app keeps control of the window, input and render loop.

<p align="center">
  <img src="docs/assets/offscreen.png" width="512" alt="A frosted sidebar, translucent card and overlapping player pill over a striped colour gradient">
  <br>
  <sub>macOS Metal render from the <a href="examples/offscreen.rs">offscreen example</a> (v0.7.0)</sub>
</p>

`v0.7.0` ships a pure-CPU core (including `MorphShape` SDFs and springs), the default **wgpu** renderer, and the optional Windows **Direct3D 11 (`d3d11`)** renderer and live desktop reader (`desktop`). The legacy OpenGL / C ABI series was retired in `v0.4.0`.

## Install & Release Channels

Pick either a moving channel tag or an exact release tag in `Cargo.toml`:

```toml
# Latest stable release (auto-updated on every stable release to `main`)
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "latest" }

# Pinned stable release
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", tag = "v0.7.0" }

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
| *(none)* (`default-features = false`) | — | `glam` | Pure CPU core: `GlassScene`, 13 `GlassPreset`s, `Glass`, `MenuStyle`, `MorphShape`, `GlassTone`, `shadow_border` |
| `gpu` | **Yes** | `wgpu` | Cross-platform `GlassRenderer` (Direct3D 12, Vulkan, Metal) and re-exported `spark_glass::wgpu` |
| `d3d11` | No | `windows` (Windows only) | `D3d11Glass` Direct3D 11 renderer: premultiplied BGRA output, melting `MorphShape`s, and glass-on-glass stacking |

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
cards, search fields and clear controls. The tint slider adjusts tone, detail and frost the way macOS does.
Pass `0.0` for the clearest setting, `0.5` for Goosic’s default or `1.0` for the
strongest tint. Light and dark appearances use separate curves.
Clear controls keep their tone and go from see-through to frosted. Sidebars keep their own appearance.
`Glass::paint_look` takes a `Look`, which adds the system's increased contrast and `inactive`, for a
window that is not the active one: macOS takes the light off its glass at once, without a fade. A host
with its own renderer gets the material alone from `Glass::params`. For reduced transparency,
draw a solid fill in the host using the preset’s `solid_radius()`.

### iOS 26 glass

`Look::generation` picks whose glass to draw. `Generation::Os27`, the default, is the one
with the slider. `Os26Clear` and `Os26Tinted` are the two settings of iOS 26.

<p align="center">
  <img src="docs/assets/ios-26-glass.png" width="100%" alt="Sidebars, cards, pills and round controls over poppies, in light and dark: iOS 27 glass, iOS 26 Clear and iOS 26 Tinted">
  <br>
  <sub>Rendered by the <a href="examples/generations.rs">generations example</a></sub>
</p>

```rust
use spark_glass::{Generation, Glass, Look};

let look = Look { dark: true, generation: Generation::Os26Tinted, ..Default::default() };
let pill = Glass::PlayerPill.paint_look([90.0, 155.0, 340.0, 68.0], 1.0, &look, [0.1; 3]);
```

It is the same glass and lens with other settings: the light comes from the top left corner and
the one opposite, no dark ring runs outside the edge, and a control shows what is beneath it more
sharply. Tinted lays a white or near-black veil over that. The slider does nothing here. These
tones come from pictures of iOS 26 and macOS 26, not from a device, and large tinted panels over a
bright page are an estimate.
The Direct3D 11 renderer keeps the iOS 27 look.

Sidebars change shape too. In iOS 27 they are flush with the window and have a material of their
own. In iOS 26 they are rounded sheets of this glass, so a docked `Sidebar` or `SidePanel` stands 8
points inside the bounds you give it. Draw the page behind it as well: it shows in that gap.
`Glass::placed` says where the sheet is, for whatever you lay out on it.

## Morphing Shapes (Core CPU)

`MorphShape` lives in the core crate (`src/morph.rs`) and depends only on `glam`,
so it works on every platform with `--no-default-features` for layout, animation,
and hit-testing:

```rust
use spark_glass::{MORPH_DROPS, MorphShape, glam::vec2};

// A bar with up to `MORPH_DROPS` (4) drops melting smoothly into its outline.
let shape = MorphShape::pill(vec2(255.0, 65.0), vec2(430.0, 50.0), 1.0)
    .with_drop(0, vec2(505.0, 65.0), 25.0, 40.0);

let inside = shape.distance(vec2(255.0, 65.0)) < 0.0;
```

Use `MorphShape::growing` to morph continuously between a pill and a card with
smooth corners.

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

// Each frame: a bar, and a drop that melts into it as it comes near.
let shape = MorphShape::pill(vec2(255.0, 65.0), vec2(430.0, 50.0), scale)
    .with_drop(0, vec2(505.0, 65.0), 25.0, 40.0);
glass.draw(&shape, &target, offset)?; // Premultiplied BGRA, with the shadow
```

Your app owns the device, window, backdrop and timing. See the
[complete example](examples/d3d11_glass.rs) for a panel with a button on it.

## Motion

`Sprung` moves a value on a spring, on every platform and with no renderer. A new target
keeps the speed the value already has.

```rust
use std::time::Instant;
use spark_glass::{Spring, Sprung};

let mut height = Sprung::new(0.0, Spring::new(0.35, 0.8), Instant::now());
height.to(240.0, Instant::now());
let (now, _speed) = height.at(Instant::now());
let ask_for_another_frame = !height.rests(Instant::now());
```

## Live desktop (Windows)

A window cannot see the desktop beneath it, so glass over other programs needs a picture of
it. The **`desktop`** feature reads one part of a screen through Desktop Duplication and
tells the host when it looks different. It works with either renderer or none.

```rust
use spark_glass::{DesktopEvent, DesktopFeed, DesktopRegion, exclude_window};

if exclude_window(hwnd, true) {
    let region = DesktopRegion { x, y, width, height }; // Physical pixels
    let feed = DesktopFeed::open(region, move |event| match event {
        DesktopEvent::Picture(picture) => { /* BGRA rows: the glass's new backdrop */ }
        DesktopEvent::Ended => { /* Keep the last picture, or draw no glass */ }
    })?;
    // Reading stops when `feed` is dropped.
}
```

The thread sleeps while the screen is still. The region must lie on one unrotated screen,
and a program can read each screen only once at a time. The excluded window stays in
ordinary screenshots, but recorders that use Desktop Duplication do not see it. Pictures
go to your callback and nowhere else; tell people that your app reads the screen.

## Migrating from the OpenGL API

`v0.4.0+` replaces the OpenGL renderer, C ABI (`cdylib` / `sg_*`), and toolkit
demos with a pure-Rust API built on `wgpu` (and optional Windows `d3d11`). Use
the re-exported `spark_glass::wgpu` types to match the renderer’s version.
Disable default features if you only need the CPU scene model, presets, menu
styles, and `MorphShape` SDFs.

The legacy OpenGL / C ABI series was retired in `v0.4.0`.

## Comparison with Apple Liquid Glass

Side-by-side renders of SparkGlass `v0.7.0` (`wgpu` / Metal) against native AppKit `NSGlassEffectView` on macOS 27.3.1 at 2× Retina over identical sRGB backdrops, including Regular Light/Dark across the Liquid Glass slider (`0.0`, `0.5`, `1.0`), Clear glass, inactive windows, and card edge refraction:

<p align="center">
  <img src="docs/assets/apple-glass-comparison.png" width="100%" alt="SparkGlass v0.7.0 vs Apple Liquid Glass control pills on macOS 27.3.1">
</p>

<p align="center">
  <img src="docs/assets/apple-glass-comparison-panels.png" width="100%" alt="SparkGlass v0.7.0 vs Apple Liquid Glass cards and edge refraction on macOS 27.3.1">
</p>

## Verification

```sh
cargo test --all-targets
cargo test --lib --no-default-features
```

[CI](https://github.com/AnalogicGoose/SparkGlass/actions/workflows/ci.yml)
also checks the rendered pixels on Windows and Linux and uploads both frames.

## License

SparkGlass is dual-licensed by **Analogic Goose**:

- **Open Source:** [GNU General Public License v3.0 only (`GPL-3.0-only`)](LICENSE) — compatible with GPL-3.0 apps such as [GoosicReborn](https://github.com/AnalogicGoose/GoosicReborn).
- **Commercial / Proprietary:** Closed-source or non-GPL-compatible use requires a commercial license — see [LICENSE-COMMERCIAL.md](LICENSE-COMMERCIAL.md). Analogic Goose's own proprietary apps (including [Glint](https://github.com/AnalogicGoose/Glint)) are licensed directly by the copyright holder.

[AnalogicGoose](https://github.com/AnalogicGoose)
