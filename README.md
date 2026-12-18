# SparkGlass

A cross-platform GPU material engine, in Rust, that reproduces Apple's **Liquid Glass** — refraction, frost, edge lighting, backdrop-aware blur, shadow — for native desktop apps on Windows and Linux.

> Visual fidelity is the product. Everything else is infrastructure.

SparkGlass owns the glass material and nothing else. The host owns the window, the UI toolkit, the event loop, and the GL context; SparkGlass never creates any of them. A host describes a scene, SparkGlass renders it into whatever GL context and framebuffer the host already has current, through a stable C ABI.

## Status

The renderer, the `glow` GL backend, the C ABI, and Linux (GTK4) integration are implemented and independently verified — not just "compiles":

- **Four independent host integrations render byte-identical output**: a standalone `winit`+`glutin` sandbox, the `extern "C"` ABI called from Rust, a real GTK4 `GtkGLArea` widget, and a plain C program (`gcc`, no Rust) linked against the compiled `.so`.
- **Native GTK widgets composite correctly** over the live glass render with zero GL state save/restore on SparkGlass's side — real evidence, not a guess, toward one of the project's open architectural questions.
- A real render-target bug was found and fixed along the way: on-screen output was silently broken in every example despite passing same-process pixel-readback checks. Worth reading if you're about to trust a `glReadPixels` capture as proof a frame reached the screen.
- The Macroquad proof of concept (`cargo run`) remains the visual reference every new backend is checked against, pixel by pixel.

Full details, what's still missing, and how each claim above was verified: **[`docs/SparkGlass_IMPLEMENTATION_STATUS.md`](docs/SparkGlass_IMPLEMENTATION_STATUS.md)**.

The architectural rationale — why the host owns the context, why SDF, why GL before Vulkan, and what AI agents or contributors should never do to this codebase: **[`docs/SparkGlass_MASTER_ARCHITECTURE.md`](docs/SparkGlass_MASTER_ARCHITECTURE.md)**.

The active phase-by-phase development plan, including the current top priority (Apple Material Fidelity): **[`docs/SparkGlass_ROADMAP.md`](docs/SparkGlass_ROADMAP.md)**.

## Using as a Cargo dependency

```toml
[dependencies]
spark_glass = { git = "https://github.com/AnalogicGoose/SparkGlass", branch = "develop" }
```

Feature flags:

- `gl` *(default)* — windowless `glow` OpenGL/GLES renderer (`glam` + `glow` only; no Macroquad, image decoders, or global `#[no_mangle]` C ABI symbols).
- `ffi` *(opt-in, implies `gl`)* — C-compatible ABI (`sg_*` symbols, `include/spark_glass.h`).
- `reference` *(opt-in)* — Phase 0 Macroquad reference renderer (`spark_glass::renderer`).
- `test-features` *(opt-in, enables `gl` + `ffi` + `reference`)* — unlocks all interactive test windows and calibration tools.
- `default-features = false` — pure CPU scene model + Goosic `GlassPreset`s (`glam` only).

See **[`docs/BRANCHING.md`](docs/BRANCHING.md)** for the `main` / `develop` / `experimental` workflow.

## Quick start

```bash
cargo run --features test-features                               # Macroquad reference + Goosic preset tuner
cargo run --example sandbox --features test-features             # winit + glutin + glow (Goosic Shell, interactive)
cargo run --example ffi_smoke --features test-features           # C ABI (extern "C") Goosic Shell
cargo run --example gtk_glarea --features test-features          # GTK4 GtkGLArea + interactive Goosic controls
cargo run --example gtk_glarea_overlay --features test-features  # Native GTK4 widgets composited over Goosic Shell
```

Building the pure-C proof (`c_smoke/`) needs `gcc` plus EGL/GLES2 headers — see the comment at the top of `c_smoke/main.c` for exact build/run commands.

## License

MIT — see [`LICENSE`](LICENSE).
