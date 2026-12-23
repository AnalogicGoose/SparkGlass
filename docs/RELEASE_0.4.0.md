# SparkGlass 0.4.0

Unified **wgpu** renderer and **Glint Glass** (Direct3D 11) release, with updated
dual-licensing and CI protection.

## Breaking Changes (`wgpu` port)

- Replaces the legacy OpenGL (`glow`) renderer, C ABI (`cdylib` / `sg_*`), and
  toolkit demo apps with a pure-Rust **`wgpu 31`** renderer (`GlassRenderer`,
  `Glass`, `sidebar.frag`) targeting Direct3D 12, Vulkan, and Metal.
- The pure-CPU scene model, 13 presets, and menu tokens
  (`--no-default-features`) remain `glam`-only.
- Archived OpenGL / C ABI releases remain available at tags `v0.2.0` and
  `v0.3.0`.

## New (`Glint Glass`)

- Adds **Glint Glass** (`src/glint/`, behind the optional Windows-only
  `glint` feature): a Direct3D 11 renderer exposing `GlintGlass`, `GlintShape`,
  and `GlintTone`, plus `examples/glint_glass.rs`.
- Supports melting drop/bar distance fields, smooth bar-to-panel morphing, and
  readable glass-on-glass stacking, compiled directly from the shared
  `src/glass.frag` and `src/blur.frag` shaders via `build.rs`.
- Adds Windows `glint` feature tests and clippy checks in CI.

## Licensing

- Starting with **`v0.4.0`**, SparkGlass is dual-licensed under
  **`GPL-3.0-only`** ([`LICENSE`](../LICENSE)) and the **Analogic Goose
  Commercial License** ([`LICENSE-COMMERCIAL.md`](../LICENSE-COMMERCIAL.md)).
- Analogic Goose's proprietary applications (such as Glint) remain licensed
  directly by the copyright holder.
- Prior releases (`v0.1.0`–`v0.3.0`) remain available under the **MIT
  License** as originally published.

## CI & Repository Hygiene

- Upgraded `.github/workflows/ci.yml` with `rustfmt`/`clippy` linting,
  Windows `glint` clippy + tests, packaging license verification, concurrency
  control, explicit permissions/timeouts, and a single required `CI Gate` check.
- Hardened `.github/workflows/release.yml` with least-privilege permissions,
  timeouts, clippy + `glint` + offscreen render checks, and draft release
  gating.
- Expanded `.github/workflows/prune-branches.yml` with step summaries and
  timeouts.

## Verified

- `cargo fmt --all -- --check`, `cargo clippy` (`--no-default-features` and
  `--all-targets`), unit tests across feature tiers, and `cargo package`.
- Cross-platform CI matrix (Linux, macOS, Windows with `glint` D3D11 tests),
  offscreen render verification, and `CI Gate`.

## Known limitations

- **Windows on ARM** has not been verified.
- `Glint Glass` (`feature = "glint"`) targets Windows Direct3D 11 only.
