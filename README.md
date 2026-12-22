<div align="center">

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.svg" />
    <img alt="SparkGlass — GPU Liquid Glass Material Engine" src="docs/assets/hero-light.svg" width="100%" />
  </picture>
</p>

<br />

**A production, windowless Rust GPU material engine reproducing Apple's Liquid Glass — refraction, frost, dispersion, edge lighting, and shadow — powering [GoosicReborn](https://github.com/AnalogicGoose/GoosicReborn) and native desktop apps.**

*Visual fidelity is the product. Everything else is infrastructure.*

<p>
  <a href="docs/RELEASE_0.2.0.md"><img src="https://img.shields.io/badge/release-v0.2.0-0071E3?style=flat&labelColor=1D1D1F" alt="Release v0.2.0" /></a>
  <a href="https://github.com/AnalogicGoose/GoosicReborn"><img src="https://img.shields.io/badge/used%20in-GoosicReborn-0071E3?style=flat&labelColor=1D1D1F" alt="Used in GoosicReborn" /></a>
  <a href="https://github.com/AnalogicGoose/SparkGlass/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AnalogicGoose/SparkGlass/ci.yml?branch=develop&label=CI&style=flat&labelColor=1D1D1F" alt="CI Status" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.85%2B%20(2024)-0071E3?style=flat&labelColor=1D1D1F" alt="Rust 1.85+ Edition 2024" /></a>
  <a href="docs/SparkGlass_IMPLEMENTATION_STATUS.md"><img src="https://img.shields.io/badge/Linux-GTK4%20%2F%20EGL%20verified-0071E3?style=flat&labelColor=1D1D1F" alt="Linux GTK4 / EGL verified" /></a>
  <a href="platform/windows/README.md"><img src="https://img.shields.io/badge/Windows-WinUI%203%20paused-0071E3?style=flat&labelColor=1D1D1F" alt="Windows WinUI 3 paused" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-0071E3?style=flat&labelColor=1D1D1F" alt="MIT License" /></a>
</p>

<p>
  <a href="#gallery">Gallery</a> ·
  <a href="#why-sparkglass">Why SparkGlass</a> ·
  <a href="#production-status">Status</a> ·
  <a href="#architecture--capabilities">Architecture</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#documentation">Docs</a>
</p>

</div>

---

## Gallery

Real GPU renders captured from SparkGlass's headless EGL visual regression suite (`tests/visual_regression/golden/`):

<div align="center">
  <img src="tests/visual_regression/golden/panel_and_pill_bg1.png" alt="SparkGlass Regular frosted panel and Control refractive pill over photography" width="100%" />
  <br />
  <sub><b>Size-class material separation:</b> a frosted <code>Regular</code> panel paired with a high-clarity <code>Control</code> pill showing <code>IOR 1.5</code> bezel lensing and chromatic dispersion.</sub>
</div>

<br />

<table>
  <tr>
    <td width="33%" align="center">
      <img src="tests/visual_regression/golden/style_gallery_bg1.png" alt="Five SparkGlass material styles side by side" width="100%" />
      <br />
      <strong>5 Material Styles</strong>
      <br />
      <sub><code>Thin</code> · <code>Control</code> · <code>Regular</code> · <code>Navigation</code> · <code>Prominent</code></sub>
    </td>
    <td width="33%" align="center">
      <img src="tests/visual_regression/golden/dark_tint_panel_bg1.png" alt="SparkGlass Dark Tint mode" width="100%" />
      <br />
      <strong>Dark Tint Mode</strong>
      <br />
      <sub>Adaptive shadow offset + dark linear-burn outline</sub>
    </td>
    <td width="33%" align="center">
      <img src="tests/visual_regression/golden/overlapping_panels_bg2.png" alt="Glass-on-glass stacking with ping-pong accumulation" width="100%" />
      <br />
      <strong>Glass-on-Glass Stacking</strong>
      <br />
      <sub>Multi-pass ping-pong depth &amp; cast shadow</sub>
    </td>
  </tr>
</table>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/divider-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/divider-light.svg" />
    <img alt="" src="docs/assets/divider-light.svg" width="100%" />
  </picture>
</p>

### Glint Glass

<div align="center">
  <img src="docs/assets/glint-glass.jpg" alt="Glint Glass in light and dark: a bar with four drops, the drops melting into it, the bar growing, and an open panel with a glass button on it" width="100%" />
  <br />
  <sub>Rendered by <code>examples/glint_glass.rs</code>, light and dark, halfway between clear and tinted.</sub>
</div>

<br />

**Glint Glass** is the glass of Glint, Analogic Goose's Windows launcher: the same material, from the
same shader sources, drawn with **Direct3D 11**. On top of it come drops that melt into a bar, a bar
that grows into a panel, and glass on glass that stays readable. See [Glint Glass on Windows](#glint-glass-on-windows).

## Why SparkGlass

Desktop "glass" usually means either a flat blur rectangle glued onto a framework or an opinionated UI toolkit that forces you to rewrite your app. Built by **Analogic Goose** and actively powering [GoosicReborn](https://github.com/AnalogicGoose/GoosicReborn) on Linux while remaining standalone for any native desktop app, SparkGlass takes a strict boundary:

> **The host owns the window, UI toolkit, event loop, and GL/GLES context. SparkGlass owns the glass material — and nothing else.**

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/divider-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/divider-light.svg" />
    <img alt="" src="docs/assets/divider-light.svg" width="100%" />
  </picture>
</p>

## Production Status

SparkGlass (`v0.3.0`) is a **production GPU material engine** powering [GoosicReborn](https://github.com/AnalogicGoose/GoosicReborn)'s Linux GTK 4 shell, with active R&amp;D on `experimental`. We only mark something done when it renders and passes verification — not just when it compiles.

<table>
  <tr>
    <th width="50%" align="left">Verified &amp; Shipping (<code>v0.3.0</code>)</th>
    <th width="50%" align="left">Work in Progress / Paused</th>
  </tr>
  <tr>
    <td valign="top">
      <ul>
        <li><strong>In Production (GoosicReborn):</strong> powers GoosicReborn's Linux GTK 4 shell with all 13 production <code>GlassPreset</code>s and its glass menus (<code>spark_glass::menu</code>), upstreamed non-stacking <code>layer_outline</code> ring burn, GLSL 1.50 desktop GL core translation, and explicit GPU teardown (<code>try_new</code> / <code>destroy</code>).</li>
        <li><strong>Windowless <code>glow</code> Renderer:</strong> default crate depends <em>only</em> on <code>glam</code> + <code>glow</code> (enforced in CI), with GLSL ES 1.00 and automatic Desktop GL Core <code>#version 150</code> translation.</li>
        <li><strong>Pure CPU Scene Model:</strong> <code>--no-default-features</code> pulls only <code>glam</code>, shipping <code>GlassScene</code>, hit-testing, 13 Goosic <code>GlassPreset</code>s, and the toolkit-agnostic glass-menu tokens in <code>spark_glass::menu</code>.</li>
        <li><strong>Panic-Safe C ABI v0:</strong> 9 <code>sg_*</code> exports in <code>include/spark_glass.h</code> with <code>struct_size</code> versioning, <code>SGTextureHandle</code> import, and <code>catch_unwind</code> boundaries.</li>
        <li><strong>Linux Byte-Identity (Wayland / Mesa &amp; Xvfb):</strong> <code>sandbox</code>, <code>ffi_smoke</code>, GTK 4 <code>GtkGLArea</code>, and pure-C <code>c_smoke</code> (<code>gcc</code>, zero Rust) render byte-identical output; native GTK 4 widgets composite cleanly over live glass in <code>gtk_glarea_overlay</code>.</li>
        <li><strong>Phase 8 Optical Fidelity:</strong> analytical superellipse SDF, <code>IOR 1.5</code> bezel refraction, chromatic dispersion, omnidirectional <code>ambient_reflection</code>, GPU-only <code>adaptive_response</code>, <code>clear_dimming</code>, and non-stacking <code>layer_outline</code> ring burn.</li>
        <li><strong>Cross-OS Rust CI:</strong> builds and tests the Rust library on Linux, macOS, and Windows runners, plus standalone <code>cargo package</code> checks.</li>
      </ul>
    </td>
    <td valign="top">
      <ul>
        <li><strong>Windows (WinUI 3 + ANGLE) — Paused:</strong> The Rust crate compiles and exports all 9 <code>sg_*</code> DLL symbols on Windows, but the WinUI 3 <code>SwapChainPanel</code> scaffold in <a href="platform/windows/README.md"><code>platform/windows/</code></a> has never been built or run on real Windows hardware while focus is on Linux.</li>
        <li><strong>Shared / Merged SDF (Phase 9.3) — WIP:</strong> Grouped <code>GlassGroup</code> surfaces smooth-blend into a metaball union, but a faint secondary edge response can still appear near the seam.</li>
        <li><strong>Adaptive Knobs — Shipped at <code>0.0</code>:</strong> <code>clear_dimming</code>, <code>adaptive_response</code>, and <code>ambient_reflection</code> are wired and live-tunable in the reference app, kept at <code>0.0</code> in default presets pending human visual calibration.</li>
        <li><strong>Not Started:</strong> Shared sampling regions (9.2), morphing animations (9.4), performance pass (Phase 10), and Vulkan backend research (Phase 11).</li>
      </ul>
    </td>
  </tr>
</table>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/divider-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/divider-light.svg" />
    <img alt="" src="docs/assets/divider-light.svg" width="100%" />
  </picture>
</p>

## Architecture & Capabilities

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/architecture-light.svg" />
    <img alt="SparkGlass Host Ownership and Multi-Pass GLSL Architecture" src="docs/assets/architecture-light.svg" width="100%" />
  </picture>
</p>

<br />

<table>
  <tr>
    <td width="50%" valign="top">
      <h4>Optical Shader Pipeline (<code>src/*.frag</code>)</h4>
      Analytical superellipse SDF (<code>sd_shape_ex</code>) with central-difference normals, squircle bezel lensing (<code>IOR 1.5</code>), chromatic dispersion, half-res separable Gaussian frost (<code>blur.frag</code>), directional specular + 1px edge light + dual inner glows, non-stacking <code>layer_outline</code> ring burn, and adaptive cast shadows.
    </td>
    <td width="50%" valign="top">
      <h4>Zero-Bloat Cargo Feature Tiers</h4>
      <code>--no-default-features</code> pulls only <code>glam</code>; default <code>gl</code> adds only <code>glow</code>; <code>ffi</code> enables <code>sg_*</code> C ABI exports; <code>test-features</code> opts into Macroquad, <code>winit</code>, <code>glutin</code>, and GTK 4 examples. CI enforces dependency hygiene on every push.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h4>Host-Safe C ABI v0 (<code>include/spark_glass.h</code>)</h4>
      Opaque <code>SparkGlassContext</code> &amp; <code>SGTextureHandle</code>, POD <code>#[repr(C)]</code> structs (<code>SGFrame</code>, <code>SGGlassElement</code>), fixed-width <code>int32_t</code> result/quality codes, <code>struct_size</code> ABI-version guard, and <code>catch_unwind</code> at every boundary. Proven from plain <code>gcc</code> with zero Rust in the consumer build.
    </td>
    <td width="50%" valign="top">
      <h4>Proven Compositor Isolation</h4>
      Snapshots and restores <code>GL_DRAW_FRAMEBUFFER_BINDING</code> around backdrop and render passes; leaves host texture ownership intact (<code>sg_release_texture</code> never calls <code>glDeleteTextures</code>); verified via real window captures alongside native <code>gtk::Overlay</code> widgets.
    </td>
  </tr>
</table>

<details>
<summary><strong>Cargo Feature Flags &amp; The 13 Goosic <code>GlassPreset</code> Archetypes</strong></summary>

<br />

**Cargo Features (`Cargo.toml`):**

| Flag | Default | Dependencies Added | Purpose |
| --- | --- | --- | --- |
| *(none)* (`default-features = false`) | — | `glam` | Pure CPU `GlassScene`, hit-testing, 13 `GlassPreset`s, and `menu` tokens |
| `gl` | **Yes** | `glow` | Windowless `GlGlassRenderer`, `SHADOW_MARGIN`, `upload_rgba8` |
| `ffi` | No | `gl` | C-compatible ABI (`sg_*` symbols, `cdylib` + `include/spark_glass.h`) |
| `glint` | No | `windows` (Windows only) | Glint Glass: the Direct3D 11 renderer `GlintGlass`, `GlintShape`, `GlintTone` |
| `reference` | No | `macroquad`, `image` | Phase 0 Macroquad visual-reference renderer (`spark_glass::renderer`) |
| `test-features` | No | `gl` + `ffi` + `reference` | Unlocks all interactive test windows, visual regression, and calibration sweeps |

**Goosic `GlassPreset` Archetypes (`src/glass.rs`):**

| Preset | `GlassStyle` | Corner Smoothing | Shadow | Primary Role |
| --- | --- | --- | --- | --- |
| `Sidebar` | `Navigation` | `0.0` (square) | `0.0` | Flush full-height docked sidebar |
| `SidebarOverlay` | `Navigation` | `0.0` (square) | `1.0` | Narrow overlay drawer sidebar over page content |
| `SidePanel` | `Navigation` | `0.0` (square) | `0.0` | Right-hand Lyrics / Up Next side panel |
| `PlayerPill` | `Regular` | `0.0` (pill) | `1.0` | Floating bottom playback capsule |
| `PlayerStacked` | `Regular` | `0.6` (squircle) | `1.0` | Narrow two-row floating playback capsule |
| `SearchPill` | `Regular` | `0.0` (pill) | `1.0` | Floating transparent Search entry pill |
| `SegmentedPill` | `Regular` | `0.0` (pill) | `1.0` | Linked segmented category selector pill |
| `Capsule` | `Regular` | `0.0` (pill) | `1.0` | Immersive or floating glass capsule |
| `Circle` | `Regular` | `0.0` (circle) | `1.0` | Circular frosted icon button |
| `ClearCapsule` | `Thin` | `0.0` (pill) | `0.0` | Full Player clear glass capsule over artwork (stays light-tinted) |
| `ClearCircle` | `Thin` | `0.0` (circle) | `0.0` | Full Player clear glass circle over artwork (stays light-tinted) |
| `Card` | `Regular` | `0.6` (squircle) | `1.0` | Rounded glass card (Find bar, inline notices, settings) |
| `Menu` | `Regular` | `0.6` (squircle) | `0.0` | Menu or pop-up list in its own pop-up surface; the host draws `MenuStyle::shadows` |

**Glass menus (`src/menu.rs`):** `MenuStyle::new(dark_mode)` gives a host everything that sits on a
`GlassPreset::Menu` panel, as plain numbers and straight-alpha sRGB `Vec4`s: row metrics
(`MenuMetrics`), title and glyph colours, separators, the macOS blue `SelectionHighlight` with white
text, the pop-up surface's drop shadows, and a flat fallback fill for hosts that can't run the GL
renderer. It knows no toolkit; `css_rgba()` turns a colour into CSS for GTK or the web.

</details>

<details>
<summary><strong>Why "Compiles ≠ Verified": Render-Target &amp; Visual Regression Notes</strong></summary>

<br />

- **The Render-Target Catch:** Early in Phase 5, `GlGlassRenderer::render()` left its internal `output` FBO bound, so `present()` composited into the internal texture instead of the host's framebuffer. Same-process `glReadPixels()` checks still passed byte-for-byte while real windows were blank—caught only by external OS screenshots. `draw_backdrop()` and `render()` now snapshot and restore `GL_DRAW_FRAMEBUFFER_BINDING` on entry/exit.
- **Why `-metric RMSE` instead of `-metric AE`:** `scripts/visual_regression.sh` compares against committed goldens with `magick compare -metric RMSE` because ImageMagick Q16-HDRI's `AE` metric reports inflated pixel counts in HDRI mode.
- **Current Golden Baseline Note:** Upstreamed GoosicReborn `layer_outline` non-stacking ring-burn fixes produce intentional `0.1017%–0.3281%` RMSE diffs across 8 goldens in `tests/visual_regression/golden/` until updated with `scripts/visual_regression.sh --update` after human review.

</details>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/divider-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/divider-light.svg" />
    <img alt="" src="docs/assets/divider-light.svg" width="100%" />
  </picture>
</p>

## Quick Start

### Use as a Rust Crate

```toml
[dependencies]
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", branch = "develop" }
```

```rust
use spark_glass::{
    GlGlassRenderer, GlassPreset, GlassScene,
    glam::vec2,
};

// Inside your host's active GL/GLES context:
let mut renderer = GlGlassRenderer::try_new(&gl, width, height)
    .expect("shader/FBO init failed");

let surface = GlassPreset::PlayerPill.build_surface(
    1,
    vec2(width * 0.5, height - 56.0),
    vec2(460.0, 64.0),
    true, // dark_mode
    1.0,  // tint (0.0 = clear, 1.0 = tinted)
    1.0,  // HiDPI scale
);
let scene = GlassScene::new(vec![surface]);

// Each frame (host FBO binding is preserved):
renderer.draw_backdrop(&gl, backdrop_tex, vec2(bg_w, bg_h));
renderer.render(&gl, &scene);
renderer.present(&gl, width as i32, height as i32);

// On shutdown (with GL context still current):
unsafe { renderer.destroy(&gl); }
```

### Glint Glass on Windows

```toml
[target.'cfg(windows)'.dependencies]
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", branch = "develop", default-features = false, features = ["glint"] }
```

```rust
use spark_glass::{GlintGlass, GlintShape, GlintTone, glam::vec2};

let mut glass = GlintGlass::new(&d3d11_device, GlintTone { dark: false, tint: 1.0 })?;

// The canvas is the window: the glass and a margin of about 40 DIPs for its shadow. The backdrop
// reaches `backend::glint::border(scale)` pixels past it on every side; `covered` is the part of
// it that holds an image (left, top, right, bottom).
glass.prepare(width, height, scale, covered)?;

// When what is behind the glass changes: copy it into this texture (BGRA8), then frost it.
let backdrop = glass.backdrop();
glass.blur();

// Each frame: a bar, and a drop that melts into it as it comes near.
let shape = GlintShape::pill(vec2(255.0, 65.0), vec2(430.0, 50.0), scale)
    .with_drop(0, vec2(505.0, 65.0), 25.0, 40.0);
glass.draw(&shape, &target, offset)?; // premultiplied BGRA, shadow included
```

The host owns the device, the window, the backdrop and all timing. `cargo run --example glint_glass
--features glint` draws the picture above. Building needs Windows, whose shader compiler `build.rs` uses.

### Run Interactive Test Windows & Calibration Tools

**Prerequisites:** Rust `1.85+` (Edition 2024). On Linux for test windows and C ABI checks: `libgtk-4-dev`, `libegl-dev`, `libgles-dev`, `gcc` (plus ImageMagick `magick` for `scripts/visual_regression.sh`).

> **Note:** If you clone inside an outer Cargo workspace, run commands from this crate's directory (or pass `-p spark_glass`) rather than `cargo build --workspace`.

```bash
cargo run -p spark_glass --features test-features                               # Macroquad visual reference + 12-knob live tuner
cargo run -p spark_glass --example sandbox --features test-features             # winit + glutin + glow (Goosic Shell)
cargo run -p spark_glass --example ffi_smoke --features test-features           # Rust -> extern "C" C ABI demo
cargo run -p spark_glass --example gtk_glarea --features test-features          # Native GTK 4 GtkGLArea host (Linux)
cargo run -p spark_glass --example gtk_glarea_overlay --features test-features  # Native GTK 4 widgets over live glass (Linux)
cargo run -p spark_glass --example parameter_sweep --features test-features     # Generate optical calibration sweeps
```

<details>
<summary><strong>Pure-C ABI Proof (<code>c_smoke</code>) &amp; Verification Scripts</strong></summary>

<br />

```bash
# Full cross-backend verification (feature matrix, dependency hygiene, byte-identity, c_smoke, unit tests)
bash scripts/verify_backends.sh

# Headless EGL visual regression check against committed goldens
bash scripts/visual_regression.sh

# Unit tests across every feature tier
cargo test -p spark_glass --lib --no-default-features
cargo test -p spark_glass --lib
cargo test -p spark_glass --lib --features ffi
cargo test -p spark_glass --lib --all-features

# Build & run the standalone C consumer (zero Rust in the consumer build)
cargo build -p spark_glass --lib --features ffi
gcc c_smoke/main.c -Iinclude -lEGL -lGLESv2 \
    -Ltarget/debug -lspark_glass -Wl,-rpath,"$(pwd)/target/debug" \
    -o /tmp/spark_glass_c_smoke
/tmp/spark_glass_c_smoke
```

</details>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/divider-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/divider-light.svg" />
    <img alt="" src="docs/assets/divider-light.svg" width="100%" />
  </picture>
</p>

## Documentation

| Document | Purpose |
| --- | --- |
| [`docs/SparkGlass_MASTER_ARCHITECTURE.md`](docs/SparkGlass_MASTER_ARCHITECTURE.md) | Architectural constitution: host ownership, context rules, C ABI invariants |
| [`docs/SparkGlass_ROADMAP.md`](docs/SparkGlass_ROADMAP.md) | Phase-by-phase plan from Phase 8 (Apple Material Fidelity) onward |
| [`docs/SparkGlass_IMPLEMENTATION_STATUS.md`](docs/SparkGlass_IMPLEMENTATION_STATUS.md) | Living verification ledger: what is built, how it was proven, and what is WIP |
| [`docs/SparkGlass_HANDOFF.md`](docs/SparkGlass_HANDOFF.md) | Session context, workspace quirks, and non-obvious gotchas |
| [`docs/BRANCHING.md`](docs/BRANCHING.md) | `main` / `develop` / `experimental` workflow and verification gates |
| [`docs/RELEASE_0.2.0.md`](docs/RELEASE_0.2.0.md) | Release notes for `v0.2.0` |
| [`docs/RELEASE_0.1.0.md`](docs/RELEASE_0.1.0.md) | Release notes for `v0.1.0` |
| [`platform/windows/README.md`](platform/windows/README.md) | Paused WinUI 3 + ANGLE scaffold status and next steps |

---

<div align="center">
  <sub>
    <strong>SparkGlass</strong> by <strong>Analogic Goose</strong> · Built with Rust 2024 (<code>glam</code>, <code>glow</code>) for <a href="https://github.com/AnalogicGoose/GoosicReborn">GoosicReborn</a> · Released under the <a href="LICENSE">MIT License</a>
  </sub>
</div>
